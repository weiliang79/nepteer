use super::*;
#[test]
fn transport_bindings_are_current() {
    assert_eq!(
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../src/lib/automatic-bindings.ts")
        )
        .unwrap(),
        bindings_text()
    );
}
#[test]
#[ignore = "explicit separate transport generator"]
fn export_transport_bindings() {
    std::fs::write(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/lib/automatic-bindings.ts"),
        bindings_text(),
    )
    .unwrap();
}

use super::super::{
    coordinator::{Adapters, Coordinator},
    windows::{DeviceReading, PowerReading},
    ProviderMode,
};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    mpsc,
};

fn visible(main: bool, qam: bool, epoch: u32) -> [Visibility; 2] {
    [
        Visibility {
            visible: main,
            epoch: None,
        },
        Visibility {
            visible: qam,
            epoch: Some(epoch),
        },
    ]
}
fn setup(
    windows: bool,
) -> (
    Arc<Automatic>,
    Arc<Session>,
    Arc<AtomicUsize>,
    Arc<AtomicUsize>,
) {
    let power = Arc::new(AtomicUsize::new(0));
    let identity = Arc::new(AtomicUsize::new(0));
    let p = power.clone();
    let i = identity.clone();
    let coordinator = Arc::new(Coordinator::new(Adapters {
        power: Arc::new(move || {
            let n = p.fetch_add(1, Ordering::SeqCst);
            Ok(PowerReading {
                ac: 1,
                flags: if n == 0 { 0 } else { 8 },
                percent: 50 + n as u8,
            })
        }),
        identity: Arc::new(move || {
            i.fetch_add(1, Ordering::SeqCst);
            Ok(DeviceReading::default())
        }),
        timestamp: Arc::new(|| Ok(1234)),
        spawn: Arc::new(|job| std::thread::Builder::new().spawn(job)),
        submit: Arc::new(|job| Ok(tauri::async_runtime::spawn_blocking(job))),
    }));
    (
        Arc::new(Automatic::default()),
        Arc::new(Session::new(coordinator, windows)),
        power,
        identity,
    )
}
fn register(s: &Automatic, c: Consumer, now: Instant, epoch: Option<u32>) -> String {
    let lease = s.interest(c, Interest::Open {}, now).unwrap().lease;
    s.interest(c, update(&lease, 1, true, false, epoch, None), now)
        .unwrap();
    lease
}
fn update(
    lease: &str,
    revision: u32,
    presented: bool,
    pending: bool,
    epoch: Option<u32>,
    ack: Option<u64>,
) -> Interest {
    Interest::Update {
        lease: lease.into(),
        revision,
        presented,
        pending,
        epoch,
        acknowledged_cycle: ack.map(|n| n.to_string()),
    }
}
fn run(
    s: &Automatic,
    session: &Arc<Session>,
    now: Instant,
    v: [Visibility; 2],
) -> Vec<(Consumer, AutomaticResult)> {
    let selection = session.select(None).unwrap().0;
    let live = (session.source(selection) == DataSource::Windows).then_some(selection);
    let mut events = Vec::new();
    if let Some(mut cycle) = s.begin(now, v, live) {
        let result = tauri::async_runtime::block_on(s.acquire(&mut cycle, session, || v));
        s.finish(cycle, result, now, v, session, |c, e| events.push((c, e)));
    }
    events
}
fn ack(s: &Automatic, c: Consumer, event: &AutomaticResult, now: Instant) {
    s.interest(
        c,
        update(
            &event.lease,
            event.revision,
            true,
            false,
            event.epoch,
            Some(event.cycle.parse().unwrap()),
        ),
        now,
    )
    .unwrap();
}
#[test]
fn r01_r07_shared_real_acquisition_cadence_percentage_charge_and_timestamp() {
    let (s, session, power, identity) = setup(true);
    let now = Instant::now();
    register(&s, Consumer::Main, now, None);
    register(&s, Consumer::Qam, now, Some(1));
    // Initial foreground acquisition uses the same actual session/provider boundary.
    let initial =
        tauri::async_runtime::block_on(session.read(session.select(None).unwrap().0)).unwrap();
    assert_eq!(initial.battery_percent, Some(super::super::Percent(50)));
    assert!(run(
        &s,
        &session,
        now + Duration::from_secs(4),
        visible(true, true, 1)
    )
    .is_empty());
    let events = run(
        &s,
        &session,
        now + AUTOMATIC_REFRESH_INTERVAL,
        visible(true, true, 1),
    );
    assert_eq!(events.len(), 2);
    assert_eq!(power.load(Ordering::SeqCst), 2);
    let value = events[0].1.snapshot.as_ref().unwrap();
    assert_eq!(value.battery_percent, Some(super::super::Percent(51)));
    assert_eq!(value.charge_state, super::super::ChargeState::Charging);
    assert_eq!(events[0].1.snapshot, events[1].1.snapshot);
    assert_eq!(value.captured_at_unix_ms, 1234);
    assert!(
        value.cpu_temperature_celsius.is_none()
            && value.gpu_temperature_celsius.is_none()
            && value.fan_rpm.is_none()
    );
    assert!(!value.capabilities.hardware_controls);
    for (c, e) in &events {
        ack(&s, *c, e, now + AUTOMATIC_REFRESH_INTERVAL);
    }
    assert!(run(
        &s,
        &session,
        now + Duration::from_secs(9),
        visible(true, true, 1)
    )
    .is_empty());
    assert_eq!(
        run(
            &s,
            &session,
            now + Duration::from_secs(10),
            visible(true, true, 1)
        )
        .len(),
        2
    );
    // Identity attempts remain at most one regardless of scheduling cycles.
    assert!(identity.load(Ordering::SeqCst) <= 1);
    session.coordinator.close();
}
#[test]
fn r06_r10_native_visibility_epochs_and_inactive_consumers_override_interest() {
    let (s, session, power, _) = setup(true);
    let now = Instant::now();
    let main = register(&s, Consumer::Main, now, None);
    let qam = register(&s, Consumer::Qam, now, Some(1));
    assert!(run(
        &s,
        &session,
        now + Duration::from_secs(50),
        visible(false, false, 1)
    )
    .is_empty());
    assert_eq!(power.load(Ordering::SeqCst), 0);
    assert!(s.state.lock().unwrap().deadline.is_none());
    assert!(run(
        &s,
        &session,
        now + Duration::from_secs(50),
        visible(true, false, 1)
    )
    .is_empty());
    let events = run(
        &s,
        &session,
        now + Duration::from_secs(55),
        visible(true, false, 1),
    );
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, Consumer::Main);
    s.interest(
        Consumer::Main,
        update(&main, 2, false, false, None, None),
        now,
    )
    .unwrap();
    // A stale QAM interest cannot become eligible in a new native epoch.
    assert!(run(
        &s,
        &session,
        now + Duration::from_secs(60),
        visible(false, true, 3)
    )
    .is_empty());
    s.interest(
        Consumer::Qam,
        update(&qam, 2, true, false, Some(3), None),
        now + Duration::from_secs(60),
    )
    .unwrap();
    assert!(run(
        &s,
        &session,
        now + Duration::from_secs(60),
        visible(false, true, 3)
    )
    .is_empty());
    let events = run(
        &s,
        &session,
        now + Duration::from_secs(65),
        visible(false, true, 3),
    );
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, Consumer::Qam);
}
#[test]
fn r11_r12_r15_r17_r31_r35_actual_pending_task_retains_ownership_and_no_replacement() {
    let (s, _, _, _) = setup(true);
    let now = Instant::now();
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    struct Done(mpsc::Sender<()>);
    impl Drop for Done {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }
    struct Release {
        gate: Arc<(Mutex<bool>, Condvar)>,
        submitted: Arc<AtomicUsize>,
        drained: mpsc::Receiver<()>,
    }
    impl Drop for Release {
        fn drop(&mut self) {
            *self.gate.0.lock().unwrap() = true;
            self.gate.1.notify_all();
            for _ in 0..self.submitted.load(Ordering::SeqCst) {
                self.drained.recv().unwrap();
            }
        }
    }
    let (done, drained) = mpsc::channel();
    let submitted = Arc::new(AtomicUsize::new(0));
    let release = Release {
        gate: gate.clone(),
        submitted: submitted.clone(),
        drained,
    };
    let power_done = done.clone();
    let power_count = submitted.clone();
    let (entered_tx, entered_rx) = mpsc::channel();
    let g = gate.clone();
    let coordinator = Arc::new(Coordinator::new(Adapters {
        power: Arc::new(move || {
            entered_tx.send(()).unwrap();
            let mut open = g.0.lock().unwrap();
            while !*open {
                open = g.1.wait(open).unwrap();
            }
            Ok(PowerReading {
                ac: 1,
                flags: 8,
                percent: 75,
            })
        }),
        identity: Arc::new(|| Ok(DeviceReading::default())),
        timestamp: Arc::new(|| Ok(100)),
        spawn: Arc::new(move |job| {
            submitted.fetch_add(1, Ordering::SeqCst);
            let done = Done(done.clone());
            std::thread::Builder::new().spawn(move || {
                let _done = done;
                job();
            })
        }),
        submit: Arc::new(move |job| {
            power_count.fetch_add(1, Ordering::SeqCst);
            let done = Done(power_done.clone());
            Ok(tauri::async_runtime::spawn_blocking(move || {
                let _done = done;
                job()
            }))
        }),
    }));
    let session = Arc::new(Session::new(coordinator, true));
    let lease = register(&s, Consumer::Main, now, None);
    let selection = session.select(None).unwrap().0;
    let mut cycle = s
        .begin(
            now + AUTOMATIC_REFRESH_INTERVAL,
            visible(true, false, 1),
            Some(selection),
        )
        .unwrap();
    let automatic = s.acquire(&mut cycle, &session, || visible(true, true, 1));
    entered_rx.recv().unwrap();
    s.interest(
        Consumer::Main,
        Interest::Withdraw { lease, revision: 2 },
        now,
    )
    .unwrap();
    assert!(s
        .begin(
            now + Duration::from_secs(100),
            visible(true, true, 1),
            Some(selection)
        )
        .is_none());
    assert!(s.state.lock().unwrap().outstanding);
    assert!(s.state.lock().unwrap().deadline.is_none());
    let manual = session.read(selection);
    entered_rx.recv().unwrap();
    assert_eq!(
        tauri::async_runtime::block_on(session.read(selection)).unwrap_err(),
        super::super::coordinator::BUSY
    );
    let mock = session.select(Some(ProviderMode::Mock)).unwrap().0;
    assert_eq!(
        tauri::async_runtime::block_on(session.read(mock))
            .unwrap()
            .source,
        DataSource::Mock
    );
    let auto = session.select(Some(ProviderMode::Auto)).unwrap().0;
    register(&s, Consumer::Main, now, None);
    assert!(s
        .begin(
            now + Duration::from_secs(200),
            visible(true, false, 1),
            Some(auto)
        )
        .is_none());
    s.close();
    session.coordinator.close();
    assert!(tauri::async_runtime::block_on(session.read(auto)).is_err());
    // Release and drain both actual native tasks; closure fences their responses.
    drop(release);
    let result = tauri::async_runtime::block_on(automatic);
    assert!(result.is_err());
    assert!(tauri::async_runtime::block_on(manual).is_err());
    s.finish(
        cycle,
        result,
        now + Duration::from_secs(200),
        visible(true, false, 1),
        &session,
        |_, _| panic!("closed publication"),
    );
    assert!(!s.state.lock().unwrap().outstanding);
    assert!(s.state.lock().unwrap().deadline.is_none());
}
#[test]
fn r13_r14_r18_manual_priority_fences_automatic_without_unlocking_manual() {
    let (s, session, _, _) = setup(true);
    let now = Instant::now();
    register(&s, Consumer::Main, now, None);
    register(&s, Consumer::Qam, now, Some(1));
    let selection = session.select(None).unwrap().0;
    let before_deadline = s.foreground(Consumer::Main).unwrap();
    assert!(s
        .begin(
            now + AUTOMATIC_REFRESH_INTERVAL,
            visible(true, true, 1),
            Some(selection)
        )
        .is_none());
    drop(before_deadline);
    let due = s.state.lock().unwrap().deadline.unwrap();
    let mut cycle = s
        .begin(due, visible(true, true, 1), Some(selection))
        .unwrap();
    let automatic = s.acquire(&mut cycle, &session, || visible(true, true, 1));
    let foreground = s.foreground(Consumer::Main).unwrap();
    let newer = tauri::async_runtime::block_on(session.read(selection)).unwrap();
    let old = tauri::async_runtime::block_on(automatic);
    let mut targets = Vec::new();
    s.finish(
        cycle,
        old,
        now + Duration::from_secs(10),
        visible(true, true, 1),
        &session,
        |c, _| targets.push(c),
    );
    assert_eq!(targets, vec![Consumer::Qam]);
    assert_eq!(s.state.lock().unwrap().slots[0].foreground, 1);
    assert!(s
        .begin(
            now + Duration::from_secs(200),
            visible(true, true, 1),
            Some(selection)
        )
        .is_none());
    assert_eq!(newer.source, DataSource::Windows);
    drop(foreground);
    assert!(s.state.lock().unwrap().deadline.is_some());
}
#[test]
fn r16_r19_r29_r31_provider_epoch_destruction_and_close_fence_delivery() {
    for action in ["provider", "epoch", "destroy", "close"] {
        let (s, session, _, _) = setup(true);
        let now = Instant::now();
        register(&s, Consumer::Qam, now, Some(1));
        let selection = session.select(None).unwrap().0;
        let cycle = s
            .begin(
                now + AUTOMATIC_REFRESH_INTERVAL,
                visible(false, true, 1),
                Some(selection),
            )
            .unwrap();
        let result = tauri::async_runtime::block_on(session.read(selection));
        match action {
            "provider" => {
                session.select(Some(ProviderMode::Mock)).unwrap();
            }
            "destroy" => s.invalidate(Consumer::Qam),
            "close" => s.close(),
            _ => {}
        }
        let v = visible(false, true, if action == "epoch" { 3 } else { 1 });
        s.finish(cycle, result, now, v, &session, |_, _| {
            panic!("obsolete result delivered: {action}")
        });
    }
}
#[test]
fn r20_r22_r30_r33_failure_recovery_large_gap_and_bounded_delivery() {
    let (s, session, power, _) = setup(true);
    let now = Instant::now();
    register(&s, Consumer::Main, now, None);
    let selection = session.select(None).unwrap().0;
    let cycle = s
        .begin(
            now + AUTOMATIC_REFRESH_INTERVAL,
            visible(true, false, 1),
            Some(selection),
        )
        .unwrap();
    let mut events = Vec::new();
    s.finish(
        cycle,
        Err("PRIVATE ERROR".into()),
        now + Duration::from_secs(100),
        visible(true, false, 1),
        &session,
        |_, e| events.push(e),
    );
    assert!(events[0].snapshot.is_none());
    assert_eq!(
        events[0].error.as_deref(),
        Some("Automatic battery refresh failed.")
    );
    // One unacknowledged result per recipient: never accumulate an event backlog.
    assert!(run(
        &s,
        &session,
        now + Duration::from_secs(1000),
        visible(true, false, 1)
    )
    .is_empty());
    assert_eq!(power.load(Ordering::SeqCst), 0);
    ack(
        &s,
        Consumer::Main,
        &events[0],
        now + Duration::from_secs(1000),
    );
    assert!(run(
        &s,
        &session,
        now + Duration::from_secs(1000),
        visible(true, false, 1)
    )
    .is_empty());
    assert_eq!(
        run(
            &s,
            &session,
            now + Duration::from_secs(1005),
            visible(true, false, 1)
        )
        .len(),
        1
    );
    assert_eq!(power.load(Ordering::SeqCst), 1);
    assert!(run(
        &s,
        &session,
        now + Duration::from_secs(5000),
        visible(true, false, 1)
    )
    .is_empty());
}
#[test]
fn r32_mock_and_non_windows_auto_never_schedule_power() {
    for windows in [false, true] {
        let (s, session, power, _) = setup(windows);
        let now = Instant::now();
        register(&s, Consumer::Main, now, None);
        if windows {
            session.select(Some(ProviderMode::Mock)).unwrap();
        }
        assert!(run(
            &s,
            &session,
            now + Duration::from_secs(1000),
            visible(true, true, 1)
        )
        .is_empty());
        assert_eq!(power.load(Ordering::SeqCst), 0);
        let mock =
            tauri::async_runtime::block_on(session.read(session.select(None).unwrap().0)).unwrap();
        assert_eq!(mock.source, DataSource::Mock);
        assert_eq!(mock.power_source, super::super::PowerSource::Offline);
        assert_eq!(power.load(Ordering::SeqCst), 0);
        session.coordinator.close();
    }
}
#[test]
fn r36_r37_interest_authority_idempotence_remount_and_delayed_messages() {
    let (s, _, _, _) = setup(true);
    let now = Instant::now();
    let lease = register(&s, Consumer::Main, now, None);
    let deadline = s.state.lock().unwrap().deadline;
    s.interest(
        Consumer::Main,
        update(&lease, 1, true, false, None, None),
        now + Duration::from_secs(2),
    )
    .unwrap();
    assert_eq!(s.state.lock().unwrap().deadline, deadline);
    assert!(Consumer::from_label("other").is_err());
    assert!(s
        .interest(
            Consumer::Qam,
            update(&lease, 2, true, false, Some(1), None),
            now
        )
        .is_err());
    assert!(serde_json::from_str::<Interest>(r#"{"operation":"open","window":"main"}"#).is_err());
    let newer = register(&s, Consumer::Main, now, None);
    assert!(s
        .interest(
            Consumer::Main,
            update(&lease, 100, true, false, None, None),
            now
        )
        .is_err());
    assert!(s
        .interest(
            Consumer::Main,
            Interest::Withdraw {
                lease: lease.clone(),
                revision: 101
            },
            now
        )
        .is_err());
    s.interest(
        Consumer::Main,
        Interest::Withdraw {
            lease: newer.clone(),
            revision: 2,
        },
        now,
    )
    .unwrap();
    assert!(s
        .interest(
            Consumer::Main,
            update(&newer, 3, true, false, None, None),
            now
        )
        .is_err());
    let newest = register(&s, Consumer::Main, now, None);
    let _abandoned = s.interest(Consumer::Main, Interest::Open {}, now).unwrap();
    // Allocation is not activation; a late abandoned open cannot invalidate live interest.
    s.interest(
        Consumer::Main,
        update(&newest, 2, true, false, None, None),
        now,
    )
    .unwrap();
    s.invalidate(Consumer::Main);
    assert!(s
        .interest(
            Consumer::Main,
            update(&newest, 3, true, false, None, None),
            now
        )
        .is_err());
}

#[test]
fn r36_actual_ipc_rejects_other_remote_cross_window_and_qam_provider_selection() {
    let app = crate::configure(tauri::test::mock_builder())
        .build(crate::context())
        .unwrap();
    let main = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let qam = tauri::WebviewWindowBuilder::new(&app, "quick-access", Default::default())
        .visible(false)
        .build()
        .unwrap();
    let other = tauri::WebviewWindowBuilder::new(&app, "other", Default::default())
        .build()
        .unwrap();
    let request = |body: serde_json::Value| tauri::webview::InvokeRequest {
        cmd: "telemetry_refresh_interest".into(),
        callback: tauri::ipc::CallbackFn(0),
        error: tauri::ipc::CallbackFn(1),
        url: app.config().build.dev_url.clone().unwrap(),
        body: tauri::ipc::InvokeBody::Json(body),
        headers: Default::default(),
        invoke_key: tauri::test::INVOKE_KEY.to_string(),
    };
    let open = || request(serde_json::json!({"request":{"operation":"open"}}));
    let main_lease = tauri::test::get_ipc_response(&main, open())
        .unwrap()
        .deserialize::<serde_json::Value>()
        .unwrap()["lease"]
        .as_str()
        .unwrap()
        .to_owned();
    let qam_lease = tauri::test::get_ipc_response(&qam, open())
        .unwrap()
        .deserialize::<serde_json::Value>()
        .unwrap()["lease"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_ne!(main_lease, qam_lease);
    assert!(tauri::test::get_ipc_response(&other, open()).is_err());
    let mut remote = open();
    remote.url = "https://example.com/".parse().unwrap();
    assert!(tauri::test::get_ipc_response(&main, remote).is_err());
    for (window, lease) in [(&main, &qam_lease), (&qam, &main_lease)] {
        assert!(tauri::test::get_ipc_response(
            window,
            request(
                serde_json::json!({"request":{"operation":"withdraw","lease":lease,"revision":1}})
            )
        )
        .is_err());
    }
    let mut selection = open();
    selection.cmd = "get_telemetry".into();
    selection.body = tauri::ipc::InvokeBody::Json(serde_json::json!({"mode":"mock"}));
    assert!(tauri::test::get_ipc_response(&qam, selection).is_err());
    // There is no interval/provider/target argument in the strict command payload.
    for extra in ["provider", "interval", "window"] {
        let mut body = serde_json::json!({"request":{"operation":"open"}});
        body["request"][extra] = "main".into();
        assert!(tauri::test::get_ipc_response(&main, request(body)).is_err());
    }
}

#[test]
fn r05_r36_actual_targeted_event_transport_reaches_only_the_named_webview() {
    use tauri::Listener;
    let app = crate::configure(tauri::test::mock_builder())
        .build(crate::context())
        .unwrap();
    let main = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let qam = tauri::WebviewWindowBuilder::new(&app, "quick-access", Default::default())
        .build()
        .unwrap();
    let main_count = Arc::new(AtomicUsize::new(0));
    let qam_count = Arc::new(AtomicUsize::new(0));
    let m = main_count.clone();
    main.listen(EVENT, move |event| {
        let json: serde_json::Value = serde_json::from_str(event.payload()).unwrap();
        assert_eq!(json["snapshot"]["powerSource"], "online");
        assert_eq!(json["snapshot"]["capturedAtUnixMs"], 1234);
        m.fetch_add(1, Ordering::SeqCst);
    });
    let q = qam_count.clone();
    qam.listen(EVENT, move |_| {
        q.fetch_add(1, Ordering::SeqCst);
    });
    let (s, session, _, _) = setup(true);
    let now = Instant::now();
    register(&s, Consumer::Main, now, None);
    let mut cycle = s
        .begin(
            now + AUTOMATIC_REFRESH_INTERVAL,
            visible(true, true, 1),
            Some(session.select(None).unwrap().0),
        )
        .unwrap();
    let result =
        tauri::async_runtime::block_on(s.acquire(&mut cycle, &session, || visible(true, true, 1)));
    s.finish(
        cycle,
        result,
        now,
        visible(true, true, 1),
        &session,
        |c, e| app.emit_to(c.label(), EVENT, e).unwrap(),
    );
    assert_eq!(main_count.load(Ordering::SeqCst), 1);
    assert_eq!(qam_count.load(Ordering::SeqCst), 0);
}

#[test]
fn r23_r24_one_identity_attempt_late_completion_only_enriches_later_actual_acquisition() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let rx = Mutex::new(release_rx);
    let attempts = Arc::new(AtomicUsize::new(0));
    let i = attempts.clone();
    let coordinator = Arc::new(Coordinator::new(Adapters {
        power: Arc::new(|| {
            Ok(PowerReading {
                ac: 1,
                flags: 8,
                percent: 70,
            })
        }),
        timestamp: Arc::new(|| Ok(1234)),
        identity: Arc::new(move || {
            i.fetch_add(1, Ordering::SeqCst);
            entered_tx.send(()).unwrap();
            rx.lock().unwrap().recv().unwrap();
            Ok(DeviceReading {
                manufacturer: Some("Valve".into()),
                model: None,
                oversized: false,
            })
        }),
        spawn: Arc::new(move |job| {
            let done = done_tx.clone();
            std::thread::Builder::new().spawn(move || {
                job();
                done.send(()).unwrap();
            })
        }),
        submit: Arc::new(|job| Ok(tauri::async_runtime::spawn_blocking(job))),
    }));
    struct Release(Option<mpsc::Sender<()>>, mpsc::Receiver<()>);
    impl Drop for Release {
        fn drop(&mut self) {
            if let Some(tx) = self.0.take() {
                let _ = tx.send(());
                let _ = self.1.recv();
            }
        }
    }
    let mut release = Release(Some(release_tx), done_rx);
    let session = Arc::new(Session::new(coordinator, true));
    let s = Automatic::default();
    let now = Instant::now();
    register(&s, Consumer::Main, now, None);
    let events = run(
        &s,
        &session,
        now + AUTOMATIC_REFRESH_INTERVAL,
        visible(true, false, 1),
    );
    entered_rx.recv().unwrap();
    assert_eq!(
        events[0].1.snapshot.as_ref().unwrap().battery_percent,
        Some(super::super::Percent(70))
    );
    assert!(events[0]
        .1
        .snapshot
        .as_ref()
        .unwrap()
        .device
        .manufacturer
        .is_none());
    ack(
        &s,
        Consumer::Main,
        &events[0].1,
        now + AUTOMATIC_REFRESH_INTERVAL,
    );
    let second = run(
        &s,
        &session,
        now + Duration::from_secs(10),
        visible(true, false, 1),
    );
    assert_eq!(attempts.load(Ordering::SeqCst), 1);
    assert!(second[0]
        .1
        .snapshot
        .as_ref()
        .unwrap()
        .device
        .manufacturer
        .is_none());
    release.0.take().unwrap().send(()).unwrap();
    release.1.recv().unwrap();
    // Identity completion does not change scheduling state or emit an unsolicited snapshot.
    let deadline = s.state.lock().unwrap().deadline;
    assert_eq!(deadline, Some(now + Duration::from_secs(15)));
    ack(
        &s,
        Consumer::Main,
        &second[0].1,
        now + Duration::from_secs(10),
    );
    let third = run(
        &s,
        &session,
        now + Duration::from_secs(15),
        visible(true, false, 1),
    );
    assert_eq!(
        third[0]
            .1
            .snapshot
            .as_ref()
            .unwrap()
            .device
            .manufacturer
            .as_deref(),
        Some("Valve")
    );
    assert_eq!(attempts.load(Ordering::SeqCst), 1);
}

#[test]
fn r15_skipped_admission_is_not_a_failure_result_or_immediate_retry() {
    let (s, session, _, _) = setup(true);
    let now = Instant::now();
    register(&s, Consumer::Main, now, None);
    let selection = session.select(None).unwrap().0;
    let cycle = s
        .begin(
            now + AUTOMATIC_REFRESH_INTERVAL,
            visible(true, false, 1),
            Some(selection),
        )
        .unwrap();
    s.finish(
        cycle,
        Err(super::super::coordinator::BUSY.into()),
        now + AUTOMATIC_REFRESH_INTERVAL,
        visible(true, false, 1),
        &session,
        |_, _| panic!("skipped opportunity emitted failure"),
    );
    assert!(!s.state.lock().unwrap().outstanding);
    assert_eq!(
        s.state.lock().unwrap().deadline,
        Some(now + Duration::from_secs(10))
    );
    assert!(s
        .begin(
            now + Duration::from_secs(9),
            visible(true, false, 1),
            Some(selection)
        )
        .is_none());
}

#[test]
fn r29_r31_actual_destroy_and_exit_handlers_close_interest_and_scheduling() {
    let (_, session, _, _) = setup(true);
    let app = crate::configure_with_session(tauri::test::mock_builder(), session.clone())
        .build(crate::context())
        .unwrap();
    let main = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let s = app.state::<Arc<Automatic>>();
    let now = Instant::now();
    let lease = register(&s, Consumer::Main, now, None);
    crate::quick_access::events(&main.as_ref().window(), &tauri::WindowEvent::Destroyed);
    assert!(s
        .interest(
            Consumer::Main,
            update(&lease, 2, true, false, None, None),
            now
        )
        .is_err());
    register(&s, Consumer::Main, now, None);
    crate::request_exit(app.handle());
    assert!(s.interest(Consumer::Main, Interest::Open {}, now).is_err());
    assert!(s.state.lock().unwrap().deadline.is_none());
    assert!(session.select(None).is_err());
}

#[test]
fn r38_close_withdraw_or_manual_between_cycle_reservation_and_submission_skips_native_work() {
    for action in ["close", "withdraw", "manual"] {
        let (s, session, power, identity) = setup(true);
        let now = Instant::now();
        let lease = register(&s, Consumer::Main, now, None);
        let mut cycle = s
            .begin(
                now + AUTOMATIC_REFRESH_INTERVAL,
                visible(true, false, 1),
                Some(session.select(None).unwrap().0),
            )
            .unwrap();
        let manual = if action == "manual" {
            Some(s.foreground(Consumer::Main).unwrap())
        } else {
            None
        };
        if action == "close" {
            s.close();
        }
        if action == "withdraw" {
            s.interest(
                Consumer::Main,
                Interest::Withdraw { lease, revision: 2 },
                now,
            )
            .unwrap();
        }
        let result = tauri::async_runtime::block_on(
            s.acquire(&mut cycle, &session, || visible(true, true, 1)),
        );
        assert!(result.is_err());
        assert_eq!(power.load(Ordering::SeqCst), 0);
        assert_eq!(identity.load(Ordering::SeqCst), 0);
        s.finish(
            cycle,
            result,
            now,
            visible(true, false, 1),
            &session,
            |_, _| panic!("skipped work published"),
        );
        assert!(!s.state.lock().unwrap().outstanding);
        drop(manual);
        // Automatic closure alone never blocks the independent manual/Mock path.
        let mock = session.select(Some(ProviderMode::Mock)).unwrap().0;
        assert_eq!(
            tauri::async_runtime::block_on(session.read(mock))
                .unwrap()
                .source,
            DataSource::Mock
        );
    }
}

#[test]
fn r39_ineligible_dashboard_pending_after_native_foreground_completion_does_not_starve_qam() {
    let (s, session, power, _) = setup(true);
    let now = Instant::now();
    let main = register(&s, Consumer::Main, now, None);
    register(&s, Consumer::Qam, now, Some(1));
    let selection = session.select(None).unwrap().0;
    let foreground = s.foreground(Consumer::Main).unwrap();
    s.interest(
        Consumer::Main,
        update(&main, 2, true, true, None, None),
        now,
    )
    .unwrap();
    // Actual native work returns, but the minimized renderer cannot clear pending.
    tauri::async_runtime::block_on(session.read(selection)).unwrap();
    assert_eq!(power.load(Ordering::SeqCst), 1);
    let current = visible(false, true, 1);
    assert!(s.begin(now, current, Some(selection)).is_none());
    drop(foreground);
    let due = s.state.lock().unwrap().deadline.unwrap();
    let mut cycle = s
        .begin(due, current, Some(selection))
        .expect("stale hidden Dashboard pending must not suppress eligible QAM");
    let result = tauri::async_runtime::block_on(s.acquire(&mut cycle, &session, || current));
    let mut events = Vec::new();
    s.finish(cycle, result, due, current, &session, |c, e| {
        events.push((c, e))
    });
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, Consumer::Qam);
    assert_eq!(power.load(Ordering::SeqCst), 2);
    assert!(s.state.lock().unwrap().slots[0].pending);
    ack(&s, Consumer::Qam, &events[0].1, due);
    assert!(s
        .begin(due + Duration::from_secs(4), current, Some(selection))
        .is_none());
    assert_eq!(
        run(&s, &session, due + AUTOMATIC_REFRESH_INTERVAL, current).len(),
        1
    );
    assert_eq!(power.load(Ordering::SeqCst), 3);
}

#[test]
fn r42_native_ineligibility_between_reservation_and_handoff_skips_submission() {
    for (main, qam, current) in [
        (true, false, visible(false, false, 1)), // Dashboard hide/minimize
        (false, true, visible(false, false, 2)), // QAM hide
        (false, true, visible(false, true, 3)),  // QAM remains visible in a new epoch
        (true, true, visible(false, false, 2)),  // last eligible consumers disappear
    ] {
        let (s, session, power, identity) = setup(true);
        let now = Instant::now();
        if main {
            register(&s, Consumer::Main, now, None);
        }
        if qam {
            register(&s, Consumer::Qam, now, Some(1));
        }
        let mut cycle = s
            .begin(
                now + AUTOMATIC_REFRESH_INTERVAL,
                visible(main, qam, 1),
                Some(session.select(None).unwrap().0),
            )
            .unwrap();
        // Change only native state: no renderer withdrawal/update is delivered.
        let result = tauri::async_runtime::block_on(s.acquire(&mut cycle, &session, || current));
        assert!(cycle.recipients.is_empty());
        assert_eq!(
            result.as_ref().unwrap_err(),
            super::super::coordinator::BUSY
        );
        s.finish(
            cycle,
            result,
            now + AUTOMATIC_REFRESH_INTERVAL,
            current,
            &session,
            |_, _| panic!("ineligible result"),
        );
        assert!(!s.state.lock().unwrap().outstanding);
        assert!(s.state.lock().unwrap().deadline.is_none());
        assert_eq!(power.load(Ordering::SeqCst), 0);
        assert_eq!(identity.load(Ordering::SeqCst), 0);
    }
}

#[test]
fn r40_ineligible_pending_updates_keep_other_consumers_deadline_and_epoch_policy() {
    for (consumer, presented, current) in [
        (Consumer::Qam, true, visible(true, false, 2)),
        (Consumer::Qam, true, visible(true, true, 3)),
        (Consumer::Main, false, visible(true, true, 1)),
    ] {
        let (s, session, power, _) = setup(true);
        let now = Instant::now();
        let main = register(&s, Consumer::Main, now, None);
        let qam = register(&s, Consumer::Qam, now, Some(1));
        let selection = session.select(None).unwrap().0;
        let foreground = s.foreground(consumer).unwrap();
        tauri::async_runtime::block_on(session.read(selection)).unwrap();
        drop(foreground);
        let due = s.state.lock().unwrap().deadline.unwrap();
        let (lease, epoch, target) = match consumer {
            Consumer::Main => (&main, None, Consumer::Qam),
            Consumer::Qam => (&qam, Some(1), Consumer::Main),
        };
        // A delayed renderer update may arrive after actual native completion.
        s.interest(
            consumer,
            update(lease, 2, presented, true, epoch, None),
            due - Duration::from_secs(1),
        )
        .unwrap();
        assert_eq!(s.state.lock().unwrap().deadline, Some(due));
        let mut cycle = s
            .begin(due, current, Some(selection))
            .expect("ineligible pending must not postpone another consumer");
        let result = tauri::async_runtime::block_on(s.acquire(&mut cycle, &session, || current));
        let mut targets = Vec::new();
        s.finish(cycle, result, due, current, &session, |c, _| {
            targets.push(c)
        });
        assert_eq!(targets, vec![target]);
        assert_eq!(power.load(Ordering::SeqCst), 2);
        assert!(s.state.lock().unwrap().slots[consumer.index()].pending);
        assert!(s
            .begin(
                due + Duration::from_secs(100),
                visible(false, false, 3),
                Some(selection)
            )
            .is_none());
        assert!(s.state.lock().unwrap().deadline.is_none());
        assert_eq!(power.load(Ordering::SeqCst), 2);
    }
}

#[test]
fn r41_eligible_manual_diagnostic_pending_and_native_foreground_keep_priority_at_both_boundaries() {
    for consumer in [Consumer::Main, Consumer::Qam] {
        for native in [false, true] {
            let (s, session, power, _) = setup(true);
            let now = Instant::now();
            let main = register(&s, Consumer::Main, now, None);
            let qam = register(&s, Consumer::Qam, now, Some(1));
            let selection = session.select(None).unwrap().0;
            let due = now + AUTOMATIC_REFRESH_INTERVAL;
            let mut cycle = s
                .begin(due, visible(true, true, 1), Some(selection))
                .unwrap();
            let (lease, epoch) = match consumer {
                Consumer::Main => (&main, None),
                Consumer::Qam => (&qam, Some(1)),
            };
            let foreground = if native {
                Some(s.foreground(consumer).unwrap())
            } else {
                None
            };
            // Renderer pending is the same field for ordinary manual and Slow Refresh.
            // In the native case the owner becomes hidden/withdrawn but stays real.
            if native {
                s.interest(
                    consumer,
                    Interest::Withdraw {
                        lease: lease.clone(),
                        revision: 2,
                    },
                    due,
                )
                .unwrap();
            } else {
                s.interest(consumer, update(lease, 2, true, true, epoch, None), due)
                    .unwrap();
            }
            let current = if native {
                visible(consumer != Consumer::Main, consumer != Consumer::Qam, 1)
            } else {
                visible(true, true, 1)
            };
            let result =
                tauri::async_runtime::block_on(s.acquire(&mut cycle, &session, || current));
            assert_eq!(
                result.as_ref().unwrap_err(),
                super::super::coordinator::BUSY
            );
            assert_eq!(power.load(Ordering::SeqCst), 0);
            s.finish(cycle, result, due, current, &session, |_, _| {
                panic!("priority skip is not a result")
            });
            let probe = if native {
                due
            } else {
                due + Duration::from_secs(100)
            };
            assert!(s.begin(probe, current, Some(selection)).is_none());
            assert!(s.state.lock().unwrap().deadline.is_none());
            drop(foreground);
            let clear = due + Duration::from_secs(101);
            if !native {
                s.interest(consumer, update(lease, 3, true, false, epoch, None), clear)
                    .unwrap();
            }
            // Use the explicit currently armed deadline; no real elapsed-time assumption.
            let next = if native {
                s.state.lock().unwrap().deadline.unwrap()
            } else {
                clear + AUTOMATIC_REFRESH_INTERVAL
            };
            assert!(s
                .begin(next - Duration::from_nanos(1), current, Some(selection))
                .is_none());
            assert_eq!(
                run(&s, &session, next, current).len(),
                if native { 1 } else { 2 }
            );
            assert_eq!(power.load(Ordering::SeqCst), 1);
        }
    }
}

#[test]
fn r43_handoff_keeps_only_still_eligible_recipients_for_one_shared_acquisition() {
    for (current, target) in [
        (visible(false, true, 1), Consumer::Qam),
        (visible(true, false, 2), Consumer::Main),
        (visible(true, true, 3), Consumer::Main),
    ] {
        let (s, session, power, _) = setup(true);
        let now = Instant::now();
        let main = register(&s, Consumer::Main, now, None);
        let qam = register(&s, Consumer::Qam, now, Some(1));
        let selection = session.select(None).unwrap().0;
        let mut cycle = s
            .begin(
                now + AUTOMATIC_REFRESH_INTERVAL,
                visible(true, true, 1),
                Some(selection),
            )
            .unwrap();
        let (blocked, lease, epoch) = if target == Consumer::Main {
            (Consumer::Qam, &qam, Some(1))
        } else {
            (Consumer::Main, &main, None)
        };
        s.interest(
            blocked,
            update(lease, 2, true, true, epoch, None),
            now + AUTOMATIC_REFRESH_INTERVAL,
        )
        .unwrap();
        let result = tauri::async_runtime::block_on(s.acquire(&mut cycle, &session, || current));
        assert_eq!(cycle.recipients.len(), 1);
        assert_eq!(cycle.recipients[0].consumer, target);
        assert_eq!(power.load(Ordering::SeqCst), 1);
        let mut events = Vec::new();
        // A consumer that was excluded at admission cannot rejoin this old read.
        s.finish(
            cycle,
            result,
            now + AUTOMATIC_REFRESH_INTERVAL,
            visible(true, true, if target == Consumer::Main { 3 } else { 1 }),
            &session,
            |c, e| events.push((c, e)),
        );
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].0, target);
        assert_eq!(
            events[0].1.snapshot.as_ref().unwrap().captured_at_unix_ms,
            1234
        );
    }
}

