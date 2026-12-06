//! Only compiled for Windows x64. Official windows-sys declarations; no handwritten ABI.
use crate::{
    system_snapshot::measurements::*, system_snapshot::topology::TopologyInput, topology, Api,
    DiagnosticError,
};
use windows_sys::Win32::{
    Foundation::GetLastError,
    System::{
        ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION},
        SystemInformation::*,
    },
};

pub struct Native;
pub fn memory(
    call: impl FnOnce(&mut MEMORYSTATUSEX) -> Result<(), u32>,
) -> Result<PhysicalInput, DiagnosticError> {
    let mut raw = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    call(&mut raw).map_err(|n| DiagnosticError::native("GlobalMemoryStatusEx", n))?;
    Ok(PhysicalInput {
        total_bytes: Some(raw.ullTotalPhys),
        available_bytes: Some(raw.ullAvailPhys),
    })
}
pub fn commit(
    call: impl FnOnce(&mut PERFORMANCE_INFORMATION, u32) -> Result<(), u32>,
) -> Result<CommitInput, DiagnosticError> {
    let size = std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32;
    // SAFETY: official repr(C) struct contains only integers. All-zero is valid initialized
    // storage, not a claim of valid telemetry. Fields are read only after native success.
    let mut raw: PERFORMANCE_INFORMATION = unsafe { std::mem::zeroed() };
    raw.cb = size;
    call(&mut raw, size).map_err(|n| DiagnosticError::native("GetPerformanceInfo", n))?;
    Ok(CommitInput {
        page_bytes: Some(raw.PageSize as u64),
        charge_pages: Some(raw.CommitTotal as u64),
        limit_pages: Some(raw.CommitLimit as u64),
    })
}
/// Called directly after failed BOOL, without intervening native calls. Success never
/// reads stale last-error. Generic seam lets deterministic tests assert that behavior.
fn status(ok: i32, last_error: impl FnOnce() -> u32) -> Result<(), u32> {
    if ok != 0 {
        Ok(())
    } else {
        // SAFETY: GetLastError takes no pointers and is documented for these failed APIs.
        Err(last_error())
    }
}
fn last_error() -> u32 {
    // SAFETY: called immediately and only after a documented failed BOOL operation.
    unsafe { GetLastError() }
}
impl Api for Native {
    fn physical(&mut self) -> Result<PhysicalInput, DiagnosticError> {
        memory(|raw| {
            // SAFETY: aligned initialized MEMORYSTATUSEX, correct dwLength, exclusive
            // writable reference remains valid through this synchronous call.
            status(unsafe { GlobalMemoryStatusEx(raw) }, last_error)
        })
    }
    fn commit(&mut self) -> Result<CommitInput, DiagnosticError> {
        commit(|raw, size| {
            // SAFETY: aligned initialized official structure, cb/size match allocation;
            // exclusive mutable storage lives until the synchronous API returns.
            status(unsafe { GetPerformanceInfo(raw, size) }, last_error)
        })
    }
    fn topology(&mut self) -> Result<TopologyInput, DiagnosticError> {
        topology::acquire(
            |buffer, length| {
                let pointer =
                    buffer.map_or(std::ptr::null_mut(), |words| words.as_mut_ptr().cast());
                // SAFETY: NULL is used only for the initial zero-length query. Fill storage
                // is initialized u64-aligned memory with at least *length writable bytes.
                // ReturnedLength is a valid exclusive u32. No native pointer escapes the call.
                status(
                    unsafe { GetLogicalProcessorInformationEx(RelationAll, pointer, length) },
                    last_error,
                )
            },
            topology::Buffer::allocate,
        )
    }
    fn uptime(&mut self) -> Result<u64, DiagnosticError> {
        // SAFETY: no parameters/resources. Every u64, including zero, is a valid result.
        // This API documents no failure sentinel/GetLastError contract.
        Ok(unsafe { GetTickCount64() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};
    #[test]
    fn immediate_error_capture_and_no_success_last_error_read() {
        let mut captured = false;
        assert_eq!(
            status(0, || {
                captured = true;
                5
            }),
            Err(5)
        );
        assert!(captured);
        assert_eq!(
            status(1, || panic!("stale error must never be read")),
            Ok(())
        );
    }
    #[test]
    fn abi_x64_official_bindings_match_parser_layout() {
        assert_eq!(size_of::<usize>(), 8);
        assert_eq!(
            (size_of::<MEMORYSTATUSEX>(), align_of::<MEMORYSTATUSEX>()),
            (64, 8)
        );
        assert_eq!(
            (
                offset_of!(MEMORYSTATUSEX, ullTotalPhys),
                offset_of!(MEMORYSTATUSEX, ullAvailPhys)
            ),
            (8, 16)
        );
        assert_eq!(size_of::<PERFORMANCE_INFORMATION>(), 104);
        assert_eq!(
            (
                offset_of!(PERFORMANCE_INFORMATION, CommitTotal),
                offset_of!(PERFORMANCE_INFORMATION, CommitLimit),
                offset_of!(PERFORMANCE_INFORMATION, PageSize)
            ),
            (8, 16, 80)
        );
        assert_eq!(
            (
                offset_of!(SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX, Relationship),
                offset_of!(SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX, Size),
                offset_of!(SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX, Anonymous)
            ),
            (0, 4, 8)
        );
        assert_eq!(align_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>(), 8);
        assert_eq!(
            (
                offset_of!(PROCESSOR_RELATIONSHIP, GroupCount),
                offset_of!(PROCESSOR_RELATIONSHIP, GroupMask)
            ),
            (22, 24)
        );
        assert_eq!(
            (
                size_of::<GROUP_AFFINITY>(),
                offset_of!(GROUP_AFFINITY, Group)
            ),
            (16, 8)
        );
        assert_eq!(
            (
                offset_of!(GROUP_RELATIONSHIP, ActiveGroupCount),
                offset_of!(GROUP_RELATIONSHIP, GroupInfo)
            ),
            (2, 24)
        );
        assert_eq!(
            (
                size_of::<PROCESSOR_GROUP_INFO>(),
                offset_of!(PROCESSOR_GROUP_INFO, ActiveProcessorMask)
            ),
            (48, 40)
        );
        assert_eq!(
            (
                RelationProcessorCore,
                RelationProcessorPackage,
                RelationGroup,
                RelationAll
            ),
            (0, 3, 4, 65535)
        );
    }
    #[test]
    fn memory_initialization_and_status_fixtures() {
        let p = memory(|raw| {
            assert_eq!(raw.dwLength, 64);
            assert_eq!(raw.ullTotalPhys, 0);
            assert_eq!(raw.dwMemoryLoad, 0);
            raw.ullTotalPhys = u64::MAX;
            raw.ullAvailPhys = 1;
            raw.dwMemoryLoad = 99;
            Ok(())
        })
        .unwrap()
        .validate();
        assert_eq!(p.used.unwrap().0 .0, u64::MAX - 1);
        assert_eq!(memory(|_| Err(5)).unwrap_err().native_code, Some(5));
        let p = memory(|_| Ok(())).unwrap().validate();
        assert_eq!(p.total.unwrap().0 .0, 0);
        assert!(p.utilization.is_err());
    }
    #[test]
    fn commit_initialization_extraction_and_overflow_fixtures() {
        let p = commit(|raw, size| {
            assert_eq!((size, raw.cb, raw.PageSize), (104, 104, 0));
            raw.PageSize = 4096;
            raw.CommitTotal = 2;
            raw.CommitLimit = 1;
            raw.CommitPeak = usize::MAX; // ignored, never normalized/output
            Ok(())
        })
        .unwrap()
        .validate()
        .unwrap();
        assert_eq!((p.charge.0 .0, p.limit.0 .0), (8192, 4096));
        assert_eq!(commit(|_, _| Err(87)).unwrap_err().native_code, Some(87));
        assert!(commit(|_, _| Ok(())).unwrap().validate().is_err());
        assert!(commit(|r, _| {
            r.PageSize = 2;
            r.CommitTotal = usize::MAX;
            Ok(())
        })
        .unwrap()
        .validate()
        .is_err());
    }
}
