//! Process-level startup checks. Deliberately never passes --snapshot.
use std::process::Command;
fn command(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_nepteer-system-snapshot-diagnostic"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn help_starts_without_acquisition() {
    let out = command(&["--help"]);
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout)
        .unwrap()
        .contains("--snapshot"));
    assert!(out.stderr.is_empty());
}
#[test]
fn version_starts_without_acquisition() {
    let out = command(&["--version"]);
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout).unwrap().contains("0.1.0"));
}
#[test]
fn invalid_invocations_never_acquire() {
    for args in [vec![], vec!["--invalid"], vec!["--snapshot", "--help"]] {
        let out = command(&args);
        assert_eq!(out.status.code(), Some(64));
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(json["exit_code"], 64);
        assert!(json["measurements"].is_null());
    }
}
