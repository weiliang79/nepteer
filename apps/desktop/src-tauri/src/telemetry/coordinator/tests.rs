use super::windows::{DeviceReading, PowerReading};
use super::*;
use std::sync::{mpsc, Condvar};

fn power() -> Result<PowerReading, u32> {
    Ok(PowerReading {
        ac: 0,
        flags: 0,
        percent: 50,
    })
}
fn identity() -> Result<DeviceReading, ()> {
    Ok(DeviceReading {
        manufacturer: Some(" Valve ".into()),
        model: Some(" Jupiter ".into()),
        oversized: false,
    })
}
fn adapters() -> Adapters {
    Adapters {
        power: Arc::new(power),
        identity: Arc::new(identity),
        timestamp: Arc::new(|| Ok(100)),
        spawn: Arc::new(|job| std::thread::Builder::new().spawn(job)),
        submit: Arc::new(|job| Ok(tauri::async_runtime::spawn_blocking(job))),
    }
}
fn session(adapters: Adapters) -> Arc<Session> {
    Arc::new(Session::new(Arc::new(Coordinator::new(adapters)), true))
}
fn read(session: &Arc<Session>) -> Result<Snapshot, String> {
    let (selected, _) = session.select(None)?;
    tauri::async_runtime::block_on(session.read(selected))
}
fn finish_identity(coordinator: &Arc<Coordinator>) {
    let handle = coordinator.identity.lock().unwrap().handle.take();
    if let Some(handle) = handle {
        handle.join().unwrap();
    }
}
fn start_and_finish(session: &Arc<Session>) {
    let permit = session.coordinator.admit().unwrap();
    session.coordinator.start_identity();
    drop(permit);
    finish_identity(&session.coordinator);
}
fn count(coordinator: &Coordinator) -> usize {
    coordinator.power.load(Ordering::SeqCst) & !CLOSED_BIT
}

// Teardown releases every fake operation even when an assertion unwinds. The
// worker wait predicate is explicit, never an arbitrary timing sleep.
#[derive(Default)]
struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}
impl Gate {
    fn wait(&self) {
        let mut open = self.open.lock().unwrap();
        while !*open {
            open = self.changed.wait(open).unwrap();
        }
    }
    fn release(&self) {
        *self.open.lock().unwrap() = true;
        self.changed.notify_all();
    }
}
#[derive(Default)]
struct Activity {
    count: Mutex<usize>,
    changed: Condvar,
}
impl Activity {
    fn ticket(self: &Arc<Self>) -> Ticket {
        *self.count.lock().unwrap() += 1;
        Ticket(self.clone())
    }
    fn drain(&self) {
        let mut count = self.count.lock().unwrap();
        while *count != 0 {
            count = self.changed.wait(count).unwrap();
        }
    }
}
struct Ticket(Arc<Activity>);
impl Drop for Ticket {
    fn drop(&mut self) {
        *self.0.count.lock().unwrap() -= 1;
        self.0.changed.notify_all();
    }
}
fn track_work(adapters: &mut Adapters) -> Arc<Activity> {
    let activity = Arc::new(Activity::default());
    let tasks = activity.clone();
    let submit = adapters.submit.clone();
    adapters.submit = Arc::new(move |job| {
        let ticket = tasks.ticket();
        submit(Box::new(move || {
            let _ticket = ticket;
            job()
        }))
    });
    let tasks = activity.clone();
    let spawn = adapters.spawn.clone();
    adapters.spawn = Arc::new(move |job| {
        let ticket = tasks.ticket();
        spawn(Box::new(move || {
            let _ticket = ticket;
            job();
        }))
    });
    activity
}
struct Drain {
    activity: Arc<Activity>,
    gates: Vec<Arc<Gate>>,
    session: Arc<Session>,
}
impl Drop for Drain {
    fn drop(&mut self) {
        for gate in &self.gates {
            gate.release();
        }
        finish_identity(&self.session.coordinator);
        self.activity.drain();
    }
}

