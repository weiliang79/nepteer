//! Visibility-aware automatic battery scheduling. No battery cache or native cancellation.
use super::{
    coordinator::{Selection, Session},
    DataSource, Snapshot,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager, Runtime};
use ts_rs::TS;

pub(crate) const AUTOMATIC_REFRESH_INTERVAL: Duration = Duration::from_secs(5);
pub(crate) const EVENT: &str = "telemetry-refresh";
const UNAVAILABLE: &str = "Automatic battery refresh unavailable; use manual Refresh.";

#[derive(Clone, Deserialize, TS)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Interest {
    Open {},
    Update {
        lease: String,
        revision: u32,
        presented: bool,
        pending: bool,
        epoch: Option<u32>,
        acknowledged_cycle: Option<String>,
    },
    Withdraw {
        lease: String,
        revision: u32,
    },
}
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Acknowledgement {
    pub lease: String,
    pub visible: bool,
}
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AutomaticResult {
    pub lease: String,
    pub revision: u32,
    pub generation: String,
    pub cycle: String,
    pub epoch: Option<u32>,
    pub snapshot: Option<Snapshot>,
    pub error: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Consumer {
    Main,
    Qam,
}
impl Consumer {
    pub(crate) fn from_label(label: &str) -> Result<Self, String> {
        match label {
            "main" => Ok(Self::Main),
            "quick-access" => Ok(Self::Qam),
            _ => Err(
                "Automatic telemetry is restricted to the local dashboard and Quick Access.".into(),
            ),
        }
    }
    fn index(self) -> usize {
        match self {
            Self::Main => 0,
            Self::Qam => 1,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Qam => "quick-access",
        }
    }
    fn lease(self, value: u64) -> String {
        format!("{}:{value}", self.label())
    }
    fn parse(self, lease: &str) -> Result<u64, String> {
        lease
            .strip_prefix(&format!("{}:", self.label()))
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|v| *v != 0)
            .ok_or_else(|| UNAVAILABLE.into())
    }
}
#[derive(Clone, Copy, Default)]
pub(crate) struct Visibility {
    pub visible: bool,
    pub epoch: Option<u32>,
}
#[derive(Default)]
struct Slot {
    issued: u64,
    lease: u64,
    revision: u32,
    presented: bool,
    pending: bool,
    epoch: Option<u32>,
    foreground: u32,
    manual: u64,
    withdrawn: bool,
    delivery: Option<u64>,
}
#[derive(Clone)]
struct Recipient {
    consumer: Consumer,
    lease: u64,
    revision: u32,
    epoch: Option<u32>,
    manual: u64,
}
struct Cycle {
    number: u64,
    selection: Selection,
    recipients: Vec<Recipient>,
}
#[derive(Default)]
struct State {
    slots: [Slot; 2],
    deadline: Option<Instant>,
    outstanding: bool,
    cycle: u64,
    closed: bool,
    signal: u64,
    ever_eligible: bool,
    eligible: bool,
}
#[derive(Default)]
pub(crate) struct Automatic {
    state: Mutex<State>,
    changed: Condvar,
}
impl Automatic {
    pub(crate) fn interest(
        &self,
        consumer: Consumer,
        request: Interest,
        now: Instant,
    ) -> Result<Acknowledgement, String> {
        let mut state = self.state.lock().map_err(|_| UNAVAILABLE)?;
        if state.closed {
            return Err(UNAVAILABLE.into());
        }
        let slot = &mut state.slots[consumer.index()];
        let token = match request {
            Interest::Open {} => {
                // Allocation alone never replaces a live registration. An abandoned open
                // response cannot invalidate a newer mounted renderer's interest.
                slot.issued = slot.issued.checked_add(1).ok_or(UNAVAILABLE)?;
                slot.issued
            }
            Interest::Update {
                lease,
                revision,
                presented,
                pending,
                epoch,
                acknowledged_cycle,
            } => {
                let token = consumer.parse(&lease)?;
                if token > slot.issued
                    || token < slot.lease
                    || (token == slot.lease && (slot.withdrawn || revision < slot.revision))
                {
                    return Err(UNAVAILABLE.into());
                }
                if consumer == Consumer::Main && epoch.is_some() {
                    return Err(UNAVAILABLE.into());
                }
                if let Some(ack) = acknowledged_cycle {
                    let cycle = ack.parse::<u64>().map_err(|_| UNAVAILABLE)?;
                    if token == slot.lease && slot.delivery == Some(cycle) {
                        slot.delivery = None;
                    }
                }
                if token == slot.lease && revision == slot.revision {
                    if (slot.presented, slot.pending, slot.epoch) != (presented, pending, epoch) {
                        return Err(UNAVAILABLE.into());
                    }
                    state.signal = state.signal.wrapping_add(1);
                    self.changed.notify_all();
                    return Ok(Acknowledgement {
                        lease,
                        visible: false,
                    });
                }
                slot.lease = token;
                slot.revision = revision;
                slot.presented = presented;
                slot.pending = pending;
                slot.epoch = epoch;
                slot.withdrawn = false;
                slot.delivery = None;
                // Renderer pending is priority only while natively eligible.
                // Reconciliation/handoff apply that policy with fresh visibility;
                // an ineligible renderer must not reset another consumer's deadline.
                if !pending && state.deadline.is_none() && !state.outstanding {
                    state.deadline = Some(now + AUTOMATIC_REFRESH_INTERVAL);
                }
                token
            }
            Interest::Withdraw { lease, revision } => {
                let token = consumer.parse(&lease)?;
                if token > slot.issued
                    || token < slot.lease
                    || (token == slot.lease && revision < slot.revision)
                {
                    return Err(UNAVAILABLE.into());
                }
                slot.lease = token;
                slot.revision = revision;
                slot.presented = false;
                slot.pending = false;
                slot.withdrawn = true;
                slot.delivery = None;
                token
            }
        };
        state.signal = state.signal.wrapping_add(1);
        self.changed.notify_all();
        Ok(Acknowledgement {
            lease: consumer.lease(token),
            visible: false,
        })
    }
    pub(crate) fn invalidate(&self, consumer: Consumer) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let slot = &mut state.slots[consumer.index()];
        slot.lease = slot.issued;
        slot.withdrawn = true;
        slot.presented = false;
        slot.pending = false;
        slot.delivery = None;
        state.signal = state.signal.wrapping_add(1);
        self.changed.notify_all();
    }
    pub(crate) fn wake(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.signal = state.signal.wrapping_add(1);
        self.changed.notify_all();
    }
    pub(crate) fn close(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.closed = true;
        state.deadline = None;
        for slot in &mut state.slots {
            slot.presented = false;
        }
        state.signal = state.signal.wrapping_add(1);
        self.changed.notify_all();
    }
    pub(crate) fn foreground(self: &Arc<Self>, consumer: Consumer) -> Result<Foreground, String> {
        let mut state = self.state.lock().map_err(|_| UNAVAILABLE)?;
        if state.closed {
            return Err(UNAVAILABLE.into());
        }
        let slot = &state.slots[consumer.index()];
        let Some((foreground, manual)) = slot
            .foreground
            .checked_add(1)
            .zip(slot.manual.checked_add(1))
        else {
            state.closed = true;
            state.deadline = None;
            self.changed.notify_all();
            return Err(UNAVAILABLE.into());
        };
        let slot = &mut state.slots[consumer.index()];
        slot.foreground = foreground;
        slot.manual = manual;
        state.deadline = None;
        state.signal = state.signal.wrapping_add(1);
        self.changed.notify_all();
        Ok(Foreground(self.clone(), consumer))
    }
    fn eligible(slot: &Slot, visibility: Visibility) -> bool {
        slot.presented && !slot.withdrawn && visibility.visible && slot.epoch == visibility.epoch
    }
    fn foreground_priority(state: &State, visibility: [Visibility; 2]) -> bool {
        state.slots.iter().zip(visibility).any(|(slot, visible)| {
            // Native request guards remain global, independently of renderer
            // interest. Actual power permits belong to Session's submitted jobs.
            slot.foreground != 0 || (slot.pending && Self::eligible(slot, visible))
        })
    }
    fn begin(
        &self,
        now: Instant,
        visibility: [Visibility; 2],
        selection: Option<Selection>,
    ) -> Option<Cycle> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let eligible = selection.is_some()
            && state
                .slots
                .iter()
                .zip(visibility)
                .any(|(slot, v)| Self::eligible(slot, v) && slot.delivery.is_none());
        if state.closed {
            return None;
        }
        let restored = eligible && !state.eligible && state.ever_eligible;
        state.eligible = eligible;
        state.ever_eligible |= eligible;
        if !eligible {
            state.deadline = None;
            return None;
        }
        if state.outstanding || Self::foreground_priority(&state, visibility) {
            state.deadline = None;
            return None;
        }
        if restored {
            state.deadline = Some(now + AUTOMATIC_REFRESH_INTERVAL);
        }
        let deadline = *state
            .deadline
            .get_or_insert(now + AUTOMATIC_REFRESH_INTERVAL);
        if now < deadline {
            return None;
        }
        let Some(number) = state.cycle.checked_add(1) else {
            state.closed = true;
            state.deadline = None;
            return None;
        };
        state.cycle = number;
        state.outstanding = true;
        state.deadline = None;
        let recipients = [Consumer::Main, Consumer::Qam]
            .into_iter()
            .filter_map(|consumer| {
                let slot = &state.slots[consumer.index()];
                (Self::eligible(slot, visibility[consumer.index()]) && slot.delivery.is_none())
                    .then_some(Recipient {
                        consumer,
                        lease: slot.lease,
                        revision: slot.revision,
                        epoch: slot.epoch,
                        manual: slot.manual,
                    })
            })
            .collect();
        Some(Cycle {
            number,
            selection: selection.unwrap(),
            recipients,
        })
    }
    fn finish(
        &self,
        cycle: Cycle,
        result: Result<Snapshot, String>,
        now: Instant,
        visibility: [Visibility; 2],
        session: &Session,
        mut deliver: impl FnMut(Consumer, AutomaticResult),
    ) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.outstanding = false; // Session::read has awaited the actual submitted task.
        let eligible = state
            .slots
            .iter()
            .zip(visibility)
            .any(|(slot, v)| Self::eligible(slot, v));
        state.deadline =
            (!state.closed && eligible && !Self::foreground_priority(&state, visibility))
                .then_some(now + AUTOMATIC_REFRESH_INTERVAL);
        if state.closed
            || result
                .as_ref()
                .is_err_and(|e| e == super::coordinator::BUSY)
        {
            return;
        }
        session.publish(cycle.selection, || {
            for recipient in cycle.recipients {
                let slot = &mut state.slots[recipient.consumer.index()];
                if !Self::eligible(slot, visibility[recipient.consumer.index()])
                    || slot.lease != recipient.lease
                    || slot.revision != recipient.revision
                    || slot.manual != recipient.manual
                    || slot.foreground != 0
                    || slot.pending
                {
                    continue;
                }
                slot.delivery = Some(cycle.number);
                deliver(
                    recipient.consumer,
                    AutomaticResult {
                        lease: recipient.consumer.lease(recipient.lease),
                        revision: recipient.revision,
                        generation: cycle.selection.generation.to_string(),
                        cycle: cycle.number.to_string(),
                        epoch: recipient.epoch,
                        snapshot: result.as_ref().ok().cloned(),
                        error: result
                            .as_ref()
                            .err()
                            .map(|_| "Automatic battery refresh failed.".into()),
                    },
                );
            }
        });
    }
    fn acquire(
        &self,
        cycle: &mut Cycle,
        session: &Arc<Session>,
        observe_visibility: impl FnOnce() -> [Visibility; 2],
    ) -> impl std::future::Future<Output = Result<Snapshot, String>> {
        // Handoff uses new native observations, not begin's reservation sample.
        // Queries may dispatch to the native event loop: hold neither scheduler
        // nor provider-selection locks here. These are sequential observations,
        // not atomic cross-window visibility or a native cancellation guarantee.
        let visibility = observe_visibility();
        let prepared = {
            let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            cycle.recipients.retain(|recipient| {
                let slot = &state.slots[recipient.consumer.index()];
                Self::eligible(slot, visibility[recipient.consumer.index()])
                    && slot.delivery.is_none()
                    && slot.lease == recipient.lease
                    && slot.revision == recipient.revision
                    && slot.manual == recipient.manual
                    && slot.epoch == recipient.epoch
            });
            if state.closed {
                Err(super::coordinator::CLOSED.to_string())
            } else if cycle.recipients.is_empty() || Self::foreground_priority(&state, visibility) {
                Err(super::coordinator::BUSY.to_string())
            } else {
                // Session::read reserves/submits synchronously, before returning
                // its future. Close/withdraw/manual cannot cross this handoff.
                Ok(session.read(cycle.selection))
            }
        };
        async move {
            match prepared {
                Ok(work) => work.await,
                Err(error) => Err(error),
            }
        }
    }
    pub(crate) fn start<R: Runtime>(
        self: &Arc<Self>,
        app: tauri::AppHandle<R>,
    ) -> Result<(), String> {
        let scheduler = self.clone();
        std::thread::Builder::new()
            .name("nepteer-battery-refresh".into())
            .spawn(move || {
                let session = app.state::<Arc<Session>>().inner().clone();
                loop {
                    let signal = scheduler
                        .state
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .signal;
                    let visibility = native_visibility(&app);
                    let selection = session
                        .select(None)
                        .ok()
                        .map(|v| v.0)
                        .filter(|s| session.source(*s) == DataSource::Windows);
                    if let Some(mut cycle) = scheduler.begin(Instant::now(), visibility, selection)
                    {
                        // One scheduler owner awaits this exact operation. Hiding/provider
                        // changes never replace it or release its real native permit.
                        let result = tauri::async_runtime::block_on(scheduler.acquire(
                            &mut cycle,
                            &session,
                            || native_visibility(&app),
                        ));
                        scheduler.finish(
                            cycle,
                            result,
                            Instant::now(),
                            native_visibility(&app),
                            &session,
                            |consumer, result| {
                                let _ = app.emit_to(consumer.label(), EVENT, result);
                            },
                        );
                    }
                    let state = scheduler.state.lock().unwrap_or_else(|e| e.into_inner());
                    if state.closed {
                        break;
                    }
                    if state.signal != signal {
                        continue;
                    }
                    let timeout = state
                        .deadline
                        .map(|d| d.saturating_duration_since(Instant::now()));
                    if let Some(timeout) = timeout {
                        drop(
                            scheduler
                                .changed
                                .wait_timeout(state, timeout)
                                .unwrap_or_else(|e| e.into_inner()),
                        );
                    } else {
                        drop(
                            scheduler
                                .changed
                                .wait(state)
                                .unwrap_or_else(|e| e.into_inner()),
                        );
                    }
                }
            })
            .map(|_| ())
            .map_err(|_| UNAVAILABLE.into())
    }
}
pub(crate) struct Foreground(Arc<Automatic>, Consumer);
impl Drop for Foreground {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        state.slots[self.1.index()].foreground -= 1;
        if !state.closed && !state.outstanding {
            state.deadline = Some(Instant::now() + AUTOMATIC_REFRESH_INTERVAL);
        }
        state.signal = state.signal.wrapping_add(1);
        self.0.changed.notify_all();
    }
}
pub(crate) fn native_visibility<R: Runtime>(app: &tauri::AppHandle<R>) -> [Visibility; 2] {
    let main = app
        .get_webview_window("main")
        .is_some_and(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(true));
    let qam = crate::quick_access::perform(app, crate::quick_access::Action::Query).ok();
    [
        Visibility {
            visible: main,
            epoch: None,
        },
        Visibility {
            visible: qam.as_ref().is_some_and(|s| s.visible),
            epoch: qam.map(|s| s.epoch),
        },
    ]
}
#[cfg(test)]
pub(super) fn bindings_text() -> String {
    format!("// Generated automatic refresh transport; existing telemetry bindings are unchanged.\nimport type {{ Snapshot }} from \"./bindings\";\n{}\n", [Interest::decl(),Acknowledgement::decl(),AutomaticResult::decl()].map(|s|format!("export {s}")).join("\n"))
}
#[cfg(test)]
mod tests;
