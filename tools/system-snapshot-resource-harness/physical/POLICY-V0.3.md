# Standalone resource screening policy — Version 0.3

Owner approved before W3.1A.2 physical resource observations, December 7, 2026.
Policy identifier: `nepteer.standalone-resource-screening.v0.3`.
This is a coarse standalone screen, not a precise actual CPU-duration guarantee.

| Metric                      | Engineering target          | Inclusive acceptance ceiling | Classification      |
| --------------------------- | --------------------------- | ---------------------------- | ------------------- |
| Invocation latency          | 50,000,000 ns               | 100,000,000 ns               | Mandatory           |
| User + kernel accounted CPU | 250,000 native 100 ns ticks | 500,000 native 100 ns ticks  | Mandatory screening |
| Native process cycles       | Valid positive u64          | No numerical ceiling         | Mandatory evidence  |
| Lifetime peak working set   | 8,388,608 bytes             | 16,777,216 bytes             | Mandatory           |
| Peak commit charge          | 8,388,608 bytes             | 16,777,216 bytes             | Supplementary       |
| Remaining owned children    | 0                           | 0                            | Mandatory           |
| Complete valid reports      | 100%                        | 100%                         | Mandatory           |

Targets are desirable, not extra acceptance ceilings. Compare every invocation;
never average away a violation. Preserve all five planned observations and outliers.
A missing planned observation prevents a complete passing five-sample screen.

Preserve raw user and kernel accounting separately; checked u64 addition gives
total. Native accounting unavailable/error, inconsistency or overflow is incomplete
or invalid required evidence. A valid returned zero with positive native cycles is
eligible with explicit accounting-precision qualification. It never proves zero
CPU consumption or true CPU consumption below 50 ms. Zero/missing cycles cannot
satisfy required execution evidence. Never convert cycles to time.

The 50 ms allowance equals 0.05 accounted logical-processor-seconds per invocation.
Hypothetically once per second this is 5% of one logical processor, or 0.625%
normalized across eight. This arithmetic is not measured utilization, battery
impact, a true duration bound or an approved production interval. The wider
allowance tolerates coarse returned accounting, without quantifying its error.
Latency and memory retain a small-process envelope. No retrospective tuning.

Identity, successful complete W2 acquisition, external/reported exit agreement,
normal independent external termination, complete mandatory metrics and original
output preservation, and confirmed owned-child cleanup are mandatory. Current
working set, private commit and peak commit are supplementary; their failures or
exceedances remain visible for owner review. Peak commit is not resident memory.

No CPU reference executable, reference-relative cycle ceiling or calibration stage
is required. Those earlier unapproved proposals are superseded; historical evidence
and decisions remain unchanged. This does not waive Step 6I rights, trust,
correctness, lifecycle or production resource requirements. It establishes no true
CPU accuracy, worst-case execution, persistent memory stability, combined-domain,
IPC/renderer, refresh-cadence, battery or gaming cost. W3.1C independently decides
P08 after separately authorized W3.1B; this policy and evaluator cannot close it.