#[test]
fn c01_c11_c12_ready_identity_preserves_power_outcomes_and_wire_schema() {
    for failed_power in [false, true] {
        for failed_identity in [false, true] {
            let mut a = adapters();
            if failed_power {
                a.power = Arc::new(|| Err(5));
            }
            if failed_identity {
                a.identity = Arc::new(|| Err(()));
            }
            let s = session(a);
            start_and_finish(&s);
            let value = read(&s).unwrap();
            assert_eq!(value.source, DataSource::Windows);
            assert_eq!(
                value.battery_status,
                if failed_power {
                    super::super::BatteryStatus::Error
                } else {
                    super::super::BatteryStatus::Available
                }
            );
            assert_eq!(
                value.device.manufacturer.as_deref(),
                if failed_identity { None } else { Some("Valve") }
            );
            assert_eq!(
                value.device.model.as_deref(),
                if failed_identity {
                    None
                } else {
                    Some("Jupiter")
                }
            );
            assert_eq!(
                value.issues.len(),
                usize::from(failed_power) + usize::from(failed_identity)
            );
            assert_eq!(count(&s.coordinator), 0);
            let json = serde_json::to_value(value).unwrap();
            assert_eq!(json.as_object().unwrap().len(), 12);
            for key in ["cpuTemperatureCelsius", "gpuTemperatureCelsius", "fanRpm"] {
                assert!(json[key].is_null());
            }
            assert_eq!(
                json["capabilities"],
                serde_json::json!({"battery":true,"cpuTemperature":false,"gpuTemperature":false,"fanRpm":false,"hardwareControls":false})
            );
        }
    }
}

#[test]
fn c03_c04_c05_c07_blocked_identity_never_holds_battery_or_mutates_old_snapshot() {
    let gate = Arc::new(Gate::default());
    let worker_gate = gate.clone();
    let (entered, ready) = mpsc::channel();
    let launches = Arc::new(AtomicUsize::new(0));
    let attempts = launches.clone();
    let readings = Arc::new(AtomicUsize::new(0));
    let reads = readings.clone();
    let mut a = adapters();
    a.identity = Arc::new(move || {
        attempts.fetch_add(1, Ordering::SeqCst);
        entered.send(()).unwrap();
        worker_gate.wait();
        identity()
    });
    a.power = Arc::new(move || {
        Ok(PowerReading {
            percent: reads.fetch_add(1, Ordering::SeqCst) as u8,
            ..power().unwrap()
        })
    });
    let activity = track_work(&mut a);
    let s = session(a);
    let _drain = Drain {
        activity,
        gates: vec![gate.clone()],
        session: s.clone(),
    };
    let first = read(&s).unwrap();
    ready.recv().unwrap();
    let original = serde_json::to_string(&first).unwrap();
    for n in 1..20 {
        let value = read(&s).unwrap();
        assert_eq!(value.battery_percent, Some(super::super::Percent(n)));
        assert_eq!(value.issues, [PENDING]);
        assert!(value.device.model.is_none());
        assert_eq!(count(&s.coordinator), 0);
    }
    assert_eq!(launches.load(Ordering::SeqCst), 1);
    assert!(matches!(s.coordinator.observe(), Identity::Running));
    gate.release();
    finish_identity(&s.coordinator);
    assert_eq!(serde_json::to_string(&first).unwrap(), original);
    assert_eq!(readings.load(Ordering::SeqCst), 20); // completion did not read power
    assert_eq!(read(&s).unwrap().device.model.as_deref(), Some("Jupiter"));
    assert_eq!(launches.load(Ordering::SeqCst), 1);
}

#[test]
fn c03_contended_identity_observation_returns_unavailable_without_locking() {
    let s = session(adapters());
    let lock = s.coordinator.identity.lock().unwrap();
    let value = s.coordinator.snapshot().unwrap();
    assert_eq!(value.issues, [PENDING]);
    assert!(value.device.model.is_none());
    drop(lock);
}