#[test]
fn r44_fresh_visibility_queries_run_without_scheduler_or_selection_locks_and_handoff_rechecks_state(
) {
    for action in ["close", "withdraw", "pending", "provider"] {
        let (s, session, power, identity) = setup(true);
        let now = Instant::now();
        let lease = register(&s, Consumer::Main, now, None);
        let mut cycle = s
            .begin(
                now + AUTOMATIC_REFRESH_INTERVAL,
                visible(true, false, 1),
                Some(session.select(None).unwrap().0),
            )
            .unwrap();
        let queries = AtomicUsize::new(0);
        let work = s.acquire(&mut cycle, &session, || {
            queries.fetch_add(1, Ordering::SeqCst);
            assert!(
                s.state.try_lock().is_ok(),
                "window queries must not hold the scheduler lock"
            );
            // Exercise the actual provider-selection lock while inside the query adapter.
            session.select(None).unwrap();
            match action {
                "close" => s.close(),
                "withdraw" => {
                    s.interest(
                        Consumer::Main,
                        Interest::Withdraw {
                            lease: lease.clone(),
                            revision: 2,
                        },
                        now,
                    )
                    .unwrap();
                }
                "pending" => {
                    s.interest(
                        Consumer::Main,
                        update(&lease, 2, true, true, None, None),
                        now,
                    )
                    .unwrap();
                }
                "provider" => {
                    session.select(Some(ProviderMode::Mock)).unwrap();
                }
                _ => unreachable!(),
            }
            visible(true, false, 1)
        });
        let result = tauri::async_runtime::block_on(work);
        assert!(result.is_err());
        assert_eq!(queries.load(Ordering::SeqCst), 1);
        assert_eq!(power.load(Ordering::SeqCst), 0);
        assert_eq!(identity.load(Ordering::SeqCst), 0);
        s.finish(
            cycle,
            result,
            now,
            visible(true, false, 1),
            &session,
            |_, _| panic!("obsolete publication"),
        );
    }
}

