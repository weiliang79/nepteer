//! Fixed W2 envelope validation; W1 remains the authoritative semantic implementation.
use serde_json::{json, Value};
use std::{ffi::OsString, io::Write, path::Path};
pub const POLICY: &str = "nepteer.standalone-resource-screening.v0.3";
pub const SCHEMA: &str = "nepteer.system-snapshot-resource-harness.v1";
pub const W2_REVISION: &str = "b41e1287a859bfdcb946138bba420d9232be05ca";
pub const W2_HASH: &str = "d78c805a2073cfcdb7fab5da644ae0a902a838e217bcf256cfdb2ee8d3ad94a4";
pub const W2_SIZE: u64 = 439296;
pub const TARGET: &str = "x86_64-pc-windows-msvc";
pub const STDOUT_CAP: usize = 8 * 1024 * 1024;
pub const STDERR_CAP: usize = 64 * 1024;
pub const CAPABILITIES: [&str; 7] = [
    "MEM01", "MEM02", "MEM03", "MEM04", "MEM05", "CPU03", "SYS01",
];
pub const UNITS: [&str; 7] = [
    "bytes",
    "bytes",
    "bytes",
    "hundredths_percent_truncated",
    "bytes_charge_and_limit",
    "group_aware_membership",
    "milliseconds",
];
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Measure {
        target: OsString,
        evidence_dir: OsString,
    },
}
pub fn parse(args: &[OsString]) -> Result<Command, &'static str> {
    match args {
        [s] if s == "--help" => Ok(Command::Help),
        [s] if s == "--version" => Ok(Command::Version),
        [cmd, target, flag, dir]
            if cmd == "measure"
                && flag == "--evidence-dir"
                && !target.is_empty()
                && !dir.is_empty() =>
        {
            Ok(Command::Measure {
                target: target.clone(),
                evidence_dir: dir.clone(),
            })
        }
        _ => Err("use --help; explicit fixed-target measurement command required"),
    }
}
pub fn metric(n: u64, unit: &str) -> Value {
    json!({"state":if n == 0 {"returned_zero_qualified"} else {"valid_nonzero"},"value":n.to_string(),"unit":unit})
}
pub fn unavailable(state: &str, operation: &str, code: Option<u32>) -> Value {
    json!({"state":state,"value":null,"operation":operation,"win32_error":code})
}
pub fn exact(v: &Value) -> Option<u64> {
    let s = v.as_str()?;
    if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}
pub fn validate_w2(bytes: &[u8], external: Option<u32>) -> Result<Value, &'static str> {
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid_utf8")?;
    let r: Value = serde_json::from_str(text).map_err(|_| "invalid_json")?;
    if r["schema"] != "nepteer.system-snapshot-diagnostic.v1"
        || r["revision"] != W2_REVISION
        || r["target"] != TARGET
    {
        return Err("unexpected_identity_or_schema");
    }
    if external != Some(0) || r["exit_code"] != 0 || r["outcome"] != "Success" {
        return Err("unsuccessful_or_disagreeing_exit");
    }
    let request = &r["request"];
    if request["source"] != json!({"backend":"WindowsDiagnosticV1","identity":"1","generation":"1"})
        || request["sequence"] != "1"
        || exact(&request["started"]).is_none()
    {
        return Err("invalid_request");
    }
    if r["cleanup"] != "all_adapters_returned_buffers_released_owner_closed" {
        return Err("invalid_cleanup");
    }
    let published = exact(&r["published_ms"]).ok_or("missing_publication_time")?;
    let completed = exact(&r["completed_ms"]).ok_or("missing_completion_time")?;
    if completed < published {
        return Err("invalid_report_time");
    }
    let families = r["families"].as_array().ok_or("missing_families")?;
    if families.len() != 4 {
        return Err("invalid_families");
    }
    let mut previous = exact(&request["started"]).unwrap();
    for (f, name) in families
        .iter()
        .zip(["Physical", "Commit", "Topology", "Uptime"])
    {
        if f["family"] != name
            || f["status"] != "acquired_semantics_in_measurements"
            || f.get("native_error") != Some(&Value::Null)
        {
            return Err("failed_family");
        }
        let start = exact(&f["started_ms"]).ok_or("invalid_family_time")?;
        let observed = exact(&f["observed_ms"]).ok_or("invalid_family_time")?;
        let end = exact(&f["completed_ms"]).ok_or("invalid_family_time")?;
        if start < previous || observed < start || end < observed || end > published {
            return Err("invalid_family_time");
        }
        previous = end;
    }
    let measurements = r["measurements"]
        .as_object()
        .ok_or("missing_measurements")?;
    if measurements.len() != 7 {
        return Err("invalid_capability_inventory");
    }
    for (name, unit) in CAPABILITIES.iter().zip(UNITS) {
        let m = &r["measurements"][name];
        let v = &m["view"];
        let o = &v["observation"];
        let latest = &v["latest"];
        if m["unit"] != unit
            || v["availability"] != "Current"
            || o["request"] != *request
            || latest["request"] != *request
            || latest.get("error") != Some(&Value::Null)
            || o.get("value").is_none_or(Value::is_null)
        {
            return Err("invalid_capability_observation");
        }
        let observed = exact(&o["observed"]).ok_or("invalid_observation_time")?;
        let end = exact(&o["completed"]).ok_or("invalid_observation_time")?;
        if observed > end
            || end > published
            || exact(&latest["observed"]) != Some(observed)
            || exact(&latest["completed"]) != Some(end)
            || exact(&v["age_ms"]) != published.checked_sub(observed)
        {
            return Err("invalid_observation_time");
        }
    }
    Ok(
        json!({"state":"valid_complete_success","reported_exit_code":r["exit_code"],"acquisition_outcome":r["outcome"],"capability_count":7,"family_count":4}),
    )
}
/// create_new prevents silent replacement. Report files can remain partial on IO failure.
pub fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    f.write_all(bytes).and_then(|_| f.flush())
}

