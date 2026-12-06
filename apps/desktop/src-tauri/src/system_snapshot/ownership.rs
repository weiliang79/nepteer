//! Explicit deterministic transitions; no worker, scheduling cadence or cancellation claim.
use super::{state::State, *};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Consumer {
    Dashboard,
    Qam,
}
impl Consumer {
    fn index(self) -> usize {
        match self {
            Self::Dashboard => 0,
            Self::Qam => 1,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Lifecycle {
    Idle,
    InFlight,
    PendingCleanup,
    Closed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Flight {
    request: Request,
    cancelled: bool,
}
pub struct Owner {
    state: State,
    demand: [bool; 2],
    flight: Option<Flight>,
    next: u64,
    closing: bool,
}
impl Owner {
    /// Standalone W2 owner: one diagnostic demand, no application consumers instantiated.
    /// Uses the first demand slot internally; existing two-consumer transitions are unchanged.
    pub fn diagnostic(source: Source) -> Self {
        Self {
            demand: [true, false],
            ..Self::new(source)
        }
    }
    pub fn new(source: Source) -> Self {
        Self {
            state: State::new(source),
            demand: [false; 2],
            flight: None,
            next: 0,
            closing: false,
        }
    }
    pub fn state(&self) -> &State {
        &self.state
    }
    pub fn interest(&mut self, consumer: Consumer, interested: bool) -> Result<(), Failure> {
        if self.closing {
            return Err(Failure::Closed);
        }
        self.demand[consumer.index()] = interested;
        if !self.demand.iter().any(|v| *v) {
            if let Some(f) = &mut self.flight {
                f.cancelled = true;
            }
        }
        Ok(())
    }
    pub fn lifecycle(&self) -> Lifecycle {
        match self.flight {
            Some(f) if f.cancelled => Lifecycle::PendingCleanup,
            Some(_) => Lifecycle::InFlight,
            None if self.closing => Lifecycle::Closed,
            None => Lifecycle::Idle,
        }
    }
    pub fn admit(&mut self, now: Tick) -> Result<Request, Failure> {
        if self.closing {
            return Err(Failure::Closed);
        }
        if self.flight.is_some() {
            return Err(Failure::Busy);
        }
        if !self.demand.iter().any(|v| *v) {
            return Err(Failure::NoDemand);
        }
        let sequence = self.next.checked_add(1).ok_or(Failure::Overflow)?;
        let request = Request {
            source: self.state.source(),
            sequence: Exact(sequence),
            started: now,
        };
        self.state.begin(request)?;
        self.next = sequence;
        self.flight = Some(Flight {
            request,
            cancelled: false,
        });
        Ok(request)
    }
    /// Family completion publishes only in the still-owned, interested, current context.
    pub fn deliver(&mut self, completion: Completion) -> Result<(), Failure> {
        match self.flight {
            Some(f) if f.request == completion.request && !f.cancelled && !self.closing => {
                self.state.apply(completion)
            }
            _ => Err(Failure::Superseded),
        }
    }
    /// Both consumers borrow the exact same immutable state; no delivery queue or clones.
    pub fn publication(&self, consumer: Consumer) -> Option<&State> {
        (!self.closing && self.demand[consumer.index()] && self.flight.is_none_or(|f| !f.cancelled))
            .then_some(&self.state)
    }
    /// Only actual acquisition/resource cleanup completion releases the single slot.
    /// A live operation must deliver all four outcomes (including explicit failures).
    pub fn finish(&mut self, request: Request) -> Result<(), Failure> {
        match self.flight {
            Some(f) if f.request == request => {
                if !f.cancelled && !self.state.all_received() {
                    return Err(Failure::Busy);
                }
                self.flight = None;
                Ok(())
            }
            _ => Err(Failure::Superseded),
        }
    }
    pub fn reset(&mut self) -> Result<(), Failure> {
        if self.closing {
            return Err(Failure::Closed);
        }
        self.state.reset()?;
        if let Some(f) = &mut self.flight {
            f.cancelled = true;
        }
        Ok(())
    }
    pub fn shutdown(&mut self) {
        self.closing = true;
        self.demand = [false; 2];
        if let Some(f) = &mut self.flight {
            f.cancelled = true;
        }
    }
}
