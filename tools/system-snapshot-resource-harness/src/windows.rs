//! Owned fixed-child Windows x64 observer. No PID lookup, shell, or hardware reads.
use crate::{combined_cpu, contract::*};
use serde_json::{json, Value};
use std::{
    ffi::OsStr,
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom},
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Component, Path, PathBuf, Prefix},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Cryptography::*, SECURITY_ATTRIBUTES},
    Storage::FileSystem::*,
    System::{
        Pipes::*,
        ProcessStatus::*,
        Threading::*,
        WindowsProgramming::{QueryProcessCycleTime, DRIVE_FIXED},
    },
};
#[cfg(test)]
thread_local! {static FAULT: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };}
#[cfg(test)]
fn fault(name: &str) -> bool {
    FAULT.with(|f| f.get() == Some(name))
}
#[cfg(not(test))]
fn fault(_: &str) -> bool {
    false
}
const WAIT_LIMIT: Duration = Duration::from_secs(10);
const DRAIN_LIMIT: Duration = Duration::from_secs(1);
const CONFIRM_MS: u32 = 5000;
fn wide(s: &OsStr) -> Result<Vec<u16>, Value> {
    let mut v: Vec<_> = s.encode_wide().collect();
    if v.contains(&0) {
        return Err(json!({"operation":"path","state":"invalid_embedded_nul"}));
    }
    v.push(0);
    Ok(v)
}
fn err(op: &str) -> Value {
    // SAFETY: immediately after failed BOOL/invalid handle, before other native calls.
    let code = unsafe { GetLastError() };
    json!({"state":"native_error","operation":op,"win32_error":code,"value":null})
}
fn io_err(op: &str, e: std::io::Error) -> Value {
    json!({"state":"io_error","operation":op,"win32_error":e.raw_os_error(),"value":null})
}
fn own(h: HANDLE) -> OwnedHandle {
    // SAFETY: called only once for each successfully returned, owned real HANDLE.
    unsafe { OwnedHandle::from_raw_handle(h) }
}
fn raw(h: &impl AsRawHandle) -> HANDLE {
    h.as_raw_handle() as HANDLE
}
fn ns(d: Duration) -> Value {
    match u64::try_from(d.as_nanos()) {
        Ok(n) => metric(n, "ns"),
        Err(_) => unavailable("overflow", "monotonic_duration", None),
    }
}
fn ticks(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}
pub(crate) fn counters(h: HANDLE) -> Value {
    let (mut creation, mut exit, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: caller owns retained process handle (invalid-handle tests intentionally fail);
    // official writable FILETIME storage and correct sizes.
    let cpu = if unsafe { GetProcessTimes(h, &mut creation, &mut exit, &mut kernel, &mut user) }
        == 0
    {
        err("GetProcessTimes")
    } else {
        json!({"user":metric(ticks(user),"100ns"),"kernel":metric(ticks(kernel),"100ns"),
        "total":combined_cpu(ticks(user),ticks(kernel)).map(|n|metric(n,"100ns")).unwrap_or_else(||unavailable("overflow","checked_user_plus_kernel",None)),
        "effective_precision":"unestablished_nominal_units_are_not_accuracy"})
    };
    let mut cycles = 0;
    // SAFETY: borrowed process handle and writable u64.
    let cycles = if unsafe { QueryProcessCycleTime(h, &mut cycles) } == 0 {
        err("QueryProcessCycleTime")
    } else {
        metric(cycles, "cycles")
    };
    // SAFETY: official repr(C) integer-only structure, zero initialization is valid.
    let mut m: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
    m.cb = std::mem::size_of_val(&m) as u32;
    // SAFETY: EX prefix matches base; cb is full allocated writable EX storage size.
    let memory = if unsafe {
        K32GetProcessMemoryInfo(h, (&mut m as *mut PROCESS_MEMORY_COUNTERS_EX).cast(), m.cb)
    } == 0
    {
        err("K32GetProcessMemoryInfo")
    } else {
        json!({"peak_working_set":metric(m.PeakWorkingSetSize as u64,"bytes"),"current_working_set":metric(m.WorkingSetSize as u64,"bytes"),"private_commit":metric(m.PrivateUsage as u64,"bytes"),"peak_commit":metric(m.PeakPagefileUsage as u64,"bytes")})
    };
    json!({"retrieval_phase":"after_observed_termination_retained_creation_handle","cpu":cpu,"cycles":cycles,"memory":memory})
}
fn hash(bytes: &[u8]) -> Result<String, Value> {
    let size = u32::try_from(bytes.len()).map_err(|_| json!({"state":"hash_input_bound"}))?;
    let mut digest = [0u8; 32];
    // SAFETY: documented Windows 10+ SHA256 pseudo-handle, no secret; bounded input,
    // writable 32-byte digest. NTSTATUS is returned directly, not GetLastError.
    let status = unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            null(),
            0,
            bytes.as_ptr(),
            size,
            digest.as_mut_ptr(),
            32,
        )
    };
    if status < 0 {
        return Err(json!({"state":"native_error","operation":"BCryptHash","ntstatus":status}));
    }
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}
struct Verified {
    path: PathBuf,
    _file: File,
    _parents: Vec<File>,
}
fn verify(path: &Path, identity: &mut Value) -> Result<Verified, Value> {
    verify_inner(path, W2_SIZE, W2_HASH, identity)
}
fn verify_inner(
    path: &Path,
    expected_size: u64,
    expected_hash: &str,
    identity: &mut Value,
) -> Result<Verified, Value> {
    // Reject remote/device/relative paths BEFORE any filesystem traversal. Walk and
    // pin every local component without following reparse points; no UNC resolution.
    let mut components = path.components();
    let drive = match components.next() {
        Some(Component::Prefix(p)) => match p.kind() {
            Prefix::Disk(d) | Prefix::VerbatimDisk(d) => d,
            _ => return Err(json!({"state":"local_drive_path_required"})),
        },
        _ => return Err(json!({"state":"absolute_local_path_required"})),
    };
    if !matches!(components.next(), Some(Component::RootDir)) {
        return Err(json!({"state":"absolute_local_path_required"}));
    }
    let mut selected = PathBuf::from(format!("\\\\?\\{}:\\", char::from(drive)));
    let drive_name = wide(selected.as_os_str())?;
    if unsafe { GetDriveTypeW(drive_name.as_ptr()) } != DRIVE_FIXED {
        return Err(json!({"state":"fixed_local_drive_required"}));
    }
    let mut count = 0;
    for component in components {
        match component {
            Component::Normal(name) if !name.encode_wide().any(|c| c == 0 || c == 58) => {
                selected.push(name);
                count += 1;
            }
            _ => return Err(json!({"state":"invalid_path_component"})),
        }
    }
    if count == 0 {
        return Err(json!({"state":"executable_file_required"}));
    }
    let mut parents = Vec::new();
    let chain: Vec<_> = selected
        .parent()
        .ok_or(json!({"state":"missing_parent"}))?
        .ancestors()
        .collect();
    for parent in chain.into_iter().rev() {
        let f = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(parent)
            .map_err(|e| io_err("open_parent_no_reparse_deny_write_delete", e))?;
        let m = f.metadata().map_err(|e| io_err("parent_attributes", e))?;
        if m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
            || !m.is_dir()
            || fault("reparse_attribute")
        {
            return Err(json!({"state":"reparse_or_nondirectory_parent_rejected"}));
        }
        parents.push(f);
    }
    let mut f = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(&selected)
        .map_err(|e| io_err("open_deny_write_delete_no_reparse", e))?;
    let metadata = f.metadata().map_err(|e| io_err("metadata", e))?;
    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || !metadata.is_file() {
        return Err(json!({"state":"regular_nonreparse_file_required"}));
    }
    // Every ancestor and final file is now pinned, nonreparse and denies write/delete
    // sharing. Canonicalization cannot traverse an unexamined remote reparse component.
    let p = std::fs::canonicalize(&selected)
        .map_err(|e| io_err("canonicalize_pinned_local_path", e))?;
    let w = wide(p.as_os_str())?;
    // Obtain resolved path from the pinned handle; reject race/reparse path divergence.
    let mut final_name = vec![0u16; 32768];
    // SAFETY: file handle and allocated UTF16 output storage, normalized DOS path flags 0.
    let n = unsafe {
        GetFinalPathNameByHandleW(raw(&f), final_name.as_mut_ptr(), final_name.len() as u32, 0)
    };
    if n == 0 {
        return Err(err("GetFinalPathNameByHandleW"));
    }
    if n as usize >= final_name.len() || final_name[..n as usize] != w[..w.len() - 1] {
        return Err(json!({"state":"resolved_path_changed"}));
    }
    let size = f.metadata().map_err(|e| io_err("metadata_size", e))?.len();
    identity["actual_size_bytes"] = json!(size.to_string());
    if size != expected_size {
        return Err(json!({"state":"size_mismatch"}));
    }
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(size as usize)
        .map_err(|_| json!({"state":"allocation_failure"}))?;
    // Bounded even if filesystem semantics are violated; never read an unbounded executable.
    (&mut f)
        .take(size + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| io_err("read_identity", e))?;
    if bytes.len() as u64 != size {
        return Err(json!({"state":"size_changed"}));
    }
    let digest = hash(&bytes)?;
    identity["actual_sha256"] = json!(digest);
    if digest != expected_hash {
        return Err(json!({"state":"sha256_mismatch"}));
    }
    let pe = bytes
        .get(60..64)
        .and_then(|b| b.try_into().ok())
        .map(u32::from_le_bytes)
        .map(|n| n as usize);
    if bytes.get(..2) != Some(b"MZ")
        || pe.and_then(|n| bytes.get(n..n.checked_add(6)?)) != Some(b"PE\0\0\x64\x86")
    {
        return Err(json!({"state":"not_amd64_pe"}));
    }
    f.seek(SeekFrom::Start(0))
        .map_err(|e| io_err("rewind", e))?;
    identity["state"] = json!("verified");
    identity["pe_machine"] = json!("0x8664");
    Ok(Verified {
        path: p,
        _file: f,
        _parents: parents,
    })
}
struct Attributes {
    storage: Vec<usize>,
    initialized: bool,
}
impl Attributes {
    fn ptr(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.storage.as_mut_ptr().cast()
    }
    fn new(handles: &[HANDLE]) -> Result<Self, Value> {
        let mut bytes = 0;
        // SAFETY: documented size negotiation intentionally returns insufficient buffer.
        let first = unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut bytes) };
        let error = unsafe { GetLastError() };
        if first != 0 || error != ERROR_INSUFFICIENT_BUFFER || bytes == 0 || bytes > 65536 {
            return Err(json!({"state":"attribute_size_error","win32_error":error}));
        }
        let mut a = Self {
            storage: vec![0; bytes.div_ceil(std::mem::size_of::<usize>())],
            initialized: false,
        };
        // SAFETY: aligned stable heap buffer of negotiated size, one attribute.
        if unsafe { InitializeProcThreadAttributeList(a.ptr(), 1, 0, &mut bytes) } == 0 {
            return Err(err("InitializeProcThreadAttributeList"));
        }
        a.initialized = true;
        // SAFETY: handles are real inheritable owned std handles, array remains live through
        // CreateProcessW; no pseudo handles. Attribute storage remains stable.
        if unsafe {
            UpdateProcThreadAttribute(
                a.ptr(),
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                handles.as_ptr().cast(),
                std::mem::size_of_val(handles),
                null_mut(),
                null(),
            )
        } == 0
        {
            return Err(err("UpdateProcThreadAttribute"));
        }
        Ok(a)
    }
}
impl Drop for Attributes {
    fn drop(&mut self) {
        if self.initialized {
            unsafe { DeleteProcThreadAttributeList(self.ptr()) };
        }
    }
}
struct Pipe {
    read: OwnedHandle,
    write: OwnedHandle,
}
fn pipe() -> Result<Pipe, Value> {
    let sa = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: null_mut(),
        bInheritHandle: 1,
    };
    let (mut r, mut w) = (null_mut(), null_mut());
    // SAFETY: writable handle outputs and valid inheritable SA. Read end then made private.
    if unsafe { CreatePipe(&mut r, &mut w, &sa, 0) } == 0 {
        return Err(err("CreatePipe"));
    }
    let p = Pipe {
        read: own(r),
        write: own(w),
    };
    if unsafe { SetHandleInformation(raw(&p.read), HANDLE_FLAG_INHERIT, 0) } == 0 {
        return Err(err("SetHandleInformation"));
    }
    Ok(p)
}
struct Capture {
    bytes: Vec<u8>,
    cap: usize,
    eof: bool,
    truncated: bool,
    error: Option<Value>,
}
impl Capture {
    fn new(cap: usize) -> Result<Self, Value> {
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(cap)
            .map_err(|_| json!({"state":"capture_allocation_failure"}))?;
        Ok(Self {
            bytes,
            cap,
            eof: false,
            truncated: false,
            error: None,
        })
    }
    fn pump(&mut self, pipe: &OwnedHandle) -> bool {
        if self.eof || self.error.is_some() {
            return false;
        }
        let mut available = 0;
        // SAFETY: sole reader of an owned synchronous anonymous pipe; no competing read.
        if unsafe {
            PeekNamedPipe(
                raw(pipe),
                null_mut(),
                0,
                null_mut(),
                &mut available,
                null_mut(),
            )
        } == 0
        {
            let e = unsafe { GetLastError() };
            if e == ERROR_BROKEN_PIPE {
                self.eof = true;
            } else {
                self.error = Some(json!({"operation":"PeekNamedPipe","win32_error":e}));
            }
            return false;
        }
        if available == 0 {
            return false;
        }
        let mut buffer = [0u8; 8192];
        let mut n = 0;
        let count = available.min(buffer.len() as u32);
        // SAFETY: read only bytes already available; one bounded read per pump gives both
        // streams/deadlines/termination fair observation. No unbounded reader thread.
        if unsafe { ReadFile(raw(pipe), buffer.as_mut_ptr(), count, &mut n, null_mut()) } == 0 {
            self.error = Some(err("ReadFile"));
            return false;
        }
        let retain = (n as usize).min(self.cap - self.bytes.len());
        self.bytes.extend_from_slice(&buffer[..retain]);
        if retain < n as usize {
            self.truncated = true;
        }
        n > 0
    }
    fn ok(&self) -> bool {
        self.eof && !self.truncated && self.error.is_none()
    }
    fn report(&self) -> Value {
        json!({"state":if self.error.is_some(){"drain_error"}else if self.truncated{"cap_exceeded_truncated"}else if !self.eof{"drain_incomplete"}else{"complete"},"captured_bytes":self.bytes.len().to_string(),"cap_bytes":self.cap.to_string(),"eof":self.eof,"truncated":self.truncated,"error":self.error})
    }
}
struct Child {
    process: OwnedHandle,
    confirmed: bool,
}
impl Child {
    fn terminate(&mut self) -> Value {
        // SAFETY: only the exact child process creation handle, never a PID.
        let requested = unsafe { TerminateProcess(raw(&self.process), 0x5743) } != 0;
        let error = if requested {
            None
        } else {
            Some(err("TerminateProcess"))
        };
        let wait = unsafe { WaitForSingleObject(raw(&self.process), CONFIRM_MS) };
        let wait_error = if wait == WAIT_FAILED {
            Some(err("WaitForSingleObject_cleanup"))
        } else {
            None
        };
        self.confirmed = wait == WAIT_OBJECT_0 && !fault("unconfirmed");
        json!({"state":if self.confirmed{"forced_termination_confirmed"}else{"termination_unconfirmed"},"termination_requested":requested,"termination_error":error,"confirmation_error":wait_error,"wait_result":wait,"remaining_owned_children":if self.confirmed{json!("0")}else{Value::Null}})
    }
}
impl Drop for Child {
    fn drop(&mut self) {
        // Panic/setup-error fallback. Normal observed/confirmed paths never terminate again.
        // No hard total guarantee; failed confirmation must remain explicit in evidence.
        if !self.confirmed {
            let _ = self.terminate();
        }
    }
}
struct Observation {
    report: Value,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}
