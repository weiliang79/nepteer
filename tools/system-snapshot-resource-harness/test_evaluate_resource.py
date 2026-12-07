import copy
import unittest
from evaluate_resource import POLICY, SCHEMA, W2_HASH, U64, evaluate, evaluate_set


def metric(n, unit):
    return dict(state="returned_zero_qualified" if n == 0 else "valid_nonzero", value=str(n), unit=unit)


def report():
    return dict(schema=SCHEMA, policy=POLICY, target="x86_64-pc-windows-msvc", mode="fixed_w2_one_shot", method="win32_retained_process_handle.v1", contract_version="1", identity=dict(state="verified", expected_sha256=W2_HASH, actual_sha256=W2_HASH, expected_size_bytes="439296", actual_size_bytes="439296", pe_machine="0x8664"), observation=dict(launch=dict(state="created", fixed_argument="--snapshot"), termination=dict(state="normal_observed"), external_exit=dict(state="valid", value=0), diagnostic=dict(state="valid_complete_success", reported_exit_code=0, acquisition_outcome="Success", capability_count=7, family_count=4), cleanup=dict(state="normal_termination_confirmed", remaining_owned_children="0"), invocation_latency=metric(10, "ns"), capture={n: dict(state="complete", eof=True, truncated=False, error=None, cap_bytes=str(cap), captured_bytes="10") for n, cap in [("stdout", 8388608), ("stderr", 65536)]}, counters=dict(retrieval_phase="after_observed_termination_retained_creation_handle", cpu=dict(user=metric(0, "100ns"), kernel=metric(0, "100ns"), total=metric(0, "100ns")), cycles=metric(100, "cycles"), memory={n: metric(100, "bytes") for n in ["peak_working_set", "current_working_set", "private_commit", "peak_commit"]})), output_preservation=dict(state="original_bytes_written"), harness_exit_code=0)