#[test]
fn c06_c08_c20_c24_c27_two_actual_tasks_keep_permits_after_caller_abandonment() {
    let gate = Arc::new(Gate::default());
    let worker_gate = gate.clone();
    let (entered, ready) = mpsc::channel();
    let (done, drained) = mpsc::channel();
    let mut a = adapters();
    let identity_gate = gate.clone();
    a.identity = Arc::new(move || {
        identity_gate.wait();
        identity()
    });
    a.power = Arc::new(move || {
        entered.send(()).unwrap();
        worker_gate.wait();
        power()
    });
    a.submit = Arc::new(move |job| {
        let done = done.clone();
        Ok(tauri::async_runtime::spawn_blocking(move || {
            let result = job();
            done.send(()).unwrap();
            result
        }))
    });
    let activity = track_work(&mut a);
    let s = session(a);
    let _drain = Drain {
        activity,
        gates: vec![gate.clone()],
        session: s.clone(),
    };
    let (old, _) = s.select(None).unwrap();
    let first = s.read(old);
    let second = s.read(old);
    ready.recv().unwrap();
    ready.recv().unwrap();
    assert_eq!(count(&s.coordinator), 2);
    drop(first); // IPC caller abandoned; native task still owns its permit
    assert_eq!(read(&s).unwrap_err(), BUSY);
    assert_eq!(count(&s.coordinator), 2);
    let (mock, changed) = s.select(Some(ProviderMode::Mock)).unwrap();
    assert!(changed);
    let value = tauri::async_runtime::block_on(s.read(mock)).unwrap();
    // This adapter reports completion for Mock too. Consume that signal while
    // both Windows jobs are still gated, so the two later receives drain the
    // two actual Windows tasks rather than racing one unfinished permit.
    drained.recv().unwrap();
    assert_eq!(value.source, DataSource::Mock);
    assert_eq!(
        value.device.model.as_deref(),
        Some("Steam Deck LCD (simulated)")
    );
    assert_eq!(count(&s.coordinator), 2);
    assert!(matches!(s.coordinator.observe(), Identity::Running));
    let delivered_mock = serde_json::to_string(&value).unwrap();
    gate.release();
    // Notification was deliberately never delivered: native authority suffices.
    assert_eq!(
        tauri::async_runtime::block_on(second).unwrap_err(),
        SUPERSEDED
    );
    drained.recv().unwrap();
    drained.recv().unwrap();
    assert_eq!(count(&s.coordinator), 0);
    finish_identity(&s.coordinator);
    assert!(matches!(s.coordinator.observe(), Identity::Ready(_)));
    assert_eq!(serde_json::to_string(&value).unwrap(), delivered_mock);
    assert_eq!(read(&s).unwrap().source, DataSource::Mock);
}

#[test]
fn c06_concurrent_launchers_share_one_attempt_across_provider_instances() {
    let attempts = Arc::new(AtomicUsize::new(0));
    let identity_attempts = attempts.clone();
    let mut a = adapters();
    a.identity = Arc::new(move || {
        identity_attempts.fetch_add(1, Ordering::SeqCst);
        identity()
    });
    let s = session(a);
    let barrier = Arc::new(std::sync::Barrier::new(3));
    let mut workers = Vec::new();
    let launches = Arc::new(AtomicUsize::new(0));
    // Real coordinator start is raced; the retained single handle and terminal
    // state prevent replacement even after this quick identity has completed.
    for _ in 0..2 {
        let c = s.coordinator.clone();
        let barrier = barrier.clone();
        let launches = launches.clone();
        workers.push(std::thread::spawn(move || {
            barrier.wait();
            c.start_identity();
            launches.fetch_add(1, Ordering::SeqCst);
        }));
    }
    barrier.wait();
    for worker in workers {
        worker.join().unwrap();
    }
    finish_identity(&s.coordinator);
    assert_eq!(launches.load(Ordering::SeqCst), 2);
    assert_eq!(attempts.load(Ordering::SeqCst), 1);
    assert!(matches!(s.coordinator.observe(), Identity::Ready(_)));
    let owner = s.coordinator.identity.lock().unwrap();
    assert!(owner.handle.is_none());
    drop(owner);
    for _ in 0..3 {
        let provider = provider_for(ProviderMode::Auto, s.coordinator.clone(), true);
        assert!(provider.snapshot().unwrap().device.model.is_some());
    }
    assert!(s.coordinator.identity.lock().unwrap().handle.is_none());
}

