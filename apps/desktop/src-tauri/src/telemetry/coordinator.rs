//! Process-local ownership; no battery cache, waiter queue, timer or native cancellation.
use super::{provider_for, selected_source, windows, DataSource, ProviderMode, Snapshot};
use std::cell::Cell;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex, Once,
};
use std::thread::JoinHandle;

pub(crate) const BUSY: &str = "Telemetry is busy; try refreshing.";
pub(crate) const CLOSED: &str = "Telemetry is closed.";
pub(crate) const SUPERSEDED: &str = "Telemetry request was superseded by a provider change.";
pub(super) const PENDING: &str =
    "Device: manufacturer/model unavailable; acquisition may still be in progress.";
const CLOSED_BIT: usize = 4;

#[derive(Clone)]
pub(super) enum Identity {
    NotStarted,
    Running,
    Ready(windows::DeviceReading),
    Empty(windows::DeviceReading),
    Failed,
    Closed,
}
struct IdentityOwner {
    state: Identity,
    handle: Option<JoinHandle<()>>,
}

// The installed hook delegates unchanged except inside this private worker boundary.
// catch_unwind alone would print sensitive payloads before returning Err.
thread_local! { static IDENTITY_BOUNDARY: Cell<bool> = const { Cell::new(false) }; }
static HOOK: Once = Once::new();
fn install_identity_hook() {
    HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !IDENTITY_BOUNDARY.try_with(Cell::get).unwrap_or(false) {
                previous(info);
            }
        }));
    });
}
fn identity_result(acquire: impl FnOnce() -> Result<windows::DeviceReading, ()>) -> Identity {
    IDENTITY_BOUNDARY.with(|flag| flag.set(true));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // Acquire must destroy all thread-local native resources before returning.
        acquire().map(windows::normalize_identity)
    }));
    // Drop a caught payload here, still within the narrowly scoped hook boundary.
    let state = match result {
        Ok(Ok(value)) if value.manufacturer.is_some() || value.model.is_some() => {
            Identity::Ready(value)
        }
        Ok(Ok(value)) => Identity::Empty(value),
        Ok(Err(())) => Identity::Failed,
        Err(payload) => {
            drop(payload);
            Identity::Failed
        }
    };
    IDENTITY_BOUNDARY.with(|flag| flag.set(false));
    state
}

