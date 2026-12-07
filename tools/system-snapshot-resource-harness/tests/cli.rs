use std::process::Command;
#[test]
fn nonlaunching_cli_and_identity_rejection() {
    let exe = env!("CARGO_BIN_EXE_nepteer-system-snapshot-resource-harness");
    for (args, code) in [
        (vec!["--help"], 0),
        (vec!["--version"], 0),
        (vec![], 64),
        (vec!["--snapshot"], 64),
        (
            vec!["measure", "x", "--evidence-dir", "y", "--snapshot"],
            64,
        ),
        (vec!["measure", "x", "--hash", "anything"], 64),
    ] {
        let o = Command::new(exe).args(args).output().unwrap();
        assert_eq!(o.status.code(), Some(code));
    }
    let dir = std::env::temp_dir().join(format!("nepteer-cli-{}", std::process::id()));
    let o = Command::new(exe)
        .arg("measure")
        .arg(exe)
        .arg("--evidence-dir")
        .arg(&dir)
        .output()
        .unwrap();
    #[cfg(all(windows, target_arch = "x86_64", target_env = "msvc"))]
    {
        assert_eq!(o.status.code(), Some(66));
        let r: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("resource.json")).unwrap()).unwrap();
        assert!(r["observation"].is_null());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[cfg(not(all(windows, target_arch = "x86_64", target_env = "msvc")))]
    {
        assert_eq!(o.status.code(), Some(65));
        assert!(!dir.exists());
    }
}