#[test]
fn r45_visibility_after_admission_retains_real_permits_and_automatic_owner_until_work_drains() {
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let submitted = Arc::new(AtomicUsize::new(0));
    let power = Arc::new(AtomicUsize::new(0));
    let identity = Arc::new(AtomicUsize::new(0));
    let (done, drained) = mpsc::channel();
    struct Done(mpsc::Sender<()>);
    impl Drop for Done {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }
    struct Drain {
        gate: Arc<(Mutex<bool>, Condvar)>,
        submitted: Arc<AtomicUsize>,
        done: mpsc::Receiver<()>,
    }
    impl Drop for Drain {
        fn drop(&mut self) {
            *self.gate.0.lock().unwrap() = true;
            self.gate.1.notify_all();
            for _ in 0..self.submitted.load(Ordering::SeqCst) {
                self.done.recv().unwrap();
            }
        }
    }
    let drain = Drain {
        gate: gate.clone(),
        submitted: submitted.clone(),
        done: drained,
    };
    let (entered, ready) = mpsc::channel();
    let g = gate.clone();
    let p = power.clone();
    let i = identity.clone();
    let task_count = submitted.clone();
    let task_done = done.clone();
    let coordinator = Arc::new(Coordinator::new(Adapters {
        power: Arc::new(move || {
            p.fetch_add(1, Ordering::SeqCst);
            entered.send(()).unwrap();
            let mut open = g.0.lock().unwrap();
            while !*open {
                open = g.1.wait(open).unwrap();
            }
            Ok(PowerReading {
                ac: 1,
                flags: 8,
                percent: 75,
            })
        }),
        identity: Arc::new(move || {
            i.fetch_add(1, Ordering::SeqCst);
            Ok(DeviceReading::default())
        }),
        timestamp: Arc::new(|| Ok(1234)),
        spawn: Arc::new(move |job| {
            submitted.fetch_add(1, Ordering::SeqCst);
            let done = Done(done.clone());
            std::thread::Builder::new().spawn(move || {
                let _done = done;
                job();
            })
        }),
        submit: Arc::new(move |job| {
            task_count.fetch_add(1, Ordering::SeqCst);
            let done = Done(task_done.clone());
            Ok(tauri::async_runtime::spawn_blocking(move || {
                let _done = done;
                job()
            }))
        }),
    }));
    let session = Arc::new(Session::new(coordinator, true));
    let s = Arc::new(Automatic::default());
    let now = Instant::now();
    register(&s, Consumer::Main, now, None);
    register(&s, Consumer::Qam, now, Some(1));
    let selection = session.select(None).unwrap().0;
    let mut cycle = s
        .begin(
            now + AUTOMATIC_REFRESH_INTERVAL,
            visible(true, true, 1),
            Some(selection),
        )
        .unwrap();
    let automatic = s.acquire(&mut cycle, &session, || visible(true, true, 1));
    ready.recv().unwrap();
    // Visibility/epoch changes after valid admission discard interest, not actual work.
    let hidden = visible(false, false, 2);
    assert!(s
        .begin(now + Duration::from_secs(100), hidden, Some(selection))
        .is_none());
    assert!(s.state.lock().unwrap().outstanding);
    let owner = s.foreground(Consumer::Main).unwrap();
    let manual = session.read(selection);
    ready.recv().unwrap();
    drop(manual);
    drop(owner); // caller abandonment is not completion of the native job
    assert_eq!(s.state.lock().unwrap().slots[0].foreground, 0);
    assert_eq!(
        tauri::async_runtime::block_on(session.read(selection)).unwrap_err(),
        super::super::coordinator::BUSY
    );
    let mock = session.select(Some(ProviderMode::Mock)).unwrap().0;
    assert_eq!(
        tauri::async_runtime::block_on(session.read(mock))
            .unwrap()
            .source,
        DataSource::Mock
    );
    let restored = session.select(Some(ProviderMode::Auto)).unwrap().0;
    assert!(s
        .begin(
            now + Duration::from_secs(200),
            visible(true, false, 2),
            Some(restored)
        )
        .is_none());
    assert_eq!(power.load(Ordering::SeqCst), 2);
    assert_eq!(
        tauri::async_runtime::block_on(session.read(restored)).unwrap_err(),
        super::super::coordinator::BUSY
    );
    drop(drain); // opens gates and drains every submitted power/identity/Mock task, even on unwind
    let result = tauri::async_runtime::block_on(automatic);
    assert!(result.is_err());
    let completed = now + Duration::from_secs(201);
    s.finish(cycle, result, completed, hidden, &session, |_, _| {
        panic!("hidden/superseded result")
    });
    assert!(!s.state.lock().unwrap().outstanding);
    assert!(s.begin(completed, hidden, Some(restored)).is_none());
    assert!(s.state.lock().unwrap().deadline.is_none());
    assert!(s
        .begin(completed, visible(true, false, 2), Some(restored))
        .is_none());
    assert_eq!(
        s.state.lock().unwrap().deadline,
        Some(completed + AUTOMATIC_REFRESH_INTERVAL)
    );
    assert_eq!(
        run(
            &s,
            &session,
            completed + AUTOMATIC_REFRESH_INTERVAL,
            visible(true, false, 2)
        )
        .len(),
        1
    );
    assert_eq!(power.load(Ordering::SeqCst), 3);
    assert_eq!(identity.load(Ordering::SeqCst), 1);
}