pub(crate) struct Coordinator {
    // One atomic word linearizes power admission with closure. Low bits are permits.
    power: AtomicUsize,
    identity: Mutex<IdentityOwner>,
    adapters: Adapters,
}
type PowerTask = Box<dyn FnOnce() -> Result<Snapshot, String> + Send>;
type IdentityJob = Box<dyn FnOnce() + Send>;
type IdentitySpawner = Arc<dyn Fn(IdentityJob) -> std::io::Result<JoinHandle<()>> + Send + Sync>;
type Submission = tauri::async_runtime::JoinHandle<Result<Snapshot, String>>;
#[derive(Clone)]
pub(super) struct Adapters {
    pub submit: Arc<dyn Fn(PowerTask) -> Result<Submission, String> + Send + Sync>,
    pub power: Arc<dyn Fn() -> Result<windows::PowerReading, u32> + Send + Sync>,
    pub identity: Arc<dyn Fn() -> Result<windows::DeviceReading, ()> + Send + Sync>,
    pub timestamp: Arc<dyn Fn() -> Result<u64, String> + Send + Sync>,
    pub spawn: IdentitySpawner,
}
impl Default for Coordinator {
    fn default() -> Self {
        Self::new(Adapters {
            submit: Arc::new(|job| Ok(tauri::async_runtime::spawn_blocking(job))),
            power: Arc::new(windows::read_power),
            identity: Arc::new(windows::read_device),
            timestamp: Arc::new(super::timestamp),
            spawn: Arc::new(|job| {
                std::thread::Builder::new()
                    .name("nepteer-identity".into())
                    .spawn(job)
            }),
        })
    }
}
impl Coordinator {
    pub(super) fn new(adapters: Adapters) -> Self {
        install_identity_hook();
        Self {
            power: AtomicUsize::new(0),
            identity: Mutex::new(IdentityOwner {
                state: Identity::NotStarted,
                handle: None,
            }),
            adapters,
        }
    }
    pub(crate) fn is_closed(&self) -> bool {
        self.power.load(Ordering::SeqCst) & CLOSED_BIT != 0
    }
    pub(super) fn admit(self: &Arc<Self>) -> Result<PowerPermit, String> {
        self.power
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |state| {
                (state & CLOSED_BIT == 0 && state < 2).then_some(state + 1)
            })
            .map(|_| PowerPermit(self.clone()))
            .map_err(|state| {
                if state & CLOSED_BIT != 0 {
                    CLOSED
                } else {
                    BUSY
                }
                .into()
            })
    }
    pub(super) fn start_identity(self: &Arc<Self>) {
        // Contention never withholds battery work. Another launcher or shutdown owns it.
        let Ok(mut owner) = self.identity.try_lock() else {
            return;
        };
        if self.is_closed() || !matches!(owner.state, Identity::NotStarted) {
            return;
        }
        owner.state = Identity::Running; // consumes the only attempt before spawn
        let worker = self.clone();
        // Spawn and close share this short lock. Native acquisition NEVER holds it.
        // Thus the sole launch precedes Closed, or close prevents the launch entirely.
        match (self.adapters.spawn)(Box::new(move || {
            let result = identity_result(|| (worker.adapters.identity)());
            let mut owner = worker.identity.lock().unwrap_or_else(|e| e.into_inner());
            if !worker.is_closed() {
                owner.state = result;
            }
        })) {
            Ok(handle) => owner.handle = Some(handle),
            Err(_) => owner.state = Identity::Failed,
        }
    }
    pub(super) fn observe(&self) -> Identity {
        self.identity
            .try_lock()
            .map(|owner| owner.state.clone())
            .unwrap_or(Identity::Running)
    }
    pub(super) fn snapshot(&self) -> Result<Snapshot, String> {
        let power = (self.adapters.power)();
        let identity = self.observe(); // no blocking identity observation
        windows::snapshot_with_identity(power, identity, (self.adapters.timestamp)())
    }
    pub(crate) fn close(&self) {
        let mut owner = self.identity.lock().unwrap_or_else(|e| e.into_inner());
        self.power.fetch_or(CLOSED_BIT, Ordering::SeqCst);
        owner.state = Identity::Closed;
        // Detach only. No join, native cancellation or COM cleanup claim.
        owner.handle.take();
    }
}
pub(super) struct PowerPermit(Arc<Coordinator>);
impl Drop for PowerPermit {
    fn drop(&mut self) {
        self.0.power.fetch_sub(1, Ordering::SeqCst);
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Selection {
    pub mode: ProviderMode,
    pub(super) generation: u64,
}
struct Selected {
    value: Selection,
    exhausted: bool,
}
pub(crate) struct Session {
    selected: Mutex<Selected>,
    pub coordinator: Arc<Coordinator>,
    host_is_windows: bool,
}
impl Default for Session {
    fn default() -> Self {
        Self::new(Arc::new(Coordinator::default()), cfg!(windows))
    }
}
impl Session {
    pub(super) fn source(&self, selection: Selection) -> DataSource {
        selected_source(selection.mode, self.host_is_windows)
    }
    pub(super) fn publish(&self, selection: Selection, publish: impl FnOnce()) {
        let Ok(selected) = self.selected.lock() else {
            return;
        };
        if !self.coordinator.is_closed()
            && !selected.exhausted
            && selected.value.generation == selection.generation
        {
            publish();
        }
    }
    pub(super) fn new(coordinator: Arc<Coordinator>, host_is_windows: bool) -> Self {
        Self {
            selected: Mutex::new(Selected {
                value: Selection {
                    mode: ProviderMode::Auto,
                    generation: 0,
                },
                exhausted: false,
            }),
            coordinator,
            host_is_windows,
        }
    }
    pub(crate) fn select(&self, mode: Option<ProviderMode>) -> Result<(Selection, bool), String> {
        let mut selected = self
            .selected
            .lock()
            .map_err(|_| "Provider session is unavailable.")?;
        if self.coordinator.is_closed() {
            return Err(CLOSED.into());
        }
        if selected.exhausted {
            return Err(SUPERSEDED.into());
        }
        let changed = mode.is_some_and(|mode| mode != selected.value.mode);
        if changed {
            let Some(next) = selected.value.generation.checked_add(1) else {
                selected.exhausted = true;
                return Err(SUPERSEDED.into());
            };
            selected.value = Selection {
                mode: mode.unwrap(),
                generation: next,
            };
        }
        Ok((selected.value, changed))
    }
    fn validate(&self, selection: Selection) -> Result<(), String> {
        let selected = self
            .selected
            .lock()
            .map_err(|_| "Provider session is unavailable.")?;
        if self.coordinator.is_closed() {
            return Err(CLOSED.into());
        }
        if selected.exhausted || selection.generation != selected.value.generation {
            return Err(SUPERSEDED.into());
        }
        Ok(())
    }
    // Submission happens synchronously before this method returns its future. The
    // closure owns its permit even if the future/IPC caller is immediately dropped.
    pub(crate) fn read(
        self: &Arc<Self>,
        selection: Selection,
    ) -> impl std::future::Future<Output = Result<Snapshot, String>> {
        let prepared = self.prepare(selection);
        let session = self.clone();
        async move {
            let result = match prepared {
                Ok(task) => task
                    .await
                    .map_err(|_| "Telemetry worker failed; try refreshing.".to_string())
                    .and_then(|v| v),
                Err(error) => Err(error),
            };
            session.validate(selection)?;
            result
        }
    }
    fn prepare(
        &self,
        selection: Selection,
    ) -> Result<tauri::async_runtime::JoinHandle<Result<Snapshot, String>>, String> {
        self.validate(selection)?;
        let permit = if selected_source(selection.mode, self.host_is_windows) == DataSource::Windows
        {
            let permit = self.coordinator.admit()?;
            self.coordinator.start_identity();
            Some(permit)
        } else {
            None
        };
        let provider = provider_for(
            selection.mode,
            self.coordinator.clone(),
            self.host_is_windows,
        );
        (self.coordinator.adapters.submit)(Box::new(move || {
            let _permit = permit;
            provider.snapshot()
        }))
    }
}

#[cfg(test)]
mod tests;