#[test]
fn c17_c18_normalized_bounded_cache_terminal_states_and_restart() {
    for value in [
        None,
        Some(""),
        Some("  "),
        Some("UNKNOWN"),
        Some("None"),
        Some("Not specified"),
        Some("Default string"),
        Some("To be filled by O.E.M."),
        Some("System manufacturer"),
        Some("System product name"),
    ] {
        let mut a = adapters();
        let value = value.map(str::to_owned);
        a.identity = Arc::new(move || {
            Ok(DeviceReading {
                manufacturer: value.clone(),
                ..DeviceReading::default()
            })
        });
        let s = session(a);
        start_and_finish(&s);
        assert!(matches!(s.coordinator.observe(), Identity::Empty(_)));
        assert!(read(&s).unwrap().issues.is_empty());
        for _ in 0..3 {
            s.coordinator.start_identity();
        }
        assert!(s.coordinator.identity.lock().unwrap().handle.is_none());
    }
    for (manufacturer, model, oversized, has_identity) in [
        (Some(" Valve ".into()), None, false, true),
        (None, Some(" Jupiter ".into()), false, true),
        (Some("a".repeat(1024)), Some("é".repeat(513)), true, true),
        (Some("a".repeat(1025)), Some("Jupiter".into()), true, true),
        (Some("a".repeat(1025)), Some("é".repeat(513)), true, false),
    ] {
        let mut a = adapters();
        a.identity = Arc::new(move || {
            Ok(DeviceReading {
                manufacturer: manufacturer.clone(),
                model: model.clone(),
                oversized: false,
            })
        });
        let s = session(a);
        start_and_finish(&s);
        let value = read(&s).unwrap();
        assert_eq!(!value.issues.is_empty(), oversized);
        assert!(value
            .device
            .manufacturer
            .as_ref()
            .is_none_or(|v| v.len() <= 1024));
        assert!(value.device.model.as_ref().is_none_or(|v| v.len() <= 1024));
        let (mock, _) = s.select(Some(ProviderMode::Mock)).unwrap();
        assert_eq!(
            tauri::async_runtime::block_on(s.read(mock)).unwrap().source,
            DataSource::Mock
        );
        s.select(Some(ProviderMode::Auto)).unwrap();
        let next = read(&s).unwrap();
        assert_eq!(
            next.device.manufacturer.is_some() || next.device.model.is_some(),
            has_identity
        );
        assert_eq!(
            matches!(s.coordinator.observe(), Identity::Ready(_)),
            has_identity
        );
    }
    let s = session(adapters());
    assert!(matches!(s.coordinator.observe(), Identity::NotStarted));
}

#[test]
fn c19_c29_close_during_identity_discards_publication_without_joining() {
    let gate = Arc::new(Gate::default());
    let worker_gate = gate.clone();
    let (entered, ready) = mpsc::channel();
    let (finished, drained) = mpsc::channel();
    let mut a = adapters();
    a.identity = Arc::new(move || {
        entered.send(()).unwrap();
        worker_gate.wait();
        identity()
    });
    a.spawn = Arc::new(move |job| {
        let finished = finished.clone();
        std::thread::Builder::new().spawn(move || {
            job();
            finished.send(()).unwrap();
        })
    });
    let activity = track_work(&mut a);
    let s = session(a);
    let _drain = Drain {
        activity,
        gates: vec![gate.clone()],
        session: s.clone(),
    };
    read(&s).unwrap();
    ready.recv().unwrap();
    s.coordinator.close(); // completion gate remains held; proves no mandatory join
    assert!(s.coordinator.identity.lock().unwrap().handle.is_none());
    assert_eq!(read(&s).unwrap_err(), CLOSED);
    assert_eq!(s.coordinator.admit().err().unwrap(), CLOSED);
    s.coordinator.start_identity();
    gate.release();
    drained.recv().unwrap();
    assert!(matches!(s.coordinator.observe(), Identity::Closed));
    assert_eq!(count(&s.coordinator), 0);
}

