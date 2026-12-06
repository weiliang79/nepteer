//! W2 standalone diagnostic. Native acquisition is reachable only through explicit CLI intent.
use serde::Serialize;
use std::{collections::BTreeMap, io::Write, time::Instant};
#[allow(dead_code)] // Direct reuse intentionally includes W1's richer synthetic lifecycle API.
#[path = "../../../apps/desktop/src-tauri/src/system_snapshot/mod.rs"]
pub mod system_snapshot;
#[cfg(test)]
mod tests;
pub mod topology;
#[cfg(all(windows, target_arch = "x86_64", target_env = "msvc"))]
pub mod windows;
use system_snapshot::{measurements::*, ownership::Owner, state::Slot, topology::TopologyInput, *};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ErrorKind {
    Native,
    InvalidNativeOutput,
    Allocation,
    AllocationBound,
    RetryLimit,
    Time,
    Ownership,
    Serialization,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiagnosticError {
    pub kind: ErrorKind,
    pub operation: &'static str,
    pub native_code: Option<u32>,
}
impl DiagnosticError {
    pub fn native(operation: &'static str, code: u32) -> Self {
        Self {
            kind: ErrorKind::Native,
            operation,
            native_code: Some(code),
        }
    }
    pub fn topology(kind: ErrorKind) -> Self {
        Self {
            kind,
            operation: "GetLogicalProcessorInformationEx",
            native_code: None,
        }
    }
    pub fn internal(kind: ErrorKind) -> Self {
        Self {
            kind,
            operation: "diagnostic",
            native_code: None,
        }
    }
}
pub trait Clock {
    fn now(&mut self) -> Result<Tick, DiagnosticError>;
}
pub struct MonotonicClock(Instant);
impl Default for MonotonicClock {
    fn default() -> Self {
        Self(Instant::now())
    }
}
impl Clock for MonotonicClock {
    fn now(&mut self) -> Result<Tick, DiagnosticError> {
        u64::try_from(self.0.elapsed().as_millis())
            .map(|n| Tick(Exact(n)))
            .map_err(|_| DiagnosticError::internal(ErrorKind::Time))
    }
}
pub trait Api {
    fn physical(&mut self) -> Result<PhysicalInput, DiagnosticError>;
    fn commit(&mut self) -> Result<CommitInput, DiagnosticError>;
    fn topology(&mut self) -> Result<TopologyInput, DiagnosticError>;
    fn uptime(&mut self) -> Result<u64, DiagnosticError>;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Outcome {
    Success,
    PartialSuccess,
    AcquisitionFailure,
    InvalidInvocation,
    Unsupported,
    InternalFailure,
    OutputFailure,
}
impl Outcome {
    pub fn exit_code(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::PartialSuccess => 2,
            Self::AcquisitionFailure => 3,
            Self::InvalidInvocation => 64,
            Self::Unsupported => 65,
            Self::InternalFailure => 70,
            Self::OutputFailure => 74,
        }
    }
}
#[derive(Debug, Serialize)]
pub struct FamilyReport {
    pub status: &'static str,
    pub family: Family,
    pub started_ms: Tick,
    pub observed_ms: Option<Tick>,
    pub completed_ms: Tick,
    pub native_error: Option<DiagnosticError>,
}
#[derive(Debug, Serialize)]
pub struct Report {
    pub schema: &'static str,
    pub revision: &'static str,
    pub target: &'static str,
    pub request: Request,
    pub outcome: Outcome,
    pub exit_code: u8,
    pub families: Vec<FamilyReport>,
    pub measurements: BTreeMap<&'static str, serde_json::Value>,
    pub published_ms: Tick,
    pub completed_ms: Tick,
    pub cleanup: &'static str,
    pub limitations: [&'static str; 4],
}
fn project<T: Serialize>(
    slot: &Slot<T>,
    now: Tick,
    unit: &'static str,
) -> Result<serde_json::Value, DiagnosticError> {
    let view = slot
        .view(now, None)
        .map_err(|_| DiagnosticError::internal(ErrorKind::Time))?;
    // This is the publishable view, never raw State/last_valid history.
    let value = serde_json::to_value(view)
        .map_err(|_| DiagnosticError::internal(ErrorKind::Serialization))?;
    Ok(serde_json::json!({"unit":unit, "view":value}))
}
fn sample<T>(
    result: Result<T, DiagnosticError>,
    observed: Tick,
    completed: Tick,
) -> (Sample<T>, Option<DiagnosticError>) {
    let error = result.as_ref().err().cloned();
    (
        Sample {
            observed: error.is_none().then_some(observed),
            completed,
            result: result.map_err(|_| Failure::Acquisition),
        },
        error,
    )
}

/// Single synchronous owner, no queue/threads/timers/repeat. Api methods must release native
/// resources before returning; Windows adapters enforce this by lexical ownership of buffers.
pub fn snapshot(api: &mut impl Api, clock: &mut impl Clock) -> Result<Report, DiagnosticError> {
    let source = Source {
        backend: Backend::WindowsDiagnosticV1,
        identity: Exact(1),
        generation: Exact(1),
    };
    // Identity is local to this single-owner process; no machine/hardware identity is queried.
    let mut owner = Owner::diagnostic(source);
    let request = owner
        .admit(clock.now()?)
        .map_err(|_| DiagnosticError::internal(ErrorKind::Ownership))?;
    let mut families = Vec::new();
    let mut previous_completed = request.started;
    macro_rules! acquire {
        ($family:ident, $variant:ident, $operation:expr) => {{
            let started = clock.now()?;
            let result = $operation;
            // Retrieval observation at adapter return (including normalization/parsing),
            // not a physical/native measurement timestamp. No fabricated common time.
            let observed = clock.now()?;
            let completed = clock.now()?;
            if started < previous_completed || observed < started || completed < observed {
                return Err(DiagnosticError::internal(ErrorKind::Time));
            }
            let (sample, error) = sample(result, observed, completed);
            let observed = sample.observed;
            owner
                .deliver(Completion {
                    request,
                    input: Input::$variant(sample),
                })
                .map_err(|_| DiagnosticError::internal(ErrorKind::Ownership))?;
            previous_completed = completed;
            families.push(FamilyReport {
                status: if error.is_some() {
                    "acquisition_failed"
                } else {
                    "acquired_semantics_in_measurements"
                },
                family: Family::$family,
                started_ms: started,
                observed_ms: observed,
                completed_ms: completed,
                native_error: error,
            });
        }};
    }
    acquire!(Physical, Physical, api.physical());
    acquire!(Commit, Commit, api.commit());
    acquire!(Topology, Topology, api.topology());
    acquire!(Uptime, Uptime, api.uptime().map(Some));
    // Every adapter has returned, topology buffers have dropped, all four outcomes accepted.
    owner
        .finish(request)
        .map_err(|_| DiagnosticError::internal(ErrorKind::Ownership))?;
    let now = clock.now()?;
    previous_completed
        .age(now)
        .map_err(|_| DiagnosticError::internal(ErrorKind::Time))?;
    let s = owner.state();
    let mut measurements = BTreeMap::new();
    measurements.insert("MEM01", project(&s.total, now, "bytes")?);
    measurements.insert("MEM02", project(&s.available, now, "bytes")?);
    measurements.insert("MEM03", project(&s.used, now, "bytes")?);
    measurements.insert(
        "MEM04",
        project(&s.utilization, now, "hundredths_percent_truncated")?,
    );
    measurements.insert("MEM05", project(&s.commit, now, "bytes_charge_and_limit")?);
    measurements.insert(
        "CPU03",
        project(&s.topology, now, "group_aware_membership")?,
    );
    measurements.insert("SYS01", project(&s.uptime, now, "milliseconds")?);
    let current = measurements
        .values()
        .filter(|m| m["view"]["availability"] == "Current")
        .count();
    let outcome = match current {
        7 => Outcome::Success,
        0 => Outcome::AcquisitionFailure,
        _ => Outcome::PartialSuccess,
    };
    owner.shutdown();
    if owner.lifecycle() != ownership::Lifecycle::Closed {
        return Err(DiagnosticError::internal(ErrorKind::Ownership));
    }
    let completed = clock.now()?;
    now.age(completed)
        .map_err(|_| DiagnosticError::internal(ErrorKind::Time))?;
    Ok(Report {
        schema: "nepteer.system-snapshot-diagnostic.v1",
        revision: option_env!("NEPTEER_DIAGNOSTIC_REVISION").unwrap_or("unverified-local-build"),
        target: if cfg!(all(windows, target_arch = "x86_64", target_env = "msvc")) {
            "x86_64-pc-windows-msvc"
        } else {
            "unsupported-fixture-host"
        },
        request,
        outcome,
        exit_code: outcome.exit_code(),
        families,
        measurements,
        published_ms: now,
        completed_ms: completed,
        cleanup: "all_adapters_returned_buffers_released_owner_closed",
        limitations: [
            "sequential_families_not_atomic",
            "retrieval_age_not_physical_source_age",
            "W3_target_measurements_privileges_and_cost_unverified",
            "W4_production_admission_not_authorized",
        ],
    })
}

/// Serialize before writing so serialization failure cannot emit a partial JSON document.
/// I/O failure may leave partial bytes; exit 74 and stderr are authoritative in that case.
pub fn write_report(report: &Report, writer: &mut impl Write) -> Result<(), DiagnosticError> {
    let mut bytes = serde_json::to_vec(report)
        .map_err(|_| DiagnosticError::internal(ErrorKind::Serialization))?;
    bytes.push(b'\n');
    writer
        .write_all(&bytes)
        .and_then(|_| writer.flush())
        .map_err(|_| DiagnosticError::internal(ErrorKind::Serialization))
}
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Snapshot,
}
pub fn parse_args(args: &[String]) -> Result<Command, Outcome> {
    match args {
        [s] if s == "--help" => Ok(Command::Help),
        [s] if s == "--version" => Ok(Command::Version),
        [s] if s == "--snapshot" => Ok(Command::Snapshot),
        _ => Err(Outcome::InvalidInvocation),
    }
}
