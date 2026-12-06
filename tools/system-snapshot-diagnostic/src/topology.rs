//! Windows x64 wire layout only. All scalar loads copy bytes; no references into native data.
//! Offsets follow documented C fields and are checked against official bindings on Windows.
use crate::system_snapshot::topology::{Mask, Record, Relationship, TopologyInput};
use crate::{DiagnosticError, ErrorKind};

pub const MAX_BYTES: usize = 1024 * 1024;
pub const FILL_ATTEMPTS: usize = 3;
pub const INSUFFICIENT_BUFFER: u32 = 122;
fn invalid() -> DiagnosticError {
    DiagnosticError::topology(ErrorKind::InvalidNativeOutput)
}
fn scalar<const N: usize>(bytes: &[u8], at: usize) -> Result<[u8; N], DiagnosticError> {
    bytes
        .get(at..at.checked_add(N).ok_or_else(invalid)?)
        .ok_or_else(invalid)?
        .try_into()
        .map_err(|_| invalid())
}
fn word(b: &[u8], at: usize) -> Result<u16, DiagnosticError> {
    Ok(u16::from_le_bytes(scalar(b, at)?))
}
fn dword(b: &[u8], at: usize) -> Result<u32, DiagnosticError> {
    Ok(u32::from_le_bytes(scalar(b, at)?))
}
fn qword(b: &[u8], at: usize) -> Result<u64, DiagnosticError> {
    Ok(u64::from_le_bytes(scalar(b, at)?))
}
fn array_end(count: usize, stride: usize, length: usize) -> Result<(), DiagnosticError> {
    if count == 0
        || count
            .checked_mul(stride)
            .and_then(|n| n.checked_add(32))
            .is_none_or(|n| n > length)
    {
        return Err(invalid());
    }
    Ok(())
}

pub fn parse(bytes: &[u8]) -> Result<TopologyInput, DiagnosticError> {
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return Err(invalid());
    }
    let mut records = Vec::new();
    let mut offset = 0usize;
    let mut core = 0u32;
    let mut package = 0u32;
    let mut group_seen = false;
    while offset < bytes.len() {
        if !offset.is_multiple_of(8) {
            return Err(invalid());
        }
        let tail = &bytes[offset..];
        let relation = dword(tail, 0)?;
        let size = usize::try_from(dword(tail, 4)?).map_err(|_| invalid())?;
        if size < 8 || !size.is_multiple_of(8) {
            return Err(invalid());
        }
        let end = offset.checked_add(size).ok_or_else(invalid)?;
        let r = bytes.get(offset..end).ok_or_else(invalid)?;
        match relation {
            0 | 3 => {
                // Header 8 + PROCESSOR_RELATIONSHIP GroupCount at 22; GroupMask at 24.
                let count = usize::from(word(r, 30)?);
                array_end(count, 16, r.len())?;
                if relation == 0 && count != 1 {
                    return Err(invalid());
                }
                let mut masks = Vec::new();
                masks
                    .try_reserve_exact(count)
                    .map_err(|_| DiagnosticError::topology(ErrorKind::Allocation))?;
                for i in 0..count {
                    let a = 32 + i * 16; // bounded by checked array_end
                    masks.push(Mask {
                        bits: qword(r, a)?,
                        group: word(r, a + 8)?,
                    });
                }
                let relationship = if relation == 0 {
                    let id = core;
                    core = core.checked_add(1).ok_or_else(invalid)?;
                    Relationship::Core { id, masks }
                } else {
                    let id = package;
                    package = package.checked_add(1).ok_or_else(invalid)?;
                    Relationship::Package { id, masks }
                };
                push(&mut records, relationship)?;
            }
            4 => {
                if group_seen {
                    return Err(invalid());
                }
                group_seen = true;
                let maximum = word(r, 8)?;
                let active = word(r, 10)?;
                if active == 0 || active > maximum {
                    return Err(invalid());
                }
                array_end(usize::from(active), 48, r.len())?;
                for group in 0..active {
                    let a = 32 + usize::from(group) * 48;
                    let max = r[a];
                    let count = r[a + 1];
                    let bits = qword(r, a + 40)?;
                    if max == 0
                        || max > 64
                        || count == 0
                        || count > max
                        || bits.count_ones() != u32::from(count)
                        || (max < 64 && bits >> max != 0)
                    {
                        return Err(invalid());
                    }
                    push(&mut records, Relationship::Group(Mask { group, bits }))?;
                }
            }
            // Cache/NUMA/die/module/future relationships: validate framing only, retain nothing.
            _ => (),
        }
        offset = end;
    }
    // Native bytes are never used as W1 synthetic framing units.
    let extent = records
        .iter()
        .try_fold(0usize, |n, r| n.checked_add(r.length))
        .ok_or_else(invalid)?;
    Ok(TopologyInput { extent, records })
}
fn push(records: &mut Vec<Record>, relationship: Relationship) -> Result<(), DiagnosticError> {
    let count = match &relationship {
        Relationship::Core { masks, .. } | Relationship::Package { masks, .. } => masks.len(),
        Relationship::Group(_) => 1,
        Relationship::Unknown(_) => 0,
    };
    records
        .try_reserve(1)
        .map_err(|_| DiagnosticError::topology(ErrorKind::Allocation))?;
    records.push(Record {
        length: 1 + count,
        relationship,
    });
    Ok(())
}

