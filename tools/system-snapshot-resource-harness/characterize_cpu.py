"""Exact descriptive analysis; never derives or approves a physical CPU budget."""
import json
from fractions import Fraction
from pathlib import Path
import sys

LEVELS = {"minimal": 5, "cpu_short": 3, "cpu": 3, "cpu_long": 3}


def counter(metric):
    if not isinstance(metric, dict):
        raise ValueError("missing native metric object")
    value = metric.get("value")
    if metric.get("state") not in {
        "returned_nonzero", "returned_zero_semantics_require_review"
    } or not isinstance(value, str) or not value.isascii() or not value.isdecimal():
        raise ValueError("missing/invalid native counter")
    n = int(value)
    if n > 2**64 - 1:
        raise ValueError("native u64 overflow")
    if (n == 0) != (metric["state"] == "returned_zero_semantics_require_review"):
        raise ValueError("counter availability contradicts value")
    return n


def characterize(evidence):
    if evidence["schema"] != "nepteer.w31a-fixture-investigation.v1":
        raise ValueError("unexpected investigation schema")
    summaries = {}
    for level, count in LEVELS.items():
        reports = [r for r in evidence["reports"] if r["fixture"] == level]
        if len(reports) != count:
            raise ValueError("preregistered sample count mismatch")
        cycles, times = [], []
        for r in reports:
            for name in ("cpu", "cycles"):
                if r["after_exit"][name] != r["limited_after_exit"][name]:
                    raise ValueError("retained handle retrieval inconsistent")
            c = r["after_exit"]
            n = counter(c["cycles"])
            if n == 0:
                raise ValueError("zero cycles insufficient for work screening")
            user, kernel, total = (counter(c["cpu"][k]) for k in ("user", "kernel", "total"))
            if user + kernel > 2**64 - 1 or user + kernel != total:
                raise ValueError("combined CPU inconsistent or overflowed")
            cycles.append(n)
            times.append(total)
        ordered = sorted(cycles)
        median = ordered[len(ordered) // 2]  # fixed odd counts, no float median
        summaries[level] = {
            "samples": count,
            "cycles_in_observation_order": [str(n) for n in cycles],
            "minimum_cycles": str(ordered[0]), "median_cycles": str(median),
            "maximum_cycles": str(ordered[-1]),
            "spread_over_median": str(Fraction(ordered[-1] - ordered[0], median)),
            "accounted_100ns_in_observation_order": [str(n) for n in times],
            "sum_accounted_100ns": str(sum(times)),
            "mean_accounted_100ns_rational": str(Fraction(sum(times), count)),
            "returned_zero_count": times.count(0),
        }
    levels = list(LEVELS)
    separation = {
        f"{low}_to_{high}": int(summaries[low]["maximum_cycles"]) < int(summaries[high]["minimum_cycles"])
        for low, high in zip(levels, levels[1:])
    }
    return {
        "schema": "nepteer.w31a1-cpu-characterization.v1",
        "revision": evidence["revision"], "target": evidence["target"],
        "levels": summaries, "strict_observed_separation": separation,
        "interpretation": "finite_descriptive_samples_no_unbiased_error_assumption",
        "cpu_time_effective_precision": "unestablished",
        "reference_budget": "blocked_no_justified_workload_allowance_or_variation_limit",
        "physical_readiness": "not_admitted",
        "physical_target_executed": False,
    }


if __name__ == "__main__":
    source = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("target/fixture-evidence.json")
    result = characterize(json.loads(source.read_text(encoding="utf-8-sig")))
    destination = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("target/cpu-characterization.json")
    destination.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result, indent=2))