fn observe(verified: &Verified, args: &str, wait_limit: Duration) -> Result<Observation, Value> {
    let mut out = Capture::new(STDOUT_CAP)?;
    let mut errors = Capture::new(STDERR_CAP)?;
    let stdout = pipe()?;
    let stderr = pipe()?;
    let name = wide(OsStr::new("NUL"))?;
    let sa = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: null_mut(),
        bInheritHandle: 1,
    };
    // SAFETY: explicit read-only NUL stdin, inherited only via allowlist.
    let h = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            &sa,
            OPEN_EXISTING,
            0,
            null_mut(),
        )
    };
    if h == INVALID_HANDLE_VALUE {
        return Err(err("CreateFileW_stdin_NUL"));
    }
    let stdin = own(h);
    let handles = [raw(&stdin), raw(&stdout.write), raw(&stderr.write)];
    let mut attr = Attributes::new(&handles)?;
    if fault("after_attributes") {
        return Err(json!({"state":"injected_after_attributes"}));
    }
    let app = wide(verified.path.as_os_str())?;
    // Path contains no quote (invalid Win32 filename), no trailing slash. Explicit
    // application name disambiguates image selection; only fixed literal args in release.
    let mut cmd = wide(OsStr::new(&format!(
        "\"{}\" {args}",
        verified
            .path
            .to_str()
            .ok_or(json!({"state":"non_unicode_resolved_path"}))?
    )))?;
    // SAFETY: integer/pointer official storage zeroed then required fields initialized.
    let mut si: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
    si.StartupInfo.cb = std::mem::size_of_val(&si) as u32;
    si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    si.StartupInfo.hStdInput = handles[0];
    si.StartupInfo.hStdOutput = handles[1];
    si.StartupInfo.hStdError = handles[2];
    si.lpAttributeList = attr.ptr();
    let mut pi = PROCESS_INFORMATION::default();
    let cwd = wide(verified.path.parent().unwrap().as_os_str())?;
    // This is the mandatory latency start, after verification and setup.
    let start = Instant::now();
    // SAFETY: explicit pinned absolute image, mutable UTF16 command line, stable attribute
    // storage and three intended inheritable handles; no suspended child, shell or elevation.
    if unsafe {
        CreateProcessW(
            app.as_ptr(),
            cmd.as_mut_ptr(),
            null(),
            null(),
            1,
            EXTENDED_STARTUPINFO_PRESENT,
            null(),
            cwd.as_ptr(),
            &si.StartupInfo,
            &mut pi,
        )
    } == 0
    {
        return Err(err("CreateProcessW"));
    }
    let creation_elapsed = start.elapsed();
    let mut child = Child {
        process: own(pi.hProcess),
        confirmed: false,
    };
    drop(own(pi.hThread));
    let created = ns(creation_elapsed);
    // Retain only query, synchronize and terminate rights for our own child.
    let mut reduced = null_mut();
    let setup_failure = if unsafe {
        DuplicateHandle(
            GetCurrentProcess(),
            raw(&child.process),
            GetCurrentProcess(),
            &mut reduced,
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE,
            0,
            0,
        )
    } == 0
    {
        Some(err("DuplicateHandle_minimum_child_rights"))
    } else {
        child.process = own(reduced);
        None
    };
    drop(stdout.write);
    drop(stderr.write);
    drop(stdin);
    drop(attr);
    let mut exceptional = setup_failure;
    let mut latency = unavailable("not_attempted", "termination_observation", None);
    loop {
        if exceptional.is_some() {
            break;
        }
        if fault("after_launch") {
            exceptional = Some(json!({"state":"injected_after_launch"}));
            break;
        }
        if fault("drain_error") {
            out.error = Some(json!({"state":"injected_drain_error"}));
            exceptional = Some(json!({"state":"output_capture_failure"}));
            break;
        }
        let result = unsafe { WaitForSingleObject(raw(&child.process), 0) };
        if result == WAIT_OBJECT_0 {
            child.confirmed = true;
            latency = ns(start.elapsed());
            break;
        }
        if result == WAIT_FAILED {
            exceptional = Some(err("WaitForSingleObject"));
            break;
        }
        if result != WAIT_TIMEOUT {
            exceptional = Some(json!({"state":"unexpected_wait","result":result}));
            break;
        }
        if start.elapsed() >= wait_limit {
            exceptional = Some(json!({"state":"observation_timeout"}));
            break;
        }
        let progressed = out.pump(&stdout.read) | errors.pump(&stderr.read);
        if out.truncated || errors.truncated || out.error.is_some() || errors.error.is_some() {
            exceptional = Some(json!({"state":"output_capture_failure"}));
            break;
        }
        if progressed {
            continue;
        }
        // A 1 ms native wait can return promptly on termination. Pumping never blocks on
        // empty/full pipes; polling overhead belongs to the measured invocation interval.
        let result = unsafe { WaitForSingleObject(raw(&child.process), 1) };
        if result == WAIT_OBJECT_0 {
            child.confirmed = true;
            latency = ns(start.elapsed());
            break;
        }
        if result == WAIT_FAILED {
            exceptional = Some(err("WaitForSingleObject"));
            break;
        }
    }
    let cleanup = if exceptional.is_some() {
        child.terminate()
    } else {
        json!({"state":"normal_termination_confirmed","remaining_owned_children":"0"})
    };
    let final_counters = if child.confirmed {
        counters(if fault("query_error") {
            null_mut()
        } else {
            raw(&child.process)
        })
    } else {
        json!({"state":"not_attempted_termination_unconfirmed"})
    };
    let mut code = 0;
    let external = if child.confirmed {
        if unsafe { GetExitCodeProcess(raw(&child.process), &mut code) } == 0 {
            err("GetExitCodeProcess")
        } else {
            json!({"state":"valid","value":code})
        }
    } else {
        unavailable("not_attempted", "GetExitCodeProcess", None)
    };
    let counter_end = ns(start.elapsed());
    let drain = Instant::now();
    while drain.elapsed() < DRAIN_LIMIT
        && !(out.eof && errors.eof)
        && out.error.is_none()
        && errors.error.is_none()
    {
        let progressed = out.pump(&stdout.read) | errors.pump(&stderr.read);
        if !progressed && !(out.eof && errors.eof) {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    let validation = if out.ok() && errors.ok() {
        validate_w2(
            &out.bytes,
            external["value"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok()),
        )
        .unwrap_or_else(|s| json!({"state":"invalid","reason":s}))
    } else {
        json!({"state":"not_validated_incomplete_capture"})
    };
    let report = json!({"launch":{"state":"created","fixed_argument":"--snapshot"},"termination":{"state":if exceptional.is_some(){"exceptional"}else{"normal_observed"},"reason":exceptional},"external_exit":external,"invocation_latency":latency,"creation_return_offset":created,"counter_retrieval_offset":counter_end,"output_drain_offset":ns(start.elapsed()),"counters":final_counters,"capture":{"stdout":out.report(),"stderr":errors.report()},"diagnostic":validation,"cleanup":cleanup});
    Ok(Observation {
        report,
        stdout: out.bytes,
        stderr: errors.bytes,
    })
}
fn metric_valid(v: &Value, positive: bool) -> bool {
    match exact(&v["value"]) {
        Some(n) => {
            v["state"]
                == if n == 0 {
                    "returned_zero_qualified"
                } else {
                    "valid_nonzero"
                }
                && (!positive || n > 0)
        }
        None => false,
    }
}
fn complete(r: &Value) -> bool {
    let c = &r["observation"]["counters"];
    let o = &r["observation"];
    r["identity"]["state"] == "verified"
        && o["termination"]["state"] == "normal_observed"
        && o["external_exit"] == json!({"state":"valid","value":0})
        && o["diagnostic"]["state"] == "valid_complete_success"
        && o["cleanup"]["state"] == "normal_termination_confirmed"
        && o["cleanup"]["remaining_owned_children"] == "0"
        && o["capture"]["stdout"]["state"] == "complete"
        && o["capture"]["stderr"]["state"] == "complete"
        && metric_valid(&o["invocation_latency"], false)
        && ["user", "kernel", "total"]
            .iter()
            .all(|n| metric_valid(&c["cpu"][n], false))
        && exact(&c["cpu"]["user"]["value"])
            .zip(exact(&c["cpu"]["kernel"]["value"]))
            .and_then(|(u, k)| u.checked_add(k))
            == exact(&c["cpu"]["total"]["value"])
        && metric_valid(&c["cycles"], true)
        && metric_valid(&c["memory"]["peak_working_set"], true)
}
/// Sole public launcher: immutable identity, fixed args and finite one-shot observation.
/// Caller creates a new private evidence directory before entering this function.
pub fn measure(target: &Path, dir: &Path) -> u8 {
    let overall = Instant::now();
    let mut identity = json!({"state":"not_verified","expected_size_bytes":W2_SIZE.to_string(),"expected_sha256":W2_HASH,"actual_size_bytes":null,"actual_sha256":null});
    let mut report = json!({"schema":SCHEMA,"revision":option_env!("NEPTEER_HARNESS_REVISION").unwrap_or("unverified-local-build"),"target":TARGET,"mode":"fixed_w2_one_shot","method":"win32_retained_process_handle.v1","contract_version":"1","policy":POLICY,"identity":null,"observation":null,"output_preservation":"not_attempted","limitations":["CPU_effective_precision_unestablished_zero_not_zero_consumption","cycles_not_time_no_numerical_cycle_ceiling","post_exit_memory_experimentally_supported_not_universal","synchronous_native_calls_and_exceptional_cleanup_have_no_hard_total_deadline","no_P08_closure_no_production_performance_claim"]});
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let mut code = 66;
    match verify(target, &mut identity) {
        Err(e) => identity["failure"] = e,
        Ok(verified) => {
            report["identity_verification_duration"] = ns(overall.elapsed());
            match observe(&verified, "--snapshot", WAIT_LIMIT) {
                Ok(o) => {
                    report["observation"] = o.report;
                    stdout = o.stdout;
                    stderr = o.stderr;
                    code = 70;
                }
                Err(e) => {
                    report["launch_failure"] = e;
                    code = 70;
                }
            }
            // Pinned file and parent directory handles remain held until all observation and
            // child cleanup completes. Dropped here, never inherited into the target.
        }
    }
    report["identity"] = identity;
    report["cleanup_completion_offset"] = ns(overall.elapsed());
    if complete(&report) {
        code = 0;
    }
    report["overall_before_serialization"] = ns(overall.elapsed());
    preserve(&mut report, &stdout, &stderr, dir, code)
}
fn preserve(report: &mut Value, stdout: &[u8], stderr: &[u8], dir: &Path, mut code: u8) -> u8 {
    let mut writes = Vec::new();
    for (name, b) in [("w2-stdout.bin", stdout), ("w2-stderr.bin", stderr)] {
        if let Err(e) = write_new(&dir.join(name), b) {
            writes.push(io_err(name, e));
        }
    }
    report["output_preservation"] = if writes.is_empty() {
        json!({"state":"original_bytes_written","stdout":"w2-stdout.bin","stderr":"w2-stderr.bin"})
    } else {
        code = 74;
        json!({"state":"write_failure","errors":writes})
    };
    report["harness_exit_code"] = json!(code);
    let bytes = serde_json::to_vec_pretty(&report).expect("JSON values serialize");
    if let Err(e) = write_new(&dir.join("resource.json"), &bytes) {
        eprintln!("resource evidence write failure: {e}");
        return 74;
    }
    code
}

#[cfg(test)]
mod tests;
