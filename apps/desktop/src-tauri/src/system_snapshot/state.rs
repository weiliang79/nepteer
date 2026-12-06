use super::{measurements::*, topology::Topology, *};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Observation<T> {
    pub request: Request,
    pub observed: Tick,
    pub completed: Tick,
    pub value: T,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Attempt {
    pub request: Request,
    pub observed: Option<Tick>,
    pub completed: Tick,
    pub error: Option<Failure>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Slot<T> {
    pub latest: Option<Attempt>,
    pub last_valid: Option<Observation<T>>,
}
impl<T> Default for Slot<T> {
    fn default() -> Self {
        Self {
            latest: None,
            last_valid: None,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Availability {
    NotObserved,
    Unavailable,
    Current,
    Stale,
    Retained,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct View<'a, T> {
    pub availability: Availability,
    pub observation: Option<&'a Observation<T>>,
    pub age_ms: Option<Exact>,
    pub latest: &'a Option<Attempt>,
}
impl<T> Slot<T> {
    fn update(
        &mut self,
        request: Request,
        observed: Option<Tick>,
        completed: Tick,
        result: Result<T, Failure>,
    ) {
        self.latest = Some(Attempt {
            request,
            observed,
            completed,
            error: result.as_ref().err().copied(),
        });
        if let (Ok(value), Some(observed)) = (result, observed) {
            self.last_valid = Some(Observation {
                request,
                observed,
                completed,
                value,
            });
        }
    }
    /// max_age is an explicit caller policy, not a production default or refresh cadence.
    pub fn view(&self, now: Tick, max_age_ms: Option<u64>) -> Result<View<'_, T>, Failure> {
        if self.latest.as_ref().is_some_and(|a| a.completed > now) {
            return Err(Failure::Time);
        }
        let suppressed = self
            .latest
            .as_ref()
            .is_some_and(|a| a.error == Some(Failure::Unsupported));
        let observation = if suppressed {
            None
        } else {
            self.last_valid.as_ref()
        };
        let age_ms = observation.map(|o| o.observed.age(now)).transpose()?;
        let availability = match observation {
            None if self.latest.is_none() => Availability::NotObserved,
            None => Availability::Unavailable,
            Some(_) if self.latest.as_ref().is_some_and(|a| a.error.is_some()) => {
                Availability::Retained
            }
            Some(_) if max_age_ms.zip(age_ms).is_some_and(|(max, age)| age.0 > max) => {
                Availability::Stale
            }
            Some(_) => Availability::Current,
        };
        Ok(View {
            availability,
            observation,
            age_ms,
            latest: &self.latest,
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct State {
    pub domain: Domain,
    source: Source,
    active: Option<Request>,
    received: [bool; 4],
    last_completed: Option<Tick>,
    pub total: Slot<Bytes>,
    pub available: Slot<Bytes>,
    pub used: Slot<Bytes>,
    pub utilization: Slot<Utilization>,
    pub commit: Slot<Commit>,
    pub topology: Slot<Topology>,
    pub uptime: Slot<Uptime>,
}
impl State {
    pub fn new(source: Source) -> Self {
        Self {
            domain: Domain::SystemSnapshot,
            source,
            active: None,
            received: [false; 4],
            last_completed: None,
            total: Slot::default(),
            available: Slot::default(),
            used: Slot::default(),
            utilization: Slot::default(),
            commit: Slot::default(),
            topology: Slot::default(),
            uptime: Slot::default(),
        }
    }
    pub fn source(&self) -> Source {
        self.source
    }
    pub fn reset(&mut self) -> Result<(), Failure> {
        let generation = self
            .source
            .generation
            .0
            .checked_add(1)
            .ok_or(Failure::Overflow)?;
        *self = Self::new(Source {
            generation: Exact(generation),
            ..self.source
        });
        Ok(())
    }
    pub fn begin(&mut self, request: Request) -> Result<(), Failure> {
        if request.source != self.source
            || self.active.is_some_and(|a| request.sequence <= a.sequence)
        {
            return Err(Failure::Superseded);
        }
        // The owner supplies monotonically advancing admission time in one clock domain.
        if self.active.is_some_and(|a| request.started < a.started)
            || self.last_completed.is_some_and(|t| request.started < t)
        {
            return Err(Failure::Time);
        }
        self.active = Some(request);
        self.received = [false; 4];
        Ok(())
    }
    pub fn apply(&mut self, completion: Completion) -> Result<(), Failure> {
        let request = completion.request;
        let family = completion.input.family();
        if self.active != Some(request) || request.source != self.source {
            return Err(Failure::Superseded);
        }
        if self.received[family.index()] {
            return Err(Failure::Superseded);
        }
        let (observed, completed, success) = completion.input.timing();
        if completed < request.started
            || observed.is_some_and(|t| t < request.started || t > completed)
            || (success && observed.is_none())
        {
            return Err(Failure::Time);
        }
        self.received[family.index()] = true;
        self.last_completed = Some(self.last_completed.map_or(completed, |t| t.max(completed)));
        match completion.input {
            Input::Physical(s) => {
                let p = s.result.map(PhysicalInput::validate);
                self.total.update(
                    request,
                    observed,
                    completed,
                    p.clone().and_then(|p| p.total),
                );
                self.available.update(
                    request,
                    observed,
                    completed,
                    p.clone().and_then(|p| p.available),
                );
                self.used
                    .update(request, observed, completed, p.clone().and_then(|p| p.used));
                self.utilization.update(
                    request,
                    observed,
                    completed,
                    p.and_then(|p| p.utilization),
                );
            }
            Input::Commit(s) => self.commit.update(
                request,
                observed,
                completed,
                s.result.and_then(CommitInput::validate),
            ),
            Input::Topology(s) => self.topology.update(
                request,
                observed,
                completed,
                s.result.and_then(topology::TopologyInput::validate),
            ),
            Input::Uptime(s) => {
                let value = s.result.and_then(Uptime::validate).and_then(|u| {
                    if self
                        .uptime
                        .last_valid
                        .as_ref()
                        .is_some_and(|o| u.milliseconds < o.value.milliseconds)
                    {
                        Err(Failure::Discontinuity)
                    } else {
                        Ok(u)
                    }
                });
                self.uptime.update(request, observed, completed, value);
            }
        }
        Ok(())
    }
    pub fn all_received(&self) -> bool {
        self.received.iter().all(|v| *v)
    }
}
