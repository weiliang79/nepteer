use super::{Exact, Failure};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Bytes(pub Exact);
/// MEM04: percentage in hundredths of one percent, truncated toward zero.
/// u128 intermediate retains exact byte arithmetic even at u64::MAX.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Utilization {
    pub hundredths_percent: u16,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalInput {
    pub total_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Physical {
    pub total: Result<Bytes, Failure>,
    pub available: Result<Bytes, Failure>,
    pub used: Result<Bytes, Failure>,
    pub utilization: Result<Utilization, Failure>,
}
impl PhysicalInput {
    pub fn validate(self) -> Physical {
        let total = self
            .total_bytes
            .map(|n| Bytes(Exact(n)))
            .ok_or(Failure::Missing);
        let available = match (self.total_bytes, self.available_bytes) {
            (Some(t), Some(a)) if a > t => Err(Failure::Bounds),
            (_, Some(a)) => Ok(Bytes(Exact(a))),
            _ => Err(Failure::Missing),
        };
        // No cross-observation assembly, even if a previous total remains retained elsewhere.
        let used = total.and_then(|t| {
            available.and_then(|a| {
                t.0 .0
                    .checked_sub(a.0 .0)
                    .map(|n| Bytes(Exact(n)))
                    .ok_or(Failure::Bounds)
            })
        });
        let utilization = total.and_then(|t| {
            used.and_then(|u| {
                if t.0 .0 == 0 {
                    return Err(Failure::ZeroDenominator);
                }
                let ratio = u128::from(u.0 .0)
                    .checked_mul(10_000)
                    .ok_or(Failure::Overflow)?
                    / u128::from(t.0 .0);
                Ok(Utilization {
                    hundredths_percent: u16::try_from(ratio).map_err(|_| Failure::Overflow)?,
                })
            })
        });
        Physical {
            total,
            available,
            used,
            utilization,
        }
    }
}
/// MEM05 only charge and limit; no peak/headroom/pressure capability is introduced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitInput {
    pub page_bytes: Option<u64>,
    pub charge_pages: Option<u64>,
    pub limit_pages: Option<u64>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Commit {
    pub charge: Bytes,
    pub limit: Bytes,
}
impl CommitInput {
    pub fn validate(self) -> Result<Commit, Failure> {
        let page = self.page_bytes.ok_or(Failure::Missing)?;
        if page == 0 {
            return Err(Failure::Bounds);
        }
        let bytes = |pages: Option<u64>| -> Result<Bytes, Failure> {
            pages
                .ok_or(Failure::Missing)?
                .checked_mul(page)
                .map(|n| Bytes(Exact(n)))
                .ok_or(Failure::Overflow)
        };
        // No universal charge<=limit invariant is established by 6G. Preserve both gauges.
        Ok(Commit {
            charge: bytes(self.charge_pages)?,
            limit: bytes(self.limit_pages)?,
        })
    }
}
/// SYS01 includes sleep; no wall-clock boot timestamp or restart cause is inferred.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Uptime {
    pub milliseconds: Exact,
}
impl Uptime {
    pub fn validate(value: Option<u64>) -> Result<Self, Failure> {
        Ok(Self {
            milliseconds: Exact(value.ok_or(Failure::Missing)?),
        })
    }
    pub fn duration(self) -> std::time::Duration {
        std::time::Duration::from_millis(self.milliseconds.0)
    }
}
