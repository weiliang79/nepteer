# W3.1A.2 — Standalone resource screening and harness completion

## 1. Scope and decision

The owner approved **Version 0.3** before W3.1B physical W2 resource screening.
This work implements its fixed-target standalone observer and prepares separately
authorized W3.1B. It does not reopen numerical policy, execute W2, perform physical
calibration/testing, close P08 or admit W4. Production and W1/W2 remain unchanged.

The approved policy screens **returned native accounted CPU time**, preserving
independent positive native cycles. It is a coarse standalone engineering screen,
**not a precise actual CPU-duration guarantee or universal upper bound**. Engineering
allowances need explicit owner review, not derivation from an OS accounting standard.
The approved 50 ms allowance is not adjusted to hosted or future physical results.

Implementation/readiness evidence is recorded below; exact-final source/tree/run and
downloaded artifact identities accompany delivery. No prior or checkpoint CI result
is substituted for final-commit validation. Physical commands remain unexecuted.

## 2. Independently verified starting provenance

| Item                               | Verified value                                                                                                                                                  |
| ---------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Initial worktree                   | Clean feat/w31a1-cpu-budget-harness-completion at 915cd4ed7f5d1790a9b2c3a8e3cc7114ba324477                                                                      |
| W3.1A.1 PR                         | [#41](https://github.com/weiliang79/nepteer/pull/41), merged 2026-12-07 05:17:02 UTC                                                                            |
| Actual merge / latest fetched main | 0b5c8c32ef67187cc0c67a948236c4af9080b0a4                                                                                                                        |
| Starting main tree                 | 9566f06c8eda3b9fef9163a6da2bfb8605b41c77                                                                                                                        |
| Reviewed feature / tree            | 915cd4ed7f5d1790a9b2c3a8e3cc7114ba324477 / identical tree                                                                                                       |
| Actual successful main-push CI     | [47755130440](https://github.com/weiliang79/nepteer/actions/runs/47755130440), exact merge SHA, push event, Windows application 27/27 recorded steps successful |
| Intervening main changes           | None: reviewed feature-to-starting-main tree diff empty                                                                                                         |
| Authorized branch                  | feat/w31a2-resource-screening-harness-completion, directly from verified origin/main                                                                            |

Git fetch, PR metadata, merge time, actual main-push run and job/step details were
independently checked. The earlier supplied feature CI 47747224712 is separate.
Root AGENTS is the only repository AGENTS file. Architecture, development, safety,
licensing, Windows testing, handoff, Step 6I/W1/W2/W3/W3.1A/W3.1A.1 records, W1/W2
report source, the investigation/native fixtures/analysis and CI were reviewed.
No unrelated edits, history rewriting, PR creation, merge or release is authorized.

## 3. Preserved historical evidence

The three original archives were downloaded read-only into OS temporary storage.
Sizes, SHA-256, member inventories and ZIP CRCs independently match:

| Archive                                                                                                         |  Bytes | SHA-256                                                          | Inventory                                                                |
| --------------------------------------------------------------------------------------------------------------- | -----: | ---------------------------------------------------------------- | ------------------------------------------------------------------------ |
| [W3.1A 16024318258](https://github.com/weiliang79/nepteer/actions/runs/47738556091/artifacts/16024318258)       |   3273 | 5ee7c1b8226d61b2fe9ec721da672c9404cbe6f2920dd5a6966135850ac633f1 | fixture-evidence.json, method-assessment.json, dependency-inventory.json |
| [W3.1A.1 16028347763](https://github.com/weiliang79/nepteer/actions/runs/47747224712/artifacts/16028347763)     |   4158 | 9bf683e193fa5665514a0967a79ab5e5fb0c00da10e049fff0db007c0eacea4c | Those three plus cpu-characterization.json                               |
| [Original W2 15995002687](https://github.com/weiliang79/nepteer/actions/runs/47667704344/artifacts/15995002687) | 228681 | a5889bd6535a7bbef95cdabdefa5c5699dcb9291415f3b8396df6ec71fc27447 | Original eight-member W2 distribution                                    |

Both investigations remain valid partial results under their original requirements.
Their decision records, schema, assessment scripts and observations remain unchanged.
Their historical blocked-readiness fields are not current W3.1A.2 dispositions.

[W3](w3-steam-deck-physical-acceptance.md) established ten native reports, 70 Current
capability observations, 40 successful acquisition families, no reported acquisition
errors, ordinary-user execution, Windows reference corroboration and fresh acquisition
after owner-attested resume. Eight direct invocations: minimum 13.0178 ms, maximum
23.0971 ms, mean 15.7726 ms. Separate failed/incomplete resource attempts at 104.7837
and 31.8095 ms are excluded from those eight. Unavailable memory is not zero; returned
zero CPU accounting is not zero CPU consumption. Original private W3 evidence is not
copied into this repository or republished.

Historical exact-final W3.1A.1 native cycles:

| Fixture | Samples |   Minimum |    Median |   Maximum |
| ------- | ------: | --------: | --------: | --------: |
| Minimal |       5 |  10431247 |  10829993 |  11719379 |
| 1M      |       3 |  12239364 |  12898229 |  13652883 |
| 20M     |       3 |  58779149 |  59679705 |  59736040 |
| 100M    |       3 | 253776651 | 254859440 | 255559588 |

Adjacent observed ranges are disjoint. Four minimal and all three 1M samples returned
zero CPU accounting despite positive cycles. These observations distinguish those
finite workloads; they establish neither precise sub-10-ms CPU duration, universal
accounting granularity, proportionality, target cycle thresholds nor cross-platform
cycle comparability. No new large CPU-method investigation is needed.

W3.1A.1 synchronized memory: touched WS 21250048 bytes, released WS 4476928, post-exit
current WS 32768, retained lifetime peak WS 21254144. Full and reduced-query handles
agreed. This reproduces W3.1A's retained-handle method; it is experimental support,
not a universal post-termination guarantee. New native regression results are separate.

## 4. Step 6I compatibility and supersession

Actual [Step 6I §19](step-6i-unified-hardware-provider-architecture.md#19-performance-and-resource-acceptance-framework)
requires measured resource evidence and reviewed numerical budgets for the applicable
scope. Its §21 W3/W4 prerequisites preserve physical resource validation before
production integration. It does not prescribe immutable 5/10 ms CPU thresholds,
a mandatory physical reference executable or a calibration stage. Version 0.3 supplies
the previously missing owner-reviewed **standalone** allowance without weakening
independent correctness, rights, trust, ownership or physical prerequisites.

The owner explicitly approves returned-accounting screening with its known precision
limitations and mandatory positive cycle evidence. This supersedes the **unapproved**
reference-relative allowance/variability/calibration proposal prospectively, not the
historical investigation or its evidence. No reference executable, calibration command,
workload-size mode, cycles-to-time conversion or numerical cycle ceiling is introduced.

Alternative C remains: independently owned measurement domains with unified
application-facing contracts, Rust authority, separate monitoring/control admission.
Standalone screening does not establish app idle/active, persistent-provider memory,
publication/IPC/UI, producer, combined-domain, gaming, battery or soak costs. Those
future production budgets and tests remain applicable. P08 requires W3.1C review of
actual separately authorized W3.1B evidence; W4 is still separately gated.

## 5. Exact owner-approved Version 0.3 policy

Policy: `nepteer.standalone-resource-screening.v0.3`.
Full distributable [policy](../../tools/system-snapshot-resource-harness/physical/POLICY-V0.3.md).

| Metric                    | Engineering target                 | Inclusive ceiling           | Classification      |
| ------------------------- | ---------------------------------- | --------------------------- | ------------------- |
| Invocation latency        | 50 ms = 50000000 ns                | 100 ms = 100000000 ns       | Mandatory           |
| Combined accounted CPU    | 25 ms = 250000 native 100 ns ticks | 50 ms = 500000 native ticks | Mandatory screening |
| Native CPU cycles         | Positive valid u64                 | No numerical ceiling        | Mandatory evidence  |
| Lifetime peak working set | 8 MiB = 8388608 bytes              | 16 MiB = 16777216 bytes     | Mandatory           |
| Peak commit charge        | 8 MiB = 8388608 bytes              | 16 MiB = 16777216 bytes     | Supplementary       |
| Remaining owned children  | 0                                  | 0                           | Mandatory           |
| Complete valid reports    | 100%                               | 100%                        | Mandatory           |

Engineering targets are desirable, not extra acceptance ceilings. Equal to a ceiling
passes that comparison. Every invocation is evaluated independently; averaging cannot
hide a violation. All five planned observations must be complete for an eligible
five-sample screen. Missing or interrupted samples stay incomplete.

The 50 ms allowance is 0.05 accounted logical-processor-seconds per invocation.
Hypothetically once per second that is 5% of one logical processor, or 0.625% across
eight. This arithmetic is not measured utilization, true duration, battery impact or
an approved production interval. The wider CPU screen tolerates observed coarse
accounting without establishing an accounting-error bound. Latency/memory retain the
small-process engineering envelope. Values were selected before W3.1B physical screening;
no retrospective tuning to pass is permitted.

## 6. CPU and supplementary disposition

| Accounted CPU                     | Native cycles    | Disposition                                |
| --------------------------------- | ---------------- | ------------------------------------------ |
| Valid nonzero within 500000 ticks | Valid positive   | Eligible CPU screen                        |
| Valid returned zero               | Valid positive   | Eligible, explicit precision qualification |
| Above 500000 ticks                | Valid positive   | Mandatory screening failure                |
| Unavailable/native error          | Any              | Incomplete required evidence               |
| Valid accounting                  | Zero/unavailable | Incomplete required evidence               |
| Invalid/inconsistent/overflow     | Any              | Invalid required evidence                  |

User and kernel values are retained separately; checked u64 addition yields total.
Nominal 100 ns representation does not imply 100 ns effective accuracy. Zero plus
positive cycles does not prove true CPU consumption below 50 ms. Positive cycles
establish observed activity, not a numerical upper work bound. No cycles-to-ms claim.

Identity, independent normal termination, successful external/reported W2 exit and
complete successful diagnostic output, valid monotonic latency, mandatory counters,
complete original output and confirmed owned-child cleanup are required. Current WS,
private commit, peak commit and descriptive summaries are supplementary. Their failure
or exceedance stays visible for owner review, never silently omitted or promoted into
a mandatory failure. Peak commit is not peak resident memory or physical pagefile use.

## 7. Immutable target

| Item                       | Required identity                                                                                  |
| -------------------------- | -------------------------------------------------------------------------------------------------- |
| Source / exact-final build | b41e1287a859bfdcb946138bba420d9232be05ca / run 47667704344                                         |
| Artifact                   | 15995002687; W2-system-snapshot-diagnostic-windows-x86_64-b41e1287a859bfdcb946138bba420d9232be05ca |
| Executable                 | nepteer-system-snapshot-diagnostic.exe                                                             |
| Executable size / SHA-256  | 439296 / d78c805a2073cfcdb7fab5da644ae0a902a838e217bcf256cfdb2ee8d3ad94a4                          |
| Target / actual PE         | x86_64-pc-windows-msvc / AMD64 0x8664                                                              |
| Manifest / argument        | asInvoker, uiAccess=false / internally fixed --snapshot                                            |

Downloaded executable hash/size/PE were independently checked without execution.
The archived manifest and imports remain available as historical static evidence.
No W2 source, tests, dependencies, lockfile, report schema, identity or executable is
modified or rebuilt. The W2 build job remains disabled. No actual W2 executable is
present in the new controlled launch tests or harness package.

## 8. Architecture, CLI and schema

Extend [the existing isolated workspace](../../tools/system-snapshot-resource-harness/Cargo.toml),
not the Tauri app or W2 workspace. Binary: nepteer-system-snapshot-resource-harness.exe.
The old native research integration file remains unchanged. New contract/native
modules preserve the established API/units/ABI approach; duplicating the small query
projection avoids altering the historical fixture schema or analysis. No monitoring
library, generic launcher or provider framework is introduced.

CLI: `--help`, `--version`, or
`measure <absolute-W2-executable-path> --evidence-dir <new-directory>`.
Help/version never launch; empty/invalid invocations return 64. Only measurement can
launch after fixed identity verification; no argument/hash/PID override, PATH search,
shell, download, network, elevation, repeat loop, installation or persistent worker.
Controlled identity/argument/fault substitution is private native test code. Release
CLI and executable-byte checks separately verify absence of the fixture seams.

Physical schema: `nepteer.system-snapshot-resource-harness.v1`, method
`win32_retained_process_handle.v1`, mode `fixed_w2_one_shot`, contract version 1.
See [complete measurement contract](../../tools/system-snapshot-resource-harness/physical/CONTRACT.md)
for field meanings, availability, exact units, timings, capture and exit codes.
Potentially large counters, bytes and durations are decimal strings. External u32 exit
codes/error codes remain small exact JSON integers. No JavaScript Number/double path.

`identity`, `launch`, `termination`, `external_exit`, `diagnostic`, `counters`, `capture`,
`cleanup` and `output_preservation` are independently represented. Native errors retain
immediate error codes and null values. Zero/invalid/error/overflow/not-attempted are
not fabricated measurements. Diagnostic success alone is insufficient. Harness exit
0 means complete raw mandatory evidence, **not budget acceptance or P08 closure**.
Exits 65 unsupported, 66 identity failure, 70 observation/report/mandatory metric
incomplete, 74 evidence IO failure; 64 invalid CLI. Output failures can leave partial
files and always prevent successful screening.

## 9. Native sources, rights and binding review

Primary Microsoft documentation and exact windows-sys 0.61.2 sources were inspected.
Documented API semantics are separate from hosted retained-handle experiments.

| Mechanism                                                                                                                                                                                                                                                                                     | Documented contract / implementation review                                                                                                                                                                       |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes)                                                                                                                                                                 | Process-wide user/kernel thread sums; FILETIME 100 ns units, query/limited-query rights. No effective short-duration accuracy bound. Both raw components and checked total retained.                              |
| [QueryProcessCycleTime](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryprocesscycletime)                                                                                                                                                           | Process-thread cycles including kernel/user; query/limited-query handle, u64 output, failed BOOL followed immediately by GetLastError.                                                                            |
| [Memory query](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo), [EX fields](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex)                                                                           | K32 entry, initialized EX structure/cb, query/limited-query rights on supported Windows. Retained post-exit availability remains experimental.                                                                    |
| [BCryptHash](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcrypthash)                                                                                                                                                                                                 | Windows 10+ CNG SHA-256 pseudo-handle, bounded verified-file input, 32-byte digest; no handwritten cryptography or owned provider/hash handle. NTSTATUS recorded directly on failure. Known-answer test uses abc. |
| [CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)                                                                                                                                                                                             | Read-only file access with FILE_SHARE_READ pins bytes against compatible sharing violations; directory handles deny delete sharing; RAII closes real handles.                                                     |
| [CreateProcessW](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw)                                                                                                                                                                   | Explicit absolute UTF-16 application name, fixed command line, STARTUPINFOEX, intended std handles; no initially suspended child. Creation returns owned process/thread handles.                                  |
| [Attribute initialization](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-initializeprocthreadattributelist), [handle list](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute) | Expected size-negotiation failure, aligned bounded storage, initialize once/delete once, one HANDLE_LIST of three real inheritable handles; bInheritHandles true.                                                 |
| [PeekNamedPipe](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-peeknamedpipe)                                                                                                                                                                               | Anonymous-pipe availability checked before sole-reader bounded ReadFile. Immediate errors/EOF distinguished; synchronous API limitations remain.                                                                  |
| [TerminateProcess](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-terminateprocess)                                                                                                                                                               | Asynchronous request only; wait on owned process handle separately confirms termination. Request failure and failed confirmation cannot mean cleaned up.                                                          |

Local path checks also follow [GetDriveTypeW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdrivetypew),
[handle-resolved final paths](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfinalpathnamebyhandlew)
and [reparse-point semantics](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-points).
They establish scoped rejection/pinning, not filesystem attestation.

Exact binding sources: [Threading](https://docs.rs/crate/windows-sys/0.61.2/source/src/Windows/Win32/System/Threading/mod.rs),
[WindowsProgramming](https://docs.rs/crate/windows-sys/0.61.2/source/src/Windows/Win32/System/WindowsProgramming/mod.rs),
[ProcessStatus](https://docs.rs/crate/windows-sys/0.61.2/source/src/Windows/Win32/System/ProcessStatus/mod.rs),
[Cryptography](https://docs.rs/crate/windows-sys/0.61.2/source/src/Windows/Win32/Security/Cryptography/mod.rs),
[FileSystem](https://docs.rs/crate/windows-sys/0.61.2/source/src/Windows/Win32/Storage/FileSystem/mod.rs).
Local pinned source definitions were checked against call signatures and constants.
Native assertions retain FILETIME size 8, EX size 80, peak WS offset 8 and PrivateUsage 72. Process creation's full handle is reduced immediately to limited-query,
synchronize and terminate rights; initial handle closed. Duplication failure retains
original ownership, terminates exceptionally and preserves output/evidence. No
VM-read, debugger privilege, unrelated inspection or process enumeration is required.

## 10. Hash-to-launch protection and residual assumptions

Absolute fixed-local-drive input only. UNC/device/relative/ADS/parent-traversal
forms are rejected before filesystem traversal. GetDriveTypeW rejects nonfixed drives.
Open each directory component root-first with OPEN_REPARSE_POINT; reject reparse
attributes and deny write/delete sharing. Open the final regular nonreparse file
with read access and FILE_SHARE_READ. Canonicalize only after pinning all components,
then compare the handle-resolved normalized final path, size/SHA-256/AMD64 header.
Keep all file/parent handles through launch, observation and cleanup, not inherited.
Paths with spaces/non-ASCII and hard-link write rejection are tested. No shell.

Self-review identified that canonicalizing before rejecting a UNC/reparse path could
traverse remote storage. The final implementation instead rejects those forms first
and walks without following reparse points. Reparse refusal is tested through a
private attribute-fault seam; no privilege-requiring symlink/security setup is induced.
This scoped refusal is preferable to claiming arbitrary reparse traversal safety.
This is proportionate pinning, **not an atomic hash-to-execution transaction**.
Canonicalization/opening, reparse behavior, hard links, filesystem implementation,
parent-directory access and trusted operator/OS assumptions remain relevant. Denied
write/delete sharing protects the opened file's compatible file operations, including
hard-link access; component refusal, parent locks and final-path comparison reduce path-replacement risk.
Use a trusted private local directory, no adversarial concurrent filesystem writers or
privileged attackers. OS loader/DLL trust is inherited, not independently attested.
No claim covers kernel compromise or every filesystem's behavior. Rejection never
launches. Runtime protection must also be reviewed physically in W3.1B.

## 11. Restricted inheritance and bounded output

Only NUL stdin/read, stdout/write and stderr/write appear in the handle allowlist.
Parent pipe reads are explicitly noninheritable; attribute storage lives through
creation and is deleted after it. Thread/process/std/file/parent handles have unique
RAII owners. Repeated partial setup checks native handle counts; successful-child evidence-write failures preserve target success separately. A controlled unrelated inheritable file sentinel checks exclusion; mere
redirection is not claimed as proof. Partial setup/fault seams test resource release.

Stdout 8 MiB, stderr 64 KiB, total reserved payload 8454144 bytes; two streams share
bounded 8192-byte pump stack storage per call. Allocation is fallible. W2 native
topology input is bounded at 1 MiB; LCD's one-group/eight-logical output is far smaller
than the stdout cap. Very large other-device outputs may fail closed. JSON parse
allocation is additionally bounded by capture size/default recursion limit, not
included in the payload figure. The harness does not promise constant total memory.

Pump one available chunk from each stream, checking signal/deadline between rounds.
Continue immediately while data is available; wait only when quiet. Caps preserve
exact prefixes, record truncation and terminate a still-running child. Exact cap
without extra bytes is not truncation. Post-termination drain requires both EOFs,
error-free, untruncated output within its separate deadline. No drain worker/thread.
Raw bytes are preserved independent of UTF-8/JSON/report validity or external exit.

## 12. W2 validation and evidence files

Inspect actual W2 report source rather than inventing field locations: schema,
revision, target, request.source WindowsDiagnosticV1/1/1, sequence 1, source/request
consistency, overall Success/reported exit 0 and external exit 0, ordered four successful
family outcomes, exact seven capability IDs/units, Current non-null observations,
latest error null, bounded monotonic envelope times and owner-closed cleanup. W1
remains authoritative for arithmetic/topology semantics; the observer is no second
provider. Synthetic W2-shaped fixtures are labeled and cannot supply physical identity.

The CLI creates a new evidence directory before launch. resource.json, w2-stdout.bin,
w2-stderr.bin use create_new, no silent overwrite. Original stdout/stderr bytes are
written without reconstruction, including invalid bytes and failed executions.
Write/flush failures stay separate from successful target completion; exit 74 is
authoritative when JSON itself cannot be preserved. No power-loss durability claim.
Operator context/exit/start/end and manual observations remain independent files.

## 13. Timing, timeout and exceptional ownership

Mandatory invocation latency starts immediately before CreateProcessW and ends on the
first observation of its termination signal, including creation/execution/observer
overhead. Hash/setup/parsing precede it; drain/counter-query/serialization follow it.
Additional offsets describe creation return, final query, drain, verification and
cleanup. Instant is monotonic; ns storage does not imply ns accuracy. Latency is not
CPU consumption. Crossing 100 ms yields a later screening failure, not forced timeout.

A separate conservative 10-second observation deadline serves only exceptional small
fixed-target execution. On timeout/wait/capture/setup failure after launch, terminate
only the retained owned child, observe up to five seconds, preserve errors/output/raw
counters where valid, and distinguish forced-confirmed from unconfirmed. Drain has a
one-second deadline. Forced exit can never pass. No unrelated PID is selected/killed.
The fixed W2 source starts no descendants; no generic process-tree monitor is needed.
Drop is a panic/early-error cleanup backstop. Native synchronous calls/filesystem and
exceptional cleanup have **no guaranteed hard total deadline**. Failed confirmation
remains incomplete/pending, not zero remaining children or successful cleanup. W3.1B
must stop on it; simulated confirmation failure tests must not leave a real fixture
running. No suspended-child setup is used.

## 14. Deterministic policy evaluation

[Separate read-only evaluator](../../tools/system-snapshot-resource-harness/evaluate_resource.py)
uses Python exact integers, validates version/identity/contract, mandatory outcome and
availability, checked u64 CPU total, positive cycles/peak WS, exact units and inclusive
limits. Engineering target booleans differ from mandatory failures. Supplementary
unavailability/exceedance remains visible. Exactly five reports are required, each
independently eligible. Raw input is unchanged; outliers remain in observation order.
No thresholds derive from results; no P08 or unconditional physical acceptance claim.
Python is optional on a review machine, not a harness runtime/installation requirement.

Boundary tests cover latency below/at/above target and 100000000 ns; CPU zero/positive,
250000/500000/above, missing/error/overflow/inconsistency, positive CPU with zero/missing
cycles; resident peak zero/missing/error, 8388608/16777216/above; supplementary commit
unavailable/exceeded; identity/exit/report/partial-capability/capture/cleanup failures;
five passes, one violation, incomplete/missing sample, preserved outlier and wrong policy.

## 15. Controlled native validation and corrections

Portable new execution: four Rust contract/arithmetic tests and one CLI integration
test pass locally; 13 Python unittest methods pass (five historical characterization,
eight Version 0.3 methods with exact boundary subcases). Native Windows code is excluded
on this Mac. Local cross-target check cannot run because Windows std is not installed;
it is not reported as a native pass. Windows CI is required before distribution.

The new production-shaped observer suite uses the same verifier/creation/accounting/
capture/ownership path, substituting only fixed test identities privately. Nineteen
sequential controlled modes: valid twice, nonzero, empty, malformed, invalid encoding,
schema, revision, target, capability, exit mismatch, partial, both streams, >read-buffer,
exact cap, over stdout cap, over stderr cap, touched/released 16 MiB, stalled child.
Four additional launched fault cases cover after-launch, drain error, post-exit query
error and unconfirmed cleanup; after-attribute setup failure launches none. Total
planned observer children 23. Historical 19-child accounting experiment plus one
stalled-handshake cleanup rerun separately, without altering the research schema.
No hosted fixture is required to meet W2's resource ceilings: their work differs.

The inherited test file/CPU characterization/assessment behavior remain unchanged.
Original historical method CI retains its arithmetic/native tests and skips only the
new physical-shaped native test, so it does not require the new binary fixture. The new job compiles its standalone
synthetic fixture explicitly; Cargo/packaging never distributes that fixture.

Exploratory failures are retained as failures:

- [47770437762](https://github.com/weiliang79/nepteer/actions/runs/47770437762), source 0424b34: Windows Clippy rejected unnecessary mutable SECURITY_ATTRIBUTES reference. Corrected to the official const pointer; no tests ran in the harness job.
- [47770960901](https://github.com/weiliang79/nepteer/actions/runs/47770960901), source 62ed2d6: exact-cap fixture captured 6331626 of 8388608 bytes before 10-second timeout. Waiting after every successful read throttled drainage. Corrected to wait only on quiet pipes; caps/deadlines unchanged. This was a real output-throughput defect, not a budget failure. Subsequent fixture observations/raw output are saved before assertions for failure evidence.

Native checkpoint [47774449023](https://github.com/weiliang79/nepteer/actions/runs/47774449023)
at 86ebf725296f297e1ea3fb3ad07defcbecfb70f2 passed five library tests, one CLI test,
three historical native parent tests (one ignored child entry), and 13 Python methods.
All 23 observer children and 20 historical children completed controlled validation.
The downloaded controlled archive 16039851747 is 40748 bytes, SHA-256
9560d364773bf4fd842e770d8b5165945d04683877a1115492ace331219994ee, CRC successful,
23 reports plus 38 original mode stdout/stderr binary files and historical JSON.
This is checkpoint evidence, not a substituted final artifact.

Two valid minimal shaped fixtures returned zero user/kernel/total accounting with
11029627 and 7659498 positive cycles. The memory child retained 20131840 bytes peak WS
after releasing 16 MiB. Historical synchronized regression recorded touched 21262336,
released 4485120, post-exit current 32768 and lifetime peak 21262336 bytes; full/reduced
handles agreed. These are hosted observations, not physical W2 results or budgets.

Additional checkpoint [47773560980](https://github.com/weiliang79/nepteer/actions/runs/47773560980)
failed a newly added immediate handle-count assertion before evidence saving. The
following run explicitly recorded first-use 106→109 handles, then **109→109 across
every remaining normal/error/output/timeout mode**, with repeated partial-attribute
setup showing no growth. The one-time three-handle delta is retained as an observation;
its precise OS/runtime attribution is not established. It is not silently discarded
or claimed as proof of arbitrary process-wide leak freedom. Unique observer RAII
ownership and stable subsequent counts establish the scoped repeated ownership check;
these handles die with the standalone harness process. The final exact-cap fixture
uses valid JSON plus whitespace, and requires complete valid evidence at the cap.

Final native results and artifact verification are independently observed on the
final commit and recorded with delivery, never inferred from compilation alone.

## 16. Dependencies, distribution and security

Cargo.lock remains byte-identical: 13 external identities/checksums, all previously
reviewed/reused from W2. serde_json 1.0.154 and windows-sys 0.61.2 move from dev-only
to standalone dependencies. No new package/version/checksum. Added Windows binding
features: Security, Security_Cryptography, Storage_FileSystem, System_IO, using existing
Foundation/Threading/WindowsProgramming/ProcessStatus/Memory/Pipes. No monitoring
runtime or algorithm implementation. Exact resolved package/checksum and license
inventories accompany the archive. Source historical notices remain byte-identical;
packaged notices add a current distribution preface and retain all original texts.

Runtime/build inventory includes itoa 1.0.19, memchr 2.8.3, proc-macro2 1.0.107, quote
1.0.47, serde/serde_core/serde_derive 1.0.229, serde_json 1.0.154, syn 3.0.10,
unicode-ident 1.0.27, windows-link 0.2.1, windows-sys 0.61.2, zmij 1.0.23. Terms are
MIT/Apache alternatives, memchr Unlicense OR MIT, unicode-ident additional Unicode-3.0,
and zmij MIT. Inventory includes build-time closure, not a claim every package links
into release. License texts retained. See [project ledger](../LICENSES.md); no blanket
legal/backend clearance or agreement acceptance.

Static CRT RUSTFLAGS are scoped only to the new CI job (W2's existing setting unchanged).
The executable relies on OS DLLs; actual imports and embedded manifest are verified.
No CRT installer, helper/service/driver or extra monitoring component is packaged.
Ordinary user, asInvoker/uiAccess=false; no privilege/security/power/affinity/timer
change, injection, debugger, arbitrary inspection or independent hardware acquisition.
Physical ordinary-user eligibility remains W3.1B evidence, not a hosted-CI inference.

ADLX consumer/runtime rights, PawnIO provenance/client trust/protection, PresentMon
G13 continuity, thermal/cooling fan ownership/restoration, APU/GPU control and all
privileged-operation gates remain independent. All battery/controller/QAM/lifecycle
contracts and v0.5.0-alpha.2 remain unchanged.

## 17. CI and artifact admission

Existing Desktop CI application job, triggers/permissions/concurrency/normal artifacts
and W2 opt-in job remain unchanged. New disabled-by-default build_resource_harness
input/job is restricted to workflow_dispatch plus main/exact W3.1A.2 branch. No actual
W2 artifact is fetched or executed by CI. Locked fetch precedes offline inventory.
The new job runs format/Clippy, synthetic target compile, deterministic/native tests,
historical regression assessment, exact policy tests, release compile, PE/actual
manifest/import/notice/identity inspection and separate package upload. Controlled
evidence is uploaded separately, including original fixture output; no fixture binary.

Expected physical archive has exactly 13 flat files: harness exe, README.txt,
CONTRACT.md, POLICY-V0.3.md, W31B-PROCEDURE.md, evaluate_resource.py,
THIRD-PARTY-NOTICES.txt, LICENSE-STATUS.md, harness.manifest, imports.txt,
dependency-inventory.json, dependency-checksums.json, artifact-identity.json.
No W2, reference, calibration or fixture executable, private W3 data or extra runtime.
The verifier checks exact inventory, actual AMD64 and extracted asInvoker/uiAccess=false,
required imports, OS DLL allowlist, release nonlaunching CLI/identity rejection and
fixture-seam exclusion. Independent download must verify ZIP/exe hashes/sizes/CRC,
paths, PE resource and actual entries. Normal app artifact paths are untouched and
its downloaded inventory must independently exclude all standalone tools.

Final source SHA/tree, run/job results, artifact ID/name, ZIP/exe identities, DLLs and
archive inventory are delivery facts supplied after the immutable commit exists.
Checkpoint evidence cannot admit a subsequently changed executable. No release/PR is
created. Optional hosted macOS/HWiNFO and manual QAM/native macOS packaging are outside
scope/not run. No physical execution, original W2 rebuild or later admission occurs.

## 18. Regression and preservation

Actual local application executions pass: format:check, typecheck, lint, 199 frontend
tests, rust:check, 150 Rust tests (two exporters intentionally ignored), rust:lint,
bindings:check, both license inventories (10 JS groups / 459 Rust entries), false/true/
restored-false web builds with both QAM output verifiers. Normal output is restored.
Standalone formatting/portable tests/Clippy and Python tests are separately identified.
The protected-blob audit verifies all **174 of 185 baseline files outside authorized
existing-file edits**, including 29 historical decisions, six W1 files, 13 original
W2 files, 88 production source/configuration files, three screenshots and three other
workflows. All 202 local Markdown paths/anchors across eleven delivery documents
resolve. Guidance policy prefixes and historical body/suffixes remain byte-identical;
only the old current heading is explicitly reclassified historical. Final workflow
review and git diff --check accompany delivery after final edits.

Protected comparison includes every historical decision, W1 module/tests, original W2
workspace including manifest/notices/lockfile, production Rust/frontend/bindings/
dependencies/manifests, screenshots/icons and unrelated workflows. Intentional isolated
workspace/CI/current-status edits are excluded from blanket preservation claims.
Current guidance changes are confined to a new status section; historical sections and
old current text remain as historical W3.1A.1 scope. No historical decision is rewritten.

## 19. Proposed W3.1B and W3.1C handoff

The [complete operator-readable W3.1B procedure](../../tools/system-snapshot-resource-harness/physical/W31B-PROCEDURE.md)
is part of the standalone artifact. It contains ordinary PowerShell 5.1 path/hash/
environment/evidence commands, the immutable W2 identity, exactly five independently
entered fixed measurement commands with distinct directories/context files, approximately
ten-second ordinary desktop separation, per-sample checks, stop conditions, cleanup,
privacy/archive/hash commands and independent-review handoff. Insert the exact reviewed
harness delivery identities before authorizing execution; never substitute a later build.
No reference calibration, automatic loop/retry, game/battery/resume/pressure preparation.

Stop after mismatch/context/security/launch/acquisition/required-evidence/output/
timeout/forced-exit/cleanup/mandatory-budget/responsiveness failure; retain all evidence
and interrupted samples. Supplementary anomalies stay visible for review. No favorable
replacement samples. Raw physical evidence stays private, not automatically committed.

W3.1C must independently review exact harness/W2 identity, policy approval chronology,
ordinary-user LCD/Windows context, every planned and actual sample, original reports,
all user/kernel/total/cycles/latency/peak resident/supplementary committed counters,
errors/availability, external/report exits, output/cleanup, responsiveness, outliers,
deviations and privacy. Distinguish passing coarse standalone screening from unknown
precise actual CPU duration and persistent/combined production overhead. That review
alone determines actual P08 disposition. Full W3 and W4 remain gated.

## 20. Disposition and next action

Physical harness implementation and controlled validation are complete within the
stated scope; readiness for PR review additionally requires successful exact-final CI
and independent packaged-byte inspection recorded with delivery. No incomplete launcher is admitted
by this record's existence. Material OS/filesystem/precision/cleanup limitations remain
explicit even if all controlled tests pass. No P08/physical/production acceptance claim.

Exactly one recommended next action after successful final delivery: **Review the
W3.1A.2 implementation, policy interpretation, artifact and procedure through a PR;
after merge and actual main CI verification, separately authorize W3.1B's five finite
physical observations.** No PR/merge or physical execution happens automatically.