#[test]
fn c25_spawn_failure_is_terminal_and_does_not_fall_back() {
    let calls = Arc::new(AtomicUsize::new(0));
    let called = calls.clone();
    let mut a = adapters();
    a.spawn = Arc::new(move |_| {
        called.fetch_add(1, Ordering::SeqCst);
        Err(std::io::Error::other("synthetic private launch error"))
    });
    let s = session(a);
    for _ in 0..5 {
        let value = read(&s).unwrap();
        assert!(value.battery_percent.is_some());
        assert_eq!(
            value.issues,
            ["Device: manufacturer/model query failed or returned no result."]
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(matches!(s.coordinator.observe(), Identity::Failed));
}

#[test]
fn c26_cleanup_must_return_before_identity_publication() {
    struct Cleanup {
        gate: Arc<Gate>,
        entered: mpsc::Sender<()>,
    }
    impl Drop for Cleanup {
        fn drop(&mut self) {
            self.entered.send(()).unwrap();
            self.gate.wait();
        }
    }
    let gate = Arc::new(Gate::default());
    let worker_gate = gate.clone();
    let (entered, ready) = mpsc::channel();
    let mut a = adapters();
    a.identity = Arc::new(move || {
        let _native = Cleanup {
            gate: worker_gate.clone(),
            entered: entered.clone(),
        };
        identity()
    });
    let activity = track_work(&mut a);
    let s = session(a);
    let _drain = Drain {
        activity,
        gates: vec![gate.clone()],
        session: s.clone(),
    };
    read(&s).unwrap();
    ready.recv().unwrap();
    for _ in 0..5 {
        assert!(read(&s).unwrap().device.model.is_none());
    }
    assert!(matches!(s.coordinator.observe(), Identity::Running));
    gate.release();
    finish_identity(&s.coordinator);
    assert_eq!(read(&s).unwrap().device.model.as_deref(), Some("Jupiter"));
}

#[test]
fn c28_timestamp_errors_release_permits_and_backward_time_does_not_order_requests() {
    let clock = Arc::new(AtomicUsize::new(0));
    let tick = clock.clone();
    let mut a = adapters();
    a.timestamp = Arc::new(move || match tick.fetch_add(1, Ordering::SeqCst) {
        0 => Err("system clock precedes Unix epoch".into()),
        1 => Err("timestamp exceeds supported range".into()),
        2 => Ok(200),
        _ => Ok(100),
    });
    let s = session(a);
    start_and_finish(&s);
    assert_eq!(read(&s).unwrap_err(), "system clock precedes Unix epoch");
    assert_eq!(count(&s.coordinator), 0);
    assert_eq!(read(&s).unwrap_err(), "timestamp exceeds supported range");
    assert_eq!(count(&s.coordinator), 0);
    let first = read(&s).unwrap();
    let next = read(&s).unwrap();
    assert!(next.captured_at_unix_ms < first.captured_at_unix_ms);
}

#[test]
fn provider_generation_changes_only_with_mode_and_exhaustion_fails_closed() {
    let s = session(adapters());
    let (first, _) = s.select(None).unwrap();
    let (same, changed) = s.select(Some(ProviderMode::Auto)).unwrap();
    assert!(!changed);
    assert_eq!(first.generation, same.generation);
    let (next, changed) = s.select(Some(ProviderMode::Mock)).unwrap();
    assert!(changed);
    assert_eq!(next.generation, first.generation + 1);
    assert_eq!(s.validate(first).unwrap_err(), SUPERSEDED);
    s.selected.lock().unwrap().value.generation = u64::MAX;
    assert!(s.select(Some(ProviderMode::Auto)).is_err());
    assert!(s.select(None).is_err());
    assert!(s.validate(next).is_err());
}

#[test]
fn submission_failure_and_operation_unwind_release_actual_permits() {
    let mut a = adapters();
    a.submit = Arc::new(|_| Err("Telemetry worker failed; try refreshing.".into()));
    let s = session(a);
    assert!(read(&s).is_err());
    assert_eq!(count(&s.coordinator), 0);
    finish_identity(&s.coordinator);
    let mut a = adapters();
    a.power = Arc::new(|| panic!("synthetic power unwind"));
    let s = session(a);
    assert_eq!(
        read(&s).unwrap_err(),
        "Telemetry worker failed; try refreshing."
    );
    assert_eq!(count(&s.coordinator), 0);
    finish_identity(&s.coordinator);
}

#[test]
fn c23_c25_identity_panic_privacy_subprocess() {
    const CHILD: &str = "NEPTEER_IDENTITY_PANIC_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let mut a = adapters();
        a.identity = Arc::new(|| {
            Err::<DeviceReading, _>("fake-user fake-host fake-serial".to_owned()).map_err(|_| ())
        });
        let error_session = session(a);
        start_and_finish(&error_session);
        let error_json = serde_json::to_string(&read(&error_session).unwrap()).unwrap();
        assert!(!error_json.contains("fake-"));
        let mut a = adapters();
        a.identity = Arc::new(|| panic!("fake-user fake-host fake-serial"));
        let s = session(a);
        start_and_finish(&s);
        let value = read(&s).unwrap();
        let json = serde_json::to_string(&value).unwrap();
        assert!(!json.contains("fake-"));
        assert!(matches!(s.coordinator.observe(), Identity::Failed));
        s.coordinator.start_identity();
        assert!(s.coordinator.identity.lock().unwrap().handle.is_none());
        // A normal panic outside the identity thread must still reach the prior hook.
        let _ = std::panic::catch_unwind(|| panic!("ordinary-panic-hook-preserved"));
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "telemetry::coordinator::tests::c23_c25_identity_panic_privacy_subprocess",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(output.status.success());
    for bytes in [&output.stdout, &output.stderr] {
        let output = String::from_utf8_lossy(bytes);
        assert!(!output.contains("fake-user"));
        assert!(!output.contains("fake-host"));
        assert!(!output.contains("fake-serial"));
    }
    assert!(String::from_utf8_lossy(&output.stderr).contains("ordinary-panic-hook-preserved"));
}

#[test]
fn c29_shutdown_linearizes_with_reserved_launch_and_power_admission() {
    let gate = Arc::new(Gate::default());
    let spawning = gate.clone();
    let (entered, reserved) = mpsc::channel();
    let (done, drained) = mpsc::channel();
    let mut a = adapters();
    a.spawn = Arc::new(move |job| {
        entered.send(()).unwrap();
        spawning.wait();
        let done = done.clone();
        std::thread::Builder::new().spawn(move || {
            job();
            done.send(()).unwrap();
        })
    });
    let activity = track_work(&mut a);
    let s = session(a);
    let _drain = Drain {
        activity,
        gates: vec![gate.clone()],
        session: s.clone(),
    };
    let c = s.coordinator.clone();
    let launcher = std::thread::spawn(move || c.start_identity());
    reserved.recv().unwrap(); // Running reserved; thread creation not yet executed
    let c = s.coordinator.clone();
    let closer = std::thread::spawn(move || c.close());
    // Close cannot linearize through the reserved spawn. Admission still has its
    // own atomic order; an already admitted task remains owned across closure.
    assert!(!s.coordinator.is_closed());
    let permit = s.coordinator.admit().unwrap();
    gate.release();
    launcher.join().unwrap();
    closer.join().unwrap();
    drained.recv().unwrap();
    assert!(s.coordinator.is_closed());
    assert_eq!(count(&s.coordinator), 1);
    assert!(s.coordinator.admit().is_err());
    drop(permit);
    assert_eq!(count(&s.coordinator), 0);
    assert!(matches!(s.coordinator.observe(), Identity::Closed));
    let s = session(adapters());
    s.coordinator.close();
    s.coordinator.start_identity();
    assert!(s.coordinator.identity.lock().unwrap().handle.is_none());
    assert!(s.coordinator.admit().is_err());
    let s = session(adapters());
    start_and_finish(&s);
    s.coordinator.close();
    assert!(matches!(s.coordinator.observe(), Identity::Closed)); // publication before closure is cleared
}

#[test]
fn submitted_but_not_running_power_tasks_already_consume_both_slots() {
    let gate = Arc::new(Gate::default());
    let queue = gate.clone();
    let calls = Arc::new(AtomicUsize::new(0));
    let power_calls = calls.clone();
    let (done, drained) = mpsc::channel();
    let mut a = adapters();
    a.power = Arc::new(move || {
        power_calls.fetch_add(1, Ordering::SeqCst);
        power()
    });
    a.submit = Arc::new(move |job| {
        let queue = queue.clone();
        let done = done.clone();
        Ok(tauri::async_runtime::spawn_blocking(move || {
            queue.wait();
            let value = job();
            done.send(()).unwrap();
            value
        }))
    });
    let activity = track_work(&mut a);
    let s = session(a);
    let _drain = Drain {
        activity,
        gates: vec![gate.clone()],
        session: s.clone(),
    };
    let (selected, _) = s.select(None).unwrap();
    let a = s.read(selected);
    let b = s.read(selected);
    assert_eq!(count(&s.coordinator), 2);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(read(&s).unwrap_err(), BUSY);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    drop(a);
    drop(b);
    assert_eq!(count(&s.coordinator), 2);
    gate.release();
    drained.recv().unwrap();
    drained.recv().unwrap();
    assert_eq!(count(&s.coordinator), 0);
}

#[test]
fn stale_power_failure_is_fenced_as_well_as_success() {
    let gate = Arc::new(Gate::default());
    let worker_gate = gate.clone();
    let mut a = adapters();
    a.power = Arc::new(move || {
        worker_gate.wait();
        Err(5)
    });
    let activity = track_work(&mut a);
    let s = session(a);
    let _drain = Drain {
        activity,
        gates: vec![gate.clone()],
        session: s.clone(),
    };
    let (old, _) = s.select(None).unwrap();
    let work = s.read(old);
    s.select(Some(ProviderMode::Mock)).unwrap();
    gate.release();
    assert_eq!(
        tauri::async_runtime::block_on(work).unwrap_err(),
        SUPERSEDED
    );
    assert_eq!(count(&s.coordinator), 0);
}

#[test]
fn c01_c06_c08_c11_c20_c27_mock_runtime_ipc_uses_real_dispatch_and_admission() {
    let gate = Arc::new(Gate::default());
    let worker_gate = gate.clone();
    let (entered, ready) = mpsc::channel();
    let mut a = adapters();
    a.power = Arc::new(move || {
        entered.send(()).unwrap();
        worker_gate.wait();
        power()
    });
    let activity = track_work(&mut a);
    let s = session(a);
    let _drain = Drain {
        activity,
        gates: vec![gate.clone()],
        session: s.clone(),
    };
    start_and_finish(&s);
    let app = crate::configure_with_session(tauri::test::mock_builder(), s.clone())
        .build(crate::context())
        .unwrap();
    let main = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let qam = tauri::WebviewWindowBuilder::new(&app, "quick-access", Default::default())
        .build()
        .unwrap();
    let request = move |mode: Option<ProviderMode>| tauri::webview::InvokeRequest {
        cmd: "get_telemetry".into(),
        callback: tauri::ipc::CallbackFn(0),
        error: tauri::ipc::CallbackFn(1),
        url: app.config().build.dev_url.clone().unwrap(),
        body: tauri::ipc::InvokeBody::Json(serde_json::json!({ "mode": mode })),
        headers: Default::default(),
        invoke_key: tauri::test::INVOKE_KEY.into(),
    };
    let req = request(None);
    let first_window = main.clone();
    let first = std::thread::spawn(move || tauri::test::get_ipc_response(&first_window, req));
    ready.recv().unwrap();
    let req = request(None);
    let second_window = qam.clone();
    let second = std::thread::spawn(move || tauri::test::get_ipc_response(&second_window, req));
    ready.recv().unwrap();
    assert_eq!(count(&s.coordinator), 2);
    assert_eq!(
        tauri::test::get_ipc_response(&qam, request(None)).unwrap_err(),
        serde_json::json!(BUSY)
    );
    assert!(tauri::test::get_ipc_response(&qam, request(Some(ProviderMode::Mock))).is_err());
    let value = tauri::test::get_ipc_response(&main, request(Some(ProviderMode::Mock)))
        .unwrap()
        .deserialize::<serde_json::Value>()
        .unwrap();
    assert_eq!(value["source"], "mock");
    assert_eq!(value["powerSource"], "offline");
    assert_eq!(count(&s.coordinator), 2);
    assert_eq!(
        tauri::test::get_ipc_response(&main, request(Some(ProviderMode::Auto))).unwrap_err(),
        serde_json::json!(BUSY)
    );
    assert_eq!(count(&s.coordinator), 2);
    assert_eq!(
        tauri::test::get_ipc_response(&main, request(Some(ProviderMode::Mock)))
            .unwrap()
            .deserialize::<serde_json::Value>()
            .unwrap()["source"],
        "mock"
    );
    // No frontend provider listener is invoked in this harness.
    gate.release();
    assert_eq!(
        first.join().unwrap().unwrap_err(),
        serde_json::json!(SUPERSEDED)
    );
    assert_eq!(
        second.join().unwrap().unwrap_err(),
        serde_json::json!(SUPERSEDED)
    );
    assert_eq!(count(&s.coordinator), 0);
    let value = tauri::test::get_ipc_response(&main, request(Some(ProviderMode::Auto)))
        .unwrap()
        .deserialize::<serde_json::Value>()
        .unwrap();
    assert_eq!(value["source"], "windows");
    assert_eq!(value["powerSource"], "offline");
    assert_eq!(value["device"]["model"], "Jupiter");
    assert_eq!(value["batteryPercent"], 50);
    s.coordinator.close();
    assert_eq!(
        tauri::test::get_ipc_response(&qam, request(None)).unwrap_err(),
        serde_json::json!(CLOSED)
    );
}

#[test]
fn c18_terminal_query_failure_never_retries_across_provider_changes_or_refreshes() {
    let calls = Arc::new(AtomicUsize::new(0));
    let attempts = calls.clone();
    let mut a = adapters();
    a.identity = Arc::new(move || {
        attempts.fetch_add(1, Ordering::SeqCst);
        Err(())
    });
    let s = session(a);
    start_and_finish(&s);
    for _ in 0..8 {
        assert!(read(&s).unwrap().battery_percent.is_some());
        let (mock, _) = s.select(Some(ProviderMode::Mock)).unwrap();
        assert_eq!(
            tauri::async_runtime::block_on(s.read(mock)).unwrap().source,
            DataSource::Mock
        );
        s.select(Some(ProviderMode::Auto)).unwrap();
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(matches!(s.coordinator.observe(), Identity::Failed));
    let new_session = session(adapters());
    assert!(matches!(
        new_session.coordinator.observe(),
        Identity::NotStarted
    ));
    let (mock, _) = new_session.select(Some(ProviderMode::Mock)).unwrap();
    assert_eq!(
        tauri::async_runtime::block_on(new_session.read(mock))
            .unwrap()
            .source,
        DataSource::Mock
    );
    assert_eq!(count(&new_session.coordinator), 0);
    assert!(matches!(
        new_session.coordinator.observe(),
        Identity::NotStarted
    ));
    new_session.select(Some(ProviderMode::Auto)).unwrap();
    start_and_finish(&new_session);
    assert!(matches!(
        new_session.coordinator.observe(),
        Identity::Ready(_)
    ));
}

#[test]
fn actual_request_exit_closes_telemetry_before_existing_controller_barrier() {
    use tauri::Manager;
    let gate = Arc::new(Gate::default());
    let native = gate.clone();
    let (entered, ready) = mpsc::channel();
    let (done, drained) = mpsc::channel();
    let mut a = adapters();
    a.identity = Arc::new(move || {
        entered.send(()).unwrap();
        native.wait();
        identity()
    });
    a.spawn = Arc::new(move |job| {
        let done = done.clone();
        std::thread::Builder::new().spawn(move || {
            job();
            done.send(()).unwrap();
        })
    });
    let activity = track_work(&mut a);
    let s = session(a);
    let _drain = Drain {
        activity,
        gates: vec![gate.clone()],
        session: s.clone(),
    };
    let app = crate::configure_with_session(tauri::test::mock_builder(), s.clone())
        .build(crate::context())
        .unwrap();
    read(&s).unwrap();
    ready.recv().unwrap();
    crate::request_exit(app.handle());
    assert!(s.coordinator.is_closed());
    assert_eq!(read(&s).unwrap_err(), CLOSED);
    assert!(!app.state::<crate::neptune::Diagnostics>().claim_shutdown());
    gate.release();
    drained.recv().unwrap();
    assert!(matches!(s.coordinator.observe(), Identity::Closed));
}
