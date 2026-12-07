import copy
import unittest
from characterize_cpu import characterize, counter, LEVELS


def metric(n):
    return {"state": "returned_nonzero" if n else "returned_zero_semantics_require_review", "value": str(n)}


def evidence():
    reports = []
    for i, (level, count) in enumerate(LEVELS.items()):
        for _ in range(count):
            c = {"cpu": {"user": metric(0), "kernel": metric(1), "total": metric(1)}, "cycles": metric((i + 1) * 100)}
            reports.append({"fixture": level, "after_exit": c, "limited_after_exit": copy.deepcopy(c)})
    return {"schema": "nepteer.w31a-fixture-investigation.v1", "revision": "synthetic", "target": "synthetic", "reports": reports}


class AnalysisTests(unittest.TestCase):
    def test_large_values_remain_exact(self):
        self.assertEqual(counter(metric(2**64 - 1)), 2**64 - 1)
        self.assertEqual(counter(metric(0)), 0)
        for value in [2**64, -1]:
            with self.assertRaises(ValueError):
                counter(metric(value))

    def test_missing_and_inconsistent_values_rejected(self):
        for m in [{"state": "native_error", "value": None}, {"state": "returned_nonzero", "value": "0"}]:
            with self.assertRaises(ValueError):
                counter(m)
        e = evidence()
        e["reports"][0]["after_exit"]["cpu"]["total"] = metric(2)
        with self.assertRaises(ValueError):
            characterize(e)

    def test_combined_overflow_rejected(self):
        e = evidence()
        for phase in ("after_exit", "limited_after_exit"):
            e["reports"][0][phase]["cpu"] = {"user": metric(2**64 - 1), "kernel": metric(1), "total": metric(0)}
        with self.assertRaises(ValueError):
            characterize(e)
        with self.assertRaises(ValueError):
            counter(None)

    def test_overlap_is_reported_without_fitting_threshold(self):
        e = evidence()
        for r in e["reports"]:
            if r["fixture"] == "cpu_short":
                r["after_exit"]["cycles"] = metric(100)
                r["limited_after_exit"]["cycles"] = metric(100)
        result = characterize(e)
        self.assertFalse(result["strict_observed_separation"]["minimal_to_cpu_short"])
        self.assertEqual(result["physical_readiness"], "not_admitted")

    def test_zero_cycles_and_missing_sample_reject(self):
        for alter in ["zero", "missing"]:
            e = evidence()
            if alter == "zero":
                e["reports"][0]["after_exit"]["cycles"] = metric(0)
                e["reports"][0]["limited_after_exit"]["cycles"] = metric(0)
            else:
                e["reports"].pop()
            with self.assertRaises(ValueError):
                characterize(e)


if __name__ == "__main__":
    unittest.main()
