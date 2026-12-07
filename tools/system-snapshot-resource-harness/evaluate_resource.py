"""Read-only Version 0.3 screen. Exact integers; never declares physical acceptance/P08."""
import json
from pathlib import Path
import sys

POLICY = "nepteer.standalone-resource-screening.v0.3"
SCHEMA = "nepteer.system-snapshot-resource-harness.v1"
W2_HASH = "d78c805a2073cfcdb7fab5da644ae0a902a838e217bcf256cfdb2ee8d3ad94a4"
U64 = 2**64 - 1


def counter(m, unit, positive=False):
    if not isinstance(m, dict) or m.get("unit") != unit:
        raise ValueError("missing metric or wrong unit")
    s = m.get("value")
    if not isinstance(s, str) or not s or not s.isascii() or not s.isdecimal():
        raise ValueError("not an exact decimal string")
    n = int(s)
    if n > U64 or (positive and n == 0):
        raise ValueError("overflow or required positive value absent")
    if m.get("state") != ("returned_zero_qualified" if n == 0 else "valid_nonzero"):
        raise ValueError("availability inconsistent with value")
    return n


def obj(v):
    return v if isinstance(v, dict) else {}


def evaluate(r):
    failures, incomplete, supplementary, targets, raw = [], [], [], {}, {}
    if not isinstance(r, dict):
        return {"eligible_standalone_screen": False, "incomplete": ["invalid report object"]}
    if r.get("schema") != SCHEMA or r.get("policy") != POLICY:
        incomplete.append("incorrect schema or policy version")
    if r.get("target") != "x86_64-pc-windows-msvc" or r.get("mode") != "fixed_w2_one_shot" or r.get("method") != "win32_retained_process_handle.v1" or r.get("contract_version") != "1":
        incomplete.append("incorrect measurement contract")
    identity = obj(r.get("identity"))
    if identity.get("state") != "verified" or identity.get("expected_sha256") != W2_HASH or identity.get("actual_sha256") != W2_HASH or identity.get("expected_size_bytes") != "439296" or identity.get("actual_size_bytes") != "439296" or identity.get("pe_machine") != "0x8664":
        incomplete.append("fixed target identity unestablished")
    o = obj(r.get("observation"))
    checks = [
        (obj(o.get("launch")).get("state") == "created", "target launch"),
        (obj(o.get("launch")).get("fixed_argument") == "--snapshot", "fixed argument"),
        (obj(o.get("termination")).get("state") == "normal_observed", "normal termination"),
        (o.get("external_exit") == {"state": "valid", "value": 0} and type(obj(o.get("external_exit")).get("value")) is int, "successful external exit"),
        (obj(o.get("diagnostic")).get("state") == "valid_complete_success" and obj(o.get("diagnostic")).get("reported_exit_code") == 0 and obj(o.get("diagnostic")).get("acquisition_outcome") == "Success" and obj(o.get("diagnostic")).get("capability_count") == 7 and obj(o.get("diagnostic")).get("family_count") == 4, "complete W2 report"),
        (obj(o.get("cleanup")).get("state") == "normal_termination_confirmed" and obj(o.get("cleanup")).get("remaining_owned_children") == "0", "confirmed normal owned-child cleanup"),
        (obj(r.get("output_preservation")).get("state") == "original_bytes_written", "original output preservation"),
        (r.get("harness_exit_code") == 0 and type(r.get("harness_exit_code")) is int, "successful harness evidence completion"),
    ]
    capture = obj(o.get("capture"))
    for stream, cap in [("stdout", 8388608), ("stderr", 65536)]:
        m = obj(capture.get(stream))
        checks.append((m.get("state") == "complete" and m.get("eof") is True and m.get("truncated") is False and m.get("error") is None, stream + " complete capture"))
        try:
            if m.get("cap_bytes") != str(cap) or not isinstance(m.get("captured_bytes"), str) or not m["captured_bytes"].isascii() or not m["captured_bytes"].isdecimal() or not 0 <= int(m["captured_bytes"]) <= cap:
                raise ValueError()
        except (ValueError, KeyError, TypeError):
            incomplete.append(stream + " capture bounds")
    for ok, label in checks:
        if not ok:
            incomplete.append(label)
    c = obj(o.get("counters"))
    if c.get("retrieval_phase") != "after_observed_termination_retained_creation_handle":
        incomplete.append("counter retrieval phase")
    cpu = obj(c.get("cpu"))
    try:
        user, kernel, total = (counter(cpu.get(n), "100ns") for n in ("user", "kernel", "total"))
        if user + kernel > U64 or user + kernel != total:
            raise ValueError("CPU overflow/inconsistent total")
        raw["user_100ns"], raw["kernel_100ns"], raw["total_100ns"] = str(user), str(kernel), str(total)
        targets["accounted_cpu"] = total <= 250000
        if total > 500000:
            failures.append("accounted CPU exceeds 500000 native 100ns ticks")
    except ValueError as e:
        incomplete.append("accounted CPU: " + str(e))
    try:
        raw["cycles"] = str(counter(c.get("cycles"), "cycles", positive=True))
    except ValueError as e:
        incomplete.append("native cycles: " + str(e))
    mem = obj(c.get("memory"))
    for name, m, unit, target, ceiling, positive in [
        ("latency", o.get("invocation_latency"), "ns", 50000000, 100000000, False),
        ("peak_working_set", mem.get("peak_working_set"), "bytes", 8388608, 16777216, True),
    ]:
        try:
            n = counter(m, unit, positive)
            raw[name] = str(n)
            targets[name] = n <= target
            if n > ceiling:
                failures.append(name + " acceptance ceiling exceeded")
        except ValueError as e:
            incomplete.append(name + ": " + str(e))
    for name in ("current_working_set", "private_commit", "peak_commit"):
        try:
            n = counter(mem.get(name), "bytes")
            raw[name] = str(n)
            if name == "peak_commit":
                targets[name] = n <= 8388608
                if n > 16777216:
                    supplementary.append("peak commit supplementary ceiling exceeded; owner review")
        except ValueError as e:
            supplementary.append(name + " unavailable/invalid: " + str(e))
    return {"eligible_standalone_screen": not failures and not incomplete, "mandatory_failures": failures, "incomplete": incomplete, "engineering_targets": targets, "supplementary_issues": supplementary, "raw": raw, "CPU_qualification": "returned accounting only; zero is not zero consumption; effective accuracy unestablished; positive cycles have no numerical ceiling"}


def evaluate_set(reports):
    results = [evaluate(r) for r in reports]
    return {"schema": "nepteer.w31a2-policy-evaluation.v1", "policy": POLICY, "planned_samples": 5, "actual_samples": len(results), "five_sample_screen_eligible": len(results) == 5 and all(r["eligible_standalone_screen"] for r in results), "observations": results, "disposition": "coarse standalone screen only; W3.1C independent review required; P08 unresolved; W4 gated"}


if __name__ == "__main__":
    if len(sys.argv) != 6:
        sys.exit("usage: python evaluate_resource.py sample-01/resource.json ... sample-05/resource.json (exactly five paths; read-only)")
    print(json.dumps(evaluate_set([json.loads(Path(p).read_text(encoding="utf-8")) for p in sys.argv[1:]]), indent=2))