class Policy(unittest.TestCase):
    def test_latency_boundaries(self):
        for n, target, passes in [(49999999, True, True), (50000000, True, True), (50000001, False, True), (99999999, False, True), (100000000, False, True), (100000001, False, False)]:
            with self.subTest(n=n):
                r = report(); r["observation"]["invocation_latency"] = metric(n, "ns"); e = evaluate(r)
                self.assertEqual(e["eligible_standalone_screen"], passes); self.assertEqual(e["engineering_targets"]["latency"], target)

    def test_cpu_boundaries_and_returned_zero(self):
        for n in [0, 1, 249999, 250000, 250001, 499999, 500000, 500001]:
            with self.subTest(n=n):
                r = report(); cpu = r["observation"]["counters"]["cpu"]; cpu["user"] = metric(n, "100ns"); cpu["total"] = metric(n, "100ns"); e = evaluate(r)
                self.assertEqual(e["eligible_standalone_screen"], n <= 500000); self.assertEqual(e["engineering_targets"]["accounted_cpu"], n <= 250000)
                self.assertIn("zero is not zero consumption", e["CPU_qualification"])

    def test_cpu_missing_error_overflow_inconsistency(self):
        for name in ["user", "kernel", "total"]:
            for bad in [None, dict(state="native_error", value=None, win32_error=6), metric(U64 + 1, "100ns"), metric(10, "ms"), metric(10, "100ns") | {"state": "returned_zero_qualified"}]:
                with self.subTest(name=name, bad=bad):
                    r = report(); r["observation"]["counters"]["cpu"][name] = bad; self.assertFalse(evaluate(r)["eligible_standalone_screen"])
        for user, kernel, total in [(U64, 1, 0), (1, 1, 1)]:
            r = report(); r["observation"]["counters"]["cpu"] = {n: metric(v, "100ns") for n, v in [("user", user), ("kernel", kernel), ("total", total)]}; self.assertFalse(evaluate(r)["eligible_standalone_screen"])

    def test_cycles_required_positive_without_ceiling(self):
        for m, passes in [(metric(0, "cycles"), False), (None, False), (dict(state="native_error", value=None), False), (metric(1, "cycles"), True), (metric(U64, "cycles"), True)]:
            r = report(); r["observation"]["counters"]["cpu"].update(user=metric(1, "100ns"), total=metric(1, "100ns")); r["observation"]["counters"]["cycles"] = m; self.assertEqual(evaluate(r)["eligible_standalone_screen"], passes)

    def test_memory_boundaries_and_missing(self):
        for n in [0, 1, 8388607, 8388608, 8388609, 16777216, 16777217]:
            r = report(); r["observation"]["counters"]["memory"]["peak_working_set"] = metric(n, "bytes"); self.assertEqual(evaluate(r)["eligible_standalone_screen"], 0 < n <= 16777216)
        for bad in [None, dict(state="native_error", value=None), dict(state="unsupported", value=None)]:
            r = report(); r["observation"]["counters"]["memory"]["peak_working_set"] = bad; self.assertFalse(evaluate(r)["eligible_standalone_screen"])

    def test_supplementary_remains_visible(self):
        for m in [metric(16777217, "bytes"), None, dict(state="native_error", value=None)]:
            r = report(); r["observation"]["counters"]["memory"]["peak_commit"] = m; e = evaluate(r); self.assertTrue(e["eligible_standalone_screen"]); self.assertTrue(e["supplementary_issues"])

    def test_target_lifecycle_capture_and_missing(self):
        paths = [("identity", "state", "mismatch"), ("observation", "termination", {"state": "exceptional"}), ("observation", "external_exit", {"state": "valid", "value": 7}), ("observation", "diagnostic", {"state": "invalid"}), ("observation", "diagnostic", {"state": "valid_complete_success", "capability_count": 6}), ("observation", "cleanup", {"state": "forced_termination_confirmed", "remaining_owned_children": "0"}), ("observation", "cleanup", {"state": "termination_unconfirmed", "remaining_owned_children": None}), ("observation", "counters", None), ("observation", "invocation_latency", None)]
        for a, b, v in paths:
            r = report(); r[a][b] = v; self.assertFalse(evaluate(r)["eligible_standalone_screen"])
        for stream in ["stdout", "stderr"]:
            for field, value in [("truncated", True), ("state", "drain_error"), ("eof", False), ("captured_bytes", "999999999")]:
                r = report(); r["observation"]["capture"][stream][field] = value; self.assertFalse(evaluate(r)["eligible_standalone_screen"])
        self.assertFalse(evaluate({})["eligible_standalone_screen"])
        self.assertFalse(evaluate(None)["eligible_standalone_screen"])
        for key in ["identity", "observation", "output_preservation"]:
            for invalid in ["invalid", [1], 1.5]:
                r=report();r[key]=invalid;self.assertFalse(evaluate(r)["eligible_standalone_screen"])
        r=report();r["observation"]["external_exit"]["value"]=False;self.assertFalse(evaluate(r)["eligible_standalone_screen"])

    def test_five_sample_set_and_outlier(self):
        samples = [report() for _ in range(5)]; self.assertTrue(evaluate_set(samples)["five_sample_screen_eligible"])
        samples[3]["observation"]["invocation_latency"] = metric(100000001, "ns"); original = copy.deepcopy(samples); e = evaluate_set(samples); self.assertFalse(e["five_sample_screen_eligible"]); self.assertEqual(e["observations"][3]["raw"]["latency"], "100000001"); self.assertEqual(original, samples)
        samples[3] = {}; self.assertFalse(evaluate_set(samples)["five_sample_screen_eligible"])
        self.assertFalse(evaluate_set(samples[:4])["five_sample_screen_eligible"])
        samples = [report() for _ in range(5)]; samples[0]["observation"]["counters"]["memory"]["peak_commit"] = metric(16777217, "bytes"); self.assertTrue(evaluate_set(samples)["five_sample_screen_eligible"]); self.assertTrue(evaluate_set(samples)["observations"][0]["supplementary_issues"])
        samples[0]["policy"] = "v0.2"; self.assertFalse(evaluate_set(samples)["five_sample_screen_eligible"])


if __name__ == "__main__":
    unittest.main()