#[cfg(test)]
pub(crate) fn fixture_report() -> Value {
    let request = json!({"source":{"backend":"WindowsDiagnosticV1","identity":"1","generation":"1"},"sequence":"1","started":"0"});
    let mut m = serde_json::Map::new();
    for (name, unit) in CAPABILITIES.iter().zip(UNITS) {
        m.insert(name.to_string(),json!({"unit":unit,"view":{"availability":"Current","age_ms":"0","observation":{"request":request,"observed":"1","completed":"1","value":{"synthetic_fixture":true}},"latest":{"request":request,"observed":"1","completed":"1","error":null}}}));
    }
    json!({"schema":"nepteer.system-snapshot-diagnostic.v1","revision":W2_REVISION,"target":TARGET,"request":request,"outcome":"Success","exit_code":0,"families":(["Physical","Commit","Topology","Uptime"].map(|f|json!({"family":f,"status":"acquired_semantics_in_measurements","started_ms":"1","observed_ms":"1","completed_ms":"1","native_error":null}))),"measurements":m,"published_ms":"1","completed_ms":"1","cleanup":"all_adapters_returned_buffers_released_owner_closed"})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cli_never_accepts_overrides() {
        for a in [
            vec![],
            vec!["measure"],
            vec!["--snapshot"],
            vec!["measure", "x", "--evidence-dir", "y", "--snapshot"],
            vec!["measure", "x", "--hash", "h"],
            vec!["--pid", "1"],
        ] {
            assert!(parse(&a.iter().map(OsString::from).collect::<Vec<_>>()).is_err());
        }
        assert_eq!(parse(&["--help".into()]), Ok(Command::Help));
        assert_eq!(parse(&["--version".into()]), Ok(Command::Version));
        assert!(matches!(
            parse(&[
                "measure".into(),
                "空 格.exe".into(),
                "--evidence-dir".into(),
                "e".into()
            ]),
            Ok(Command::Measure { .. })
        ));
    }
    #[test]
    fn complete_w2_envelope_and_rejections() {
        let r = fixture_report();
        assert!(validate_w2(&serde_json::to_vec(&r).unwrap(), Some(0)).is_ok());
        for (p, v) in [
            ("/schema", json!("other")),
            ("/revision", json!("other")),
            ("/target", json!("other")),
            ("/outcome", json!("PartialSuccess")),
            ("/exit_code", json!(2)),
            ("/request/source/backend", json!("SyntheticV1")),
            ("/cleanup", json!("pending")),
            ("/families/0/status", json!("failed")),
            (
                "/measurements/MEM01/view/availability",
                json!("Unavailable"),
            ),
        ] {
            let mut bad = r.clone();
            *bad.pointer_mut(p).unwrap() = v;
            assert!(
                validate_w2(&serde_json::to_vec(&bad).unwrap(), Some(0)).is_err(),
                "{p}"
            );
        }
        let mut bad = r.clone();
        bad["measurements"].as_object_mut().unwrap().remove("CPU03");
        assert!(validate_w2(&serde_json::to_vec(&bad).unwrap(), Some(0)).is_err());
        for bytes in [b"".as_slice(), b"{", b"\xff"] {
            assert!(validate_w2(bytes, Some(0)).is_err());
        }
        assert!(validate_w2(&serde_json::to_vec(&r).unwrap(), Some(7)).is_err());
    }
    #[test]
    fn exact_counters_and_write_failure() {
        assert_eq!(metric(u64::MAX, "cycles")["value"], u64::MAX.to_string());
        assert_eq!(metric(0, "100ns")["state"], "returned_zero_qualified");
        assert!(exact(&json!(9007199254740993u64)).is_none());
        assert!(exact(&json!("18446744073709551616")).is_none());
        assert!(write_new(Path::new("nonexistent-parent-for-write-test/report"), b"x").is_err());
    }
}
