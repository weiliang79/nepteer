//! W1 internal synthetic system snapshot contracts. No application runtime registration.
//! All time values belong to one caller-supplied monotonic millisecond clock per owner.
use serde::Serialize;

pub mod measurements;
pub mod ownership;
pub mod state;
#[cfg(test)]
mod tests;
pub mod topology;

/// Exact integers serialize as decimal strings, including zero; never lossy JS numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Exact(#[serde(serialize_with = "decimal")] pub u64);
fn decimal<S: serde::Serializer>(value: &u64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&value.to_string())
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Tick(pub Exact);
impl Tick {
    pub fn age(self, now: Self) -> Result<Exact, Failure> {
        now.0
             .0
            .checked_sub(self.0 .0)
            .map(Exact)
            .ok_or(Failure::Time)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Capability {
    MEM01,
    MEM02,
    MEM03,
    MEM04,
    MEM05,
    CPU03,
    SYS01,
}
pub const CAPABILITIES: [Capability; 7] = [
    Capability::MEM01,
    Capability::MEM02,
    Capability::MEM03,
    Capability::MEM04,
    Capability::MEM05,
    Capability::CPU03,
    Capability::SYS01,
];
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Domain {
    SystemSnapshot,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Backend {
    SyntheticV1,
    WindowsDiagnosticV1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Source {
    pub backend: Backend,
    pub identity: Exact,
    pub generation: Exact,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Family {
    Physical,
    Commit,
    Topology,
    Uptime,
}
impl Family {
    pub fn index(self) -> usize {
        match self {
            Self::Physical => 0,
            Self::Commit => 1,
            Self::Topology => 2,
            Self::Uptime => 3,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Failure {
    Unsupported,
    Temporary,
    Acquisition,
    Missing,
    Bounds,
    Overflow,
    ZeroDenominator,
    Record,
    Duplicate,
    Coverage,
    Time,
    Discontinuity,
    Closed,
    Busy,
    NoDemand,
    Superseded,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Request {
    pub source: Source,
    pub sequence: Exact,
    pub started: Tick,
}
/// Retrieval observation time, not physical source time. None means unknown retrieval time.
/// Failure may have no observation time; successful W1 observations require a known time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample<T> {
    pub observed: Option<Tick>,
    pub completed: Tick,
    pub result: Result<T, Failure>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Physical(Sample<measurements::PhysicalInput>),
    Commit(Sample<measurements::CommitInput>),
    Topology(Sample<topology::TopologyInput>),
    Uptime(Sample<Option<u64>>),
}
impl Input {
    pub fn family(&self) -> Family {
        match self {
            Self::Physical(_) => Family::Physical,
            Self::Commit(_) => Family::Commit,
            Self::Topology(_) => Family::Topology,
            Self::Uptime(_) => Family::Uptime,
        }
    }
    pub fn timing(&self) -> (Option<Tick>, Tick, bool) {
        match self {
            Self::Physical(s) => (s.observed, s.completed, s.result.is_ok()),
            Self::Commit(s) => (s.observed, s.completed, s.result.is_ok()),
            Self::Topology(s) => (s.observed, s.completed, s.result.is_ok()),
            Self::Uptime(s) => (s.observed, s.completed, s.result.is_ok()),
        }
    }
}
/// Narrow acquisition seam: W2 constructs these inputs after separately approved native work.
/// Driving completion is explicit, allowing independently delayed/out-of-order families.
/// No trait, thread pool or native ABI is needed to supply one typed completion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    pub request: Request,
    pub input: Input,
}
