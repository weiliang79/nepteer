use super::*;
use std::io::Write;
fn handle_count() -> u32 {
    let mut n = 0;
    assert_ne!(
        unsafe { GetProcessHandleCount(GetCurrentProcess(), &mut n) },
        0
    );
    n
}
fn fixture_path() -> PathBuf {
    std::env::current_dir()
        .unwrap()
        .join("target/physical-fixture.exe")
}
fn verified(path: &Path) -> Verified {
    let b = std::fs::read(path).unwrap();
    let mut identity = json!({});
    verify_inner(path, b.len() as u64, &hash(&b).unwrap(), &mut identity).unwrap()
}
#[test]
fn native_identity_capture_ownership_and_measurement() {
    assert_eq!(std::mem::size_of::<FILETIME>(), 8);
    assert_eq!(std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>(), 80);
    assert_eq!(
        std::mem::offset_of!(PROCESS_MEMORY_COUNTERS_EX, PeakWorkingSetSize),
        8
    );
    assert_eq!(
        std::mem::offset_of!(PROCESS_MEMORY_COUNTERS_EX, PrivateUsage),
        72
    );
    assert_eq!(
        hash(b"abc").unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let source = fixture_path();
    assert!(
        source.is_file(),
        "compile controlled tests/physical-fixture.rs first"
    );
    let root = std::env::temp_dir().join(format!("nepteer W31A2 空格 {}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let exe = root.join("synthetic target 测试.exe");
    std::fs::copy(&source, &exe).unwrap();
    let mut id = json!({});
    assert!(verify(&exe, &mut id).is_err()); // physical constants reject fixture
    for path in [
        "relative.exe",
        r"\\unreachable.invalid\share\target.exe",
        r"\\?\GLOBALROOT\Device\HarddiskVolume1\target.exe",
        r"C:target.exe",
        r"C:\target.exe:alternate",
    ] {
        assert!(verify(Path::new(path), &mut id).is_err());
    }
    FAULT.with(|f| f.set(Some("reparse_attribute")));
    assert!(verify(&exe, &mut id).is_err());
    FAULT.with(|f| f.set(None));
    assert!(verify(&root.join("missing.exe"), &mut id).is_err());
    let b = std::fs::read(&exe).unwrap();
    assert!(verify_inner(&exe, b.len() as u64, &"0".repeat(64), &mut id).is_err());
    let fake = root.join("not-pe.exe");
    std::fs::write(&fake, b"abc").unwrap();
    assert!(verify_inner(&fake, 3, &hash(b"abc").unwrap(), &mut id).is_err());
    let v = verified(&exe);
    let hardlink = root.join("same file hardlink.exe");
    std::fs::hard_link(&exe, &hardlink).unwrap();
    assert!(OpenOptions::new().write(true).open(&hardlink).is_err());
    assert!(
        OpenOptions::new().write(true).open(&exe).is_err(),
        "verified file denies write"
    );
    assert!(
        std::fs::rename(&exe, root.join("replaced.exe")).is_err(),
        "verified file denies replacement"
    );
    assert!(
        std::fs::rename(&root, root.with_extension("moved")).is_err(),
        "resolved parent pinned"
    );
    let sentinel_path = root.join("sentinel");
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&sentinel_path)
        .unwrap();
    file.write_all(b"NEPTEER-UNRELATED-INHERITABLE-SENTINEL")
        .unwrap();
    file.seek(SeekFrom::Start(0)).unwrap();
    assert_ne!(
        unsafe { SetHandleInformation(raw(&file), HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) },
        0
    );
    std::env::set_var("NEPTEER_W31A2_SENTINEL", (raw(&file) as usize).to_string());
    let mut reports = Vec::new();
    for mode in [
        "valid",
        "valid",
        "nonzero",
        "empty",
        "malformed",
        "encoding",
        "schema",
        "revision",
        "target",
        "capability",
        "exit_mismatch",
        "partial",
        "both",
        "buffer",
        "exact_cap",
        "over_cap",
        "stderr_over_cap",
        "memory",
        "stalled",
    ] {
        std::env::set_var("NEPTEER_W31A2_MODE", mode);
        let before = handle_count();
        let o = observe(
            &v,
            "--snapshot",
            if mode == "stalled" {
                Duration::from_millis(250)
            } else {
                WAIT_LIMIT
            },
        )
        .unwrap();
        let after = handle_count();
        println!("W31A2 handle count mode={mode}: before={before} after={after}");
        if !reports.is_empty() {
            assert_eq!(
                after, before,
                "per-invocation handle growth after first-use initialization"
            );
        }
        let shaped = json!({"identity":{"state":"verified"},"observation":o.report});
        if ["valid", "both", "buffer", "memory", "exact_cap"].contains(&mode) {
            assert!(complete(&shaped));
        } else {
            assert!(!complete(&shaped));
        }
        if mode == "valid" {
            let evidence = root.join(format!("success-evidence-{}", reports.len()));
            std::fs::create_dir(&evidence).unwrap();
            let mut saved = shaped.clone();
            assert_eq!(preserve(&mut saved, &o.stdout, &o.stderr, &evidence, 0), 0);
            assert_eq!(
                std::fs::read(evidence.join("w2-stdout.bin")).unwrap(),
                o.stdout
            );
            let failed = root.join(format!("failed-evidence-{}", reports.len()));
            std::fs::create_dir(&failed).unwrap();
            std::fs::create_dir(failed.join("w2-stdout.bin")).unwrap();
            assert_eq!(preserve(&mut saved, &o.stdout, &o.stderr, &failed, 0), 74);
            let saved: Value =
                serde_json::from_slice(&std::fs::read(failed.join("resource.json")).unwrap())
                    .unwrap();
            assert_eq!(saved["observation"]["external_exit"]["value"], 0);
            assert_eq!(saved["output_preservation"]["state"], "write_failure");
        }
        let index = reports.len();
        let output_dir =
            PathBuf::from("target/physical-fixture-output").join(format!("{index:02}-{mode}"));
        std::fs::create_dir_all(&output_dir).unwrap();
        std::fs::write(output_dir.join("stdout.bin"), &o.stdout).unwrap();
        std::fs::write(output_dir.join("stderr.bin"), &o.stderr).unwrap();
        reports.push(json!({"mode":mode,"report":o.report,"stdout_bytes":o.stdout.len().to_string(),"stderr_bytes":o.stderr.len().to_string(),"handles_before":before,"handles_after":after}));
        std::fs::write("target/physical-fixture-evidence.json",serde_json::to_vec_pretty(&json!({"schema":"nepteer.w31a2-controlled-validation.v1","revision":option_env!("NEPTEER_HARNESS_REVISION"),"physical_target_executed":false,"partial":true,"observer_children_completed":reports.len(),"reports":reports})).unwrap()).unwrap();
        let r = &o.report;
        assert!(
            String::from_utf8_lossy(&o.stderr).contains("sentinel_excluded"),
            "{mode}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(o.stdout.len() <= STDOUT_CAP && o.stderr.len() <= STDERR_CAP);
        if mode == "stalled" {
            assert_eq!(r["cleanup"]["state"], "forced_termination_confirmed");
            assert_eq!(r["termination"]["reason"]["state"], "observation_timeout");
        } else {
            assert_eq!(r["cleanup"]["remaining_owned_children"], "0");
        }
        if ["valid", "both", "buffer", "memory"].contains(&mode) {
            let mut expected =
                include_bytes!("../../tests/fixtures/physical-fixture-report.json").to_vec();
            if mode == "buffer" {
                expected.extend_from_slice(&[b' '; 32768]);
            }
            assert_eq!(o.stdout, expected, "original stdout bytes changed");
            assert_eq!(
                r["diagnostic"]["state"], "valid_complete_success",
                "{mode}: {r}"
            );
        } else if mode == "exact_cap" {
            assert_eq!(o.stdout.len(), STDOUT_CAP);
            assert_eq!(r["capture"]["stdout"]["state"], "complete");
        } else {
            assert_ne!(r["diagnostic"]["state"], "valid_complete_success", "{mode}");
        }
        if mode == "over_cap" {
            assert_eq!(r["capture"]["stdout"]["state"], "cap_exceeded_truncated");
        }
        if mode == "stderr_over_cap" {
            assert_eq!(r["capture"]["stderr"]["state"], "cap_exceeded_truncated");
        }
        if mode == "nonzero" {
            assert_eq!(r["external_exit"]["value"], 7);
            assert!(!o.stdout.is_empty());
        }
        if mode == "memory" {
            assert!(
                exact(&r["counters"]["memory"]["peak_working_set"]["value"]).unwrap()
                    > 16 * 1024 * 1024
            );
        }
        let c = &r["counters"];
        for field in ["user", "kernel", "total"] {
            assert!(metric_valid(&c["cpu"][field], false), "{mode}: {c}");
        }
        assert!(metric_valid(&c["cycles"], true));
        assert!(metric_valid(&c["memory"]["peak_working_set"], true));
        assert_eq!(
            combined_cpu(
                exact(&c["cpu"]["user"]["value"]).unwrap(),
                exact(&c["cpu"]["kernel"]["value"]).unwrap()
            ),
            exact(&c["cpu"]["total"]["value"])
        );
    }
    let before = handle_count();
    FAULT.with(|f| f.set(Some("after_attributes")));
    for _ in 0..5 {
        assert!(observe(&v, "--snapshot", WAIT_LIMIT).is_err());
    }
    FAULT.with(|f| f.set(None));
    assert_eq!(before, handle_count(), "partial setup leaked handles");
    std::env::set_var("NEPTEER_W31A2_MODE", "stalled");
    for name in [
        "after_attributes",
        "after_launch",
        "drain_error",
        "query_error",
        "unconfirmed",
    ] {
        FAULT.with(|v| v.set(Some(name)));
        let result = observe(&v, "--snapshot", Duration::from_millis(250));
        FAULT.with(|v| v.set(None));
        if name == "after_attributes" {
            assert!(result.is_err());
        } else {
            let o = result.unwrap();
            if name == "unconfirmed" {
                assert_eq!(o.report["cleanup"]["state"], "termination_unconfirmed");
            }
            if name == "query_error" {
                assert_eq!(o.report["counters"]["cpu"]["state"], "native_error");
            }
            if name == "drain_error" {
                assert_eq!(o.report["capture"]["stdout"]["state"], "drain_error");
            }
            reports.push(json!({"injected_failure":name,"report":o.report}));
        }
    }
    let c = counters(null_mut());
    for name in ["cpu", "cycles", "memory"] {
        assert_eq!(c[name]["state"], "native_error");
        assert_eq!(c[name]["win32_error"], ERROR_INVALID_HANDLE);
    }
    let saved = root.join("evidence");
    std::fs::create_dir(&saved).unwrap();
    assert_eq!(measure(&exe, &saved), 66); // no physical target launch
    let saved_report: Value =
        serde_json::from_slice(&std::fs::read(saved.join("resource.json")).unwrap()).unwrap();
    assert_eq!(saved_report["observation"], Value::Null);
    assert_eq!(measure(&exe, &saved), 74); // existing files never overwritten
    drop(v);
    drop(file);
    std::env::remove_var("NEPTEER_W31A2_MODE");
    std::env::remove_var("NEPTEER_W31A2_SENTINEL");
    std::fs::remove_dir_all(root).unwrap();
    std::fs::write("target/physical-fixture-evidence.json",serde_json::to_vec_pretty(&json!({"schema":"nepteer.w31a2-controlled-validation.v1","revision":option_env!("NEPTEER_HARNESS_REVISION"),"physical_target_executed":false,"observer_children":23,"reports":reports})).unwrap()).unwrap();
}