#[test]
fn p22_p26_p32_expanded_snapshot_is_shared_with_unchanged_event_envelope() {
    use super::super::{ChargeState, PowerSource};
    let (scheduler, session, power, _) = setup(true);
    let now = Instant::now();
    register(&scheduler, Consumer::Main, now, None);
    register(&scheduler, Consumer::Qam, now, Some(7));
    let events = run(
        &scheduler,
        &session,
        now + AUTOMATIC_REFRESH_INTERVAL,
        visible(true, true, 7),
    );
    assert_eq!(events.len(), 2);
    assert_eq!(power.load(Ordering::SeqCst), 1);
    assert_eq!(events[0].1.snapshot, events[1].1.snapshot);
    for (_, event) in &events {
        let snapshot = event.snapshot.as_ref().unwrap();
        assert_eq!(snapshot.power_source, PowerSource::Online);
        assert_eq!(snapshot.charge_state, ChargeState::Unknown);
        assert_eq!(snapshot.captured_at_unix_ms, 1234);
        let json = serde_json::to_value(event).unwrap();
        let mut keys: Vec<_> = json
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "cycle",
                "epoch",
                "error",
                "generation",
                "lease",
                "revision",
                "snapshot"
            ]
        );
        assert_eq!(json["snapshot"]["powerSource"], "online");
        assert_eq!(json["snapshot"]["capturedAtUnixMs"], 1234);
        assert_eq!(json["cycle"], "1");
        assert_eq!(json["generation"], "0");
        assert_eq!(json["revision"], 1);
        assert!(json["error"].is_null());
        ack(
            &scheduler,
            Consumer::from_label(if event.epoch.is_some() {
                "quick-access"
            } else {
                "main"
            })
            .unwrap(),
            event,
            now + AUTOMATIC_REFRESH_INTERVAL,
        );
    }
    let next = run(
        &scheduler,
        &session,
        now + AUTOMATIC_REFRESH_INTERVAL * 2,
        visible(true, true, 7),
    );
    assert_eq!(next.len(), 2);
    assert_eq!(power.load(Ordering::SeqCst), 2);
    assert_eq!(
        next[0].1.snapshot.as_ref().unwrap().charge_state,
        ChargeState::Charging
    );
    session.coordinator.close();
}