/// Initialized, eight-byte aligned storage. No native handle or worker is owned.
pub struct Buffer {
    words: Vec<u64>,
    #[cfg(test)]
    pub released: Option<std::rc::Rc<std::cell::Cell<usize>>>,
}
impl Buffer {
    pub fn allocate(bytes: usize) -> Result<Self, DiagnosticError> {
        if bytes == 0 || bytes > MAX_BYTES {
            return Err(DiagnosticError::topology(ErrorKind::AllocationBound));
        }
        let count = bytes.checked_add(7).ok_or_else(invalid)? / 8;
        let mut words = Vec::new();
        words
            .try_reserve_exact(count)
            .map_err(|_| DiagnosticError::topology(ErrorKind::Allocation))?;
        words.resize(count, 0);
        Ok(Self {
            words,
            #[cfg(test)]
            released: None,
        })
    }
    pub fn words(&mut self) -> &mut [u64] {
        &mut self.words
    }
    fn bytes(&self, length: usize) -> Result<&[u8], DiagnosticError> {
        if length > self.words.len() * 8 {
            return Err(invalid());
        }
        // SAFETY: u64 storage is initialized and contiguous; u8 accepts every bit pattern.
        // Length is checked against allocation, and the slice cannot outlive its owner.
        Ok(unsafe { std::slice::from_raw_parts(self.words.as_ptr().cast::<u8>(), length) })
    }
}
#[cfg(test)]
impl Drop for Buffer {
    fn drop(&mut self) {
        if let Some(n) = &self.released {
            n.set(n.get() + 1);
        }
    }
}

/// The closure captures GetLastError before returning Err. Only 122 permits negotiation.
/// All buffers drop before this function returns, including parse/allocation/status failures.
pub fn acquire(
    mut call: impl FnMut(Option<&mut [u64]>, &mut u32) -> Result<(), u32>,
    mut allocate: impl FnMut(usize) -> Result<Buffer, DiagnosticError>,
) -> Result<TopologyInput, DiagnosticError> {
    let mut required = 0;
    match call(None, &mut required) {
        Err(INSUFFICIENT_BUFFER) => (),
        Err(code) => {
            return Err(DiagnosticError::native(
                "GetLogicalProcessorInformationEx",
                code,
            ))
        }
        Ok(()) => return Err(invalid()), // NULL/zero cannot contain the documented records.
    }
    for _ in 0..FILL_ATTEMPTS {
        let capacity = usize::try_from(required).map_err(|_| invalid())?;
        if capacity == 0 {
            return Err(invalid());
        }
        if capacity > MAX_BYTES {
            return Err(DiagnosticError::topology(ErrorKind::AllocationBound));
        }
        let mut buffer = allocate(capacity)?;
        let mut returned = required;
        match call(Some(buffer.words()), &mut returned) {
            Ok(()) => {
                let actual = usize::try_from(returned).map_err(|_| invalid())?;
                if actual == 0 || actual > capacity {
                    return Err(invalid());
                }
                return parse(buffer.bytes(actual)?);
            }
            Err(INSUFFICIENT_BUFFER) => {
                if returned <= required {
                    return Err(invalid());
                }
                required = returned;
            }
            Err(code) => {
                return Err(DiagnosticError::native(
                    "GetLogicalProcessorInformationEx",
                    code,
                ))
            }
        }
    }
    Err(DiagnosticError::topology(ErrorKind::RetryLimit))
}
