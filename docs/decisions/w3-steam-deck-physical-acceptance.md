# W3 — Steam Deck Physical Acceptance Documentation and Qualified Closure (P2)

## 1. Decision and scope

**Qualified evidence closure; documentation work package complete subject to review. Full physical acceptance and W4 readiness remain incomplete because P08 resource evidence is incomplete.** Ten requirements are established within their observed scopes; P07 establishes only successful-path visibility with physical faults not observed; P08 is partially established. This record does not waive the measured-budget prerequisite in [Step 6I §21](step-6i-unified-hardware-provider-architecture.md#21-prioritized-independently-authorized-roadmap).

The owner performed physical testing on December 7, 2026, UTC+08:00. This session independently inspects existing evidence, calculates results and documents acceptance. It performs no live acquisition, additional physical test, production integration or diagnostic rebuild. No implementation defect is identified in the supplied outputs; unavailable external resource statistics are an evidence limitation, not a demonstrated native defect.

The only assessed capabilities are MEM01–MEM05, CPU03 and SYS01. [Step 6I Alternative C](step-6i-unified-hardware-provider-architecture.md), [W1](w1-system-snapshot-contracts.md) and [W2](w2-native-system-snapshot-diagnostic.md) remain authoritative: independently owned domains, Rust-owned validity/source/state/publication, separate monitoring/control authority. Diagnostic evidence never automatically admits a production provider. All seven capabilities remain unavailable in production.

## 2. Independently verified repository and CI provenance

The initial worktree was clean on `feat/native-system-snapshot-diagnostic`, HEAD `b41e1287a859bfdcb946138bba420d9232be05ca`. Root AGENTS is the sole tracked AGENTS file; current guidance/handoff, architecture, development, safety, testing, licensing, W1 modules, W2 implementation/README/distribution and workflows were inspected. Fetch refreshed the previously stale origin/main reference before branching.

| Item                                         | Verified identity / result                                                                                                                                                   |
| -------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| W2 PR                                        | [#38](https://github.com/weiliang79/nepteer/pull/38), merged December 6, 2026 at 16:00:37 UTC                                                                                |
| Reviewed W2 feature head                     | `b41e1287a859bfdcb946138bba420d9232be05ca`                                                                                                                                   |
| W2 squash / starting latest main             | `9665807c72afee900048814da0e68bdaa90bc6ab`                                                                                                                                   |
| Reviewed head, squash and starting main tree | `b262290d33228c2b5edd352a932d08c000137657`                                                                                                                                   |
| Actual post-merge main push CI               | [47670369046](https://github.com/weiliang79/nepteer/actions/runs/47670369046), success; `validate (windows-latest)` 27/27 recorded steps successful; optional W2 job skipped |
| Reviewed feature CI                          | [47667704344](https://github.com/weiliang79/nepteer/actions/runs/47667704344), successful workflow_dispatch associated with reviewed feature SHA                             |
| Intervening main changes                     | None; starting origin/main is the W2 squash, and feature/squash tree diff is empty                                                                                           |
| W3 branch                                    | `docs/w3-steam-deck-physical-acceptance`, created directly from verified origin/main                                                                                         |

Git tree equality independently establishes delivery equivalence despite squash commit identity differences. Main CI is distinct from the earlier feature diagnostic build. Final W3 commit, tree, exact-ref CI and remote equality are delivery evidence reported separately; this source record cannot embed its own final commit identity.

## 3. Reviewed diagnostic artifact and chain of evidence

| Item                      | Identity                                                                                            |
| ------------------------- | --------------------------------------------------------------------------------------------------- |
| Actions artifact          | [15995002687](https://github.com/weiliang79/nepteer/actions/runs/47667704344/artifacts/15995002687) |
| Artifact name             | `W2-system-snapshot-diagnostic-windows-x86_64-b41e1287a859bfdcb946138bba420d9232be05ca`             |
| Build revision / run      | Reviewed feature SHA above / `47667704344`                                                          |
| Target                    | `x86_64-pc-windows-msvc`                                                                            |
| ZIP size / SHA-256        | 228681 bytes / `a5889bd6535a7bbef95cdabdefa5c5699dcb9291415f3b8396df6ec71fc27447`                   |
| Executable                | `nepteer-system-snapshot-diagnostic.exe`                                                            |
| Executable size / SHA-256 | 439296 bytes / `d78c805a2073cfcdb7fab5da644ae0a902a838e217bcf256cfdb2ee8d3ad94a4`                   |
| Manifest                  | `asInvoker`, `uiAccess=false`                                                                       |

GitHub artifact metadata independently confirms ID/name/run/head SHA/size/digest, not expired, created `2026-12-06T15:35:14Z`, expiry `2027-03-06T15:34:03Z`. The original artifact was downloaded into an isolated OS temporary file. Its actual ZIP and executable bytes were rehashed in this session and match the table. ZIP CRC and eight-member inventory passed: executable, `artifact-identity.json`, `diagnostic.manifest`, `imports.txt`, `dependency-inventory.json`, `README.txt`, `THIRD-PARTY-NOTICES.txt`, `LICENSE-STATUS.md`. Nothing was executed or installed.

Read-only PE inspection confirms AMD64 machine `0x8664`; this session also traversed the actual PE RT_MANIFEST resource, extracted its 358-byte XML payload in memory and verified `asInvoker` / `uiAccess=false`, matching the supplied extracted manifest and artifact identity. W2's Windows verifier/CI provides prior full resource extraction and import inspection evidence; this session also reads its imports report, including all four acquisition APIs and only kernel32, psapi, ntdll and api-ms-win-core-synch-l1-2-0 DLLs. This is static provenance, not proof of every runtime behavior. The superseded intermediate artifact is excluded.

`01-environment.json` records the physical-test executable hash/size and exact artifact/run/revision; `02-diagnostic-version.json` reports diagnostic 0.1.0 at that revision, help/version exit 0. All ten raw reports embed that revision/target/source. These agree with the downloaded artifact and PR delivery. **The actual executable bytes from the Steam Deck are absent from the physical evidence ZIP and were not independently rehashed here.** The connection to physical execution relies on the recorded test hash and owner-supplied records, not remote attestation. Downloading identical GitHub bytes does not remove that qualification.

## 4. Immutable originals and retention

All three originals were read from the owner's Downloads directory without modification. The archive has **43 entries, all 43 regular files**, no directory entries, duplicate/unsafe paths or symlinks; CRC validation passed. The earlier conversational count of 41 is superseded by this direct inventory. No size/hash/count discrepancy was found.

| Original filename                | Bytes | Directly calculated SHA-256                                        |
| -------------------------------- | ----: | ------------------------------------------------------------------ |
| `W3-Results-20261207-002234.zip` | 21857 | `65d62d50c8a6c45514d0dbbb9d694aa8396d5b9f964126f07b7965fafa76521f` |
| `05-task-manager-memory.webp`    | 24300 | `3178b4508d1e171cae46b1c4080309dfd380f63d22a17808ad428e0a8eb8e9b0` |
| `06-task-manager-cpu.webp`       | 37006 | `0d87ffe4408660c0c61a85b2b8cd7d2f6bd4c71c3381f424f94a41e15c19cfed` |

Both separate screenshots were actually opened and visually inspected; neither is inside the ZIP. All evidence was accessible and parseable. Originals, executables, extracted data and temporary verification tooling are excluded from Git. The owner must retain the byte-identical ZIP and both screenshots together in a private durable evidence store with these hashes, plus the exact W2 distribution/notices; Downloads alone is not an archival retention policy. Access must be arranged privately for future reviewers. This ledger supports audit but cannot replace the original bytes or authorize public publication.

## 5. Environment, procedure and deviations

`01-environment.json` records Microsoft Windows 11 Pro, version `10.0.26300`, build `26300`, architecture `64-bit`, PowerShell `5.1.26100.9818`, Elevated `false`, and environment timestamp `2026-12-07T00:23:38.8444061+08:00`. DeviceModel is manually supplied Steam Deck LCD. Version/provenance agrees with §3. `23-manual-observations.txt` corroborates model/OS/build/architecture/elevation and attests plugged-in power, Nepteer not running, no other monitoring software, no UAC/security warning/block, responsive desktop and no visible freeze/unusual delay. These contextual and subjective statements are **owner attestations**, not independently instrumented facts. Task Manager was deliberately used as the Windows reference; “no other monitoring software” is interpreted in that context.

Successful non-elevated execution is established for this recorded context, not every account, policy, protection configuration or Windows/Deck variant. No serial inventory or security change was needed or performed by this review.

The recorded procedure consists of baseline; Task Manager screenshots then comparison snapshot; three finite manual repeats; initial external resource measurement and one retry; before-sleep, after-resume and resume-repeat snapshots; final process check. All acquisitions were separate standalone processes. No sustained polling/stress/game benchmark occurred. Phase C interactive command-entry errors and corrected evidence-saving commands are explicitly owner-reported; no transcript or exact commands are supplied, so their full reconstruction is unavailable. The manual file's additional-observations/deviations fields remain blank, not affirmative proof of no further deviation. The initial resource method failed to collect usable statistics; the retry recovered exit code but still not memory. These deviations are retained rather than concealed.

## 6. Independent validation methodology and totals

A temporary standard-library Python verifier read every archive member directly, checked CRC/path/type/size/uniqueness, decoded BOMs, parsed all JSON and inspected remaining text. No archive member was executed and no physical archive extraction was necessary. Decimal strings were checked as unsigned u64 and converted to arbitrary-precision integers. Contract arithmetic used integer subtraction/multiplication/floor division only. Decimal arithmetic handled timing summaries and exact seven-digit wall timestamps; GiB conversions are presentation only, using 2^30 bytes.

The verifier checked schema, revision/target, request/source, exact capability set/units, independent family statuses/errors, all views/observations/latest attempts, attribution/age, monotonic timing, cleanup and four explicit limitations in each report. It recomputed raw results before comparing generated summaries `04`, `08`, `12`, `13`, `21`, `24`; inspected environment/version/CIM/resource/final cleanup/manual records; and checked all ten stderr members. The temporary script is not a new dependency or repository feature. Reproduction requires the retained originals: read ZIP members, decode UTF-16LE on FF FE or UTF-8 with optional EF BB BF, parse integers exactly, apply the formulas and table comparisons below, and recalculate SHA-256 over original bytes.

| Independent check                                                                   | Newly observed result                                                                                 |
| ----------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| Raw native reports                                                                  | 10/10 Success, report exit code 0                                                                     |
| Capability views                                                                    | 70/70 Current, valid observations, latest semantic error null                                         |
| Acquisition families                                                                | 40/40 `acquired_semantics_in_measurements`, native error null                                         |
| Physical bounds, used arithmetic, integer utilization, same-acquisition attribution | 10/10 each                                                                                            |
| Commit pair exact representation/range and contract semantics                       | 10/10; native page inputs are not serialized, so original page multiplication is W1/W2 evidence       |
| Complete normalized topology validation/equality                                    | 10/10                                                                                                 |
| Uptime                                                                              | 10 exact values, nine strictly increasing adjacent differences in procedure order                     |
| Reported cleanup                                                                    | 10/10 `all_adapters_returned_buffers_released_owner_closed`                                           |
| External cleanup checks                                                             | Eight direct metadata + two resource metrics + one final check: all 11 report zero matching processes |
| Native / semantic failures                                                          | 0 reported / 0 reported; physical failure scenarios not observed                                      |
| Unexpected stderr                                                                   | 0; nine empty, retry is UTF-8 BOM plus CRLF only                                                      |

Eight direct raw reports are UTF-16LE BOM, initial resource JSON is UTF-8/ASCII, retry JSON is UTF-8 BOM; ancillary JSON is UTF-8 BOM. These PowerShell 5.1 encoding differences are not diagnostic failures. Each request has WindowsDiagnosticV1 identity/generation/sequence `1/1/1`, started `0`. These restart for each process; they are not a persistent machine identity or global sequence. Every view uses the matching request and family observed/completed times. MEM01–04 have one physical-family attribution; no values were assembled across runs.

All family start/observation/completion, report publication/completion and view ages are zero milliseconds in all ten reports. The implementation's `MonotonicClock` uses `Instant::elapsed().as_millis()`, truncating to integer milliseconds from a diagnostic-local origin. Equal zeros are internally consistent at that resolution; they are not zero acquisition cost, a physical timestamp or exact source freshness. Sequential families are not atomic. The immutable limitation strings remain `sequential_families_not_atomic`, `retrieval_age_not_physical_source_age`, `W3_target_measurements_privileges_and_cost_unverified`, `W4_production_admission_not_authorized`. The W3 string is historical build text; this record supplies qualified later evidence without changing schema or binary.

## 7. Exact native memory, commit and uptime ledger

Every report has total OS-visible physical memory **15944105984 bytes** (14.849 GiB rounded) and commit limit **21849686016 bytes** (20.349 GiB rounded). Total is positive; available is within [0,total]. For every row, `used = total − available` and `MEM04 = floor(used × 10000 / total)` pass exact integer checks. Utilization below is in hundredths of a percentage point.

| Raw report                        | Available bytes | Used bytes | MEM04 | Commit charge bytes | Uptime ms |
| --------------------------------- | --------------: | ---------: | ----: | ------------------: | --------: |
| `03-baseline.json`                |      8601165824 | 7342940160 |  4605 |          6727979008 |   2857843 |
| `07-task-manager-comparison.json` |      8466223104 | 7477882880 |  4690 |          6950731776 |   3244171 |
| `10-repeat-1.json`                |      8530325504 | 7413780480 |  4649 |          6864498688 |   3595375 |
| `11-repeat-2.json`                |      8536322048 | 7407783936 |  4646 |          6801485824 |   3609578 |
| `12-repeat-3.json`                |      8536739840 | 7407366144 |  4645 |          6872608768 |   3623093 |
| `14-resource.json`                |      8216563712 | 7727542272 |  4846 |          7220531200 |   3989015 |
| `14-resource-retry.json`          |      8142483456 | 7801622528 |  4893 |          7193649152 |   4204687 |
| `16-before-sleep.json`            |      8485806080 | 7458299904 |  4677 |          6900969472 |   4346687 |
| `19-after-resume.json`            |      8209387520 | 7734718464 |  4851 |          7173562368 |   4473500 |
| `20-resume-repeat.json`           |      8304447488 | 7639658496 |  4791 |          7019220992 |   4495437 |

MEM01 is OS-visible capacity, not installed RAM. MEM02 includes reclaimable memory, not merely free pages. MEM03 is this call's total-minus-available, not universally Task Manager's in-use accounting. MEM04 uses deliberate integer truncation, not the native load field. MEM05 is system commit charge/limit, not physical resident memory; exact bytes fit u64, and no unsupported universal charge≤limit invariant was imposed. No commit-utilization capability is introduced. Baseline `04-measurement-summary.json` and comparison `08-memory-validation.json` reconcile with these independently derived values.

## 8. CPU03 complete topology and Windows corroboration

All ten complete normalized topology objects are equal: groups `[0]`, package ordinal 0 covers `(0,0)` through `(0,7)`, four core ordinals, eight logical processors. Group/core/package IDs are unique within their scope, references/index bounds valid, core and package partitions each cover all eight processors exactly once, and each core belongs wholly to the package.

| Core ordinal | Group | Logical processor indices |
| ------------ | ----: | ------------------------- |
| 0            |     0 | 0, 1                      |
| 1            |     0 | 2, 3                      |
| 2            |     0 | 4, 5                      |
| 3            |     0 | 6, 7                      |

These ordinals are report-local record identities, not stable hardware/core IDs across processes. `09-cpu-reference.json` records CIM counts 4 cores/8 logical processors. The visually inspected CPU screenshot shows AMD Custom APU 0405, sockets 1, cores 4, logical processors 8 and uptime `0:00:53:31`. CIM and Task Manager corroborate counts; neither independently verifies every group/member relationship. This physical acceptance is one-group only; W1/W2 multi-group synthetic validation remains separate, and no multi-group physical validation is claimed.

The visually inspected memory screenshot shows installed 16.0 GB LPDDR5, OS-visible 14.8 GB, in use 7.0 GB, available 7.9 GB, utilization 47%, committed 6.5/20.3 GB and hardware reserved 1.2 GB. The later comparison report gives total 14.849 GiB, available 7.885 GiB, derived used 6.964 GiB, utilization 46.90%, commit charge 6.473 GiB and limit 20.349 GiB. This is plausible agreement at the displayed precision with different accounting and capture times. Task Manager labels GB; this record explicitly uses binary GiB conversions for diagnostic bytes. It does not equate installed capacity with OS-visible memory or prove exact accounting equality from rounded displays.

CPU screenshot uptime is 3211 seconds; the later diagnostic is 3244.171 seconds (`00:54:04.171`), 33.171 seconds greater. The owner states screenshots preceded acquisition. Screenshot capture timestamps are not independently recorded here, so the difference is consistent with that order, not a synchronized clock accuracy test. Windows reference tools can share underlying OS sources with the diagnostic; they are corroboration, not independent physical ground truth. Incidental CPU/GPU utilization, frequency, caches and other screenshot fields admit no additional capability.

## 9. Uptime and bounded repeatability

All ten exact SYS01 values appear in §7. Procedure order puts initial resource before retry (filesystem lexical order would incorrectly reverse them). Resource uptimes are 3989015 and 4204687 ms. No wall-clock invocation metadata is supplied for those two runs; their order agrees with values and described procedure.

| Adjacent direct observations                       | Uptime delta s | Recorded start-to-start wall delta s |
| -------------------------------------------------- | -------------: | -----------------------------------: |
| Baseline → comparison                              |        386.328 |                          386.3546318 |
| Comparison → repeat 1                              |        351.204 |                          351.1763473 |
| Repeat 1 → repeat 2                                |         14.203 |                           14.2057453 |
| Repeat 2 → repeat 3                                |         13.515 |                           13.5145873 |
| Repeat 3 → before sleep (resource runs intervened) |        723.594 |                          723.6043810 |
| Before sleep → after resume                        |        126.813 |                          126.8158505 |
| After resume → resume repeat                       |         21.937 |                           21.9239918 |

Start times in metadata are wall clock, not exact native observation instants. Small differences reflect possible retrieval/launch timing, wall-clock behavior and native clock resolution; no synchronization bound is claimed. GetTickCount64 represents Windows kernel-session uptime including sleep; Fast Startup can retain the kernel session. Neither cause of reboot nor time since physical power-button use is inferred. No Fast Startup experiment was performed.

`12-repeatability-summary.json` independently reconciles to the exact rows: available GiB 7.944/7.950/7.950, used GiB 6.905/6.899/6.899, utilization 46.49/46.46/46.45%, commit charge GiB 6.393/6.334/6.401, constant total/commit limit/topology. Normal changing memory gauges are not repeatability failures. Three manual samples separated by intentional delay and command-entry time establish bounded repeatability only, not a sustained polling benchmark or a future refresh interval.

## 10. Performance, resources and P08 limitation

| Direct invocation metadata                 | Started at (December 7, +08:00) | Elapsed ms |
| ------------------------------------------ | ------------------------------- | ---------: |
| `03-baseline.metadata.json`                | 00:25:20.7733392                |    23.0971 |
| `07-task-manager-comparison.metadata.json` | 00:31:47.1279710                |    15.3205 |
| `10-repeat-1.metadata.json`                | 00:37:38.3043183                |    13.9337 |
| `11-repeat-2.metadata.json`                | 00:37:52.5100636                |    16.3423 |
| `12-repeat-3.metadata.json`                | 00:38:06.0246509                |    14.6780 |
| `16-before-sleep.metadata.json`            | 00:50:09.6290319                |    14.5269 |
| `19-after-resume.metadata.json`            | 00:52:16.4448824                |    15.2645 |
| `20-resume-repeat.metadata.json`           | 00:52:38.3688742                |    13.0178 |

Recalculated first-five count/min/max/mean: **5 / 13.9337 / 23.0971 / 16.67432 ms**, matching `13-performance-summary.json`. All-eight: **8 / 13.0178 / 23.0971 / 15.7726 ms**, matching `24-final-performance-summary.json` at meaningful precision; sum 126.1808 ms. Literal decimal parsing of serialized metadata yields mean `15.772600000000000375` (first-five `16.6743200000000002`); JSON binary-floating serialization tails explain the final summary's `15.772599999999999`. They are not meaningful measurement differences. Four-decimal timings and the independently calculated 15.7726 mean supersede any inconsistent conversational rounding.

These elapsed values include the selected PowerShell launch, startup, acquisition, validation, output and termination; they are not individual native API costs. Metadata wall spans need not exactly equal the chosen stopwatch interval. Eight small samples establish neither worst-case bounds nor sustained overhead, gaming/battery impact or production polling cost.

| External resource attempt              | Initial (`14-resource.json`, `15-resource-metrics.json`) | Retry (`14-resource-retry.json`, `15-resource-retry-metrics.json`) |
| -------------------------------------- | -------------------------------------------------------- | ------------------------------------------------------------------ |
| Native JSON outcome / reported exit    | Success / 0                                              | Success / 0                                                        |
| Externally captured process exit       | **Unavailable/null**                                     | 0                                                                  |
| Elapsed ms, separate launch mechanisms | 104.7837                                                 | 31.8095                                                            |
| Total processor time                   | Unavailable/null                                         | Reported 0 ms; limited precision/interpretation                    |
| Peak working set bytes                 | Unavailable/null                                         | Unavailable/null                                                   |
| Calculated MiB                         | 0 from null arithmetic: **invalid evidence**             | null                                                               |
| Memory measurement error               | null (does not establish successful measurement)         | `Valid peak working-set measurement unavailable.`                  |
| Remaining matching processes           | 0                                                        | 0                                                                  |

The owner reports Start-Process for the initial attempt and retained .NET Process handle for retry. Retry recovered the external exit code, but exact scripts are not included; mechanism details are attested rather than independently reconstructed. Zero processor time does not mean zero CPU consumption. The cause of missing working-set data is not conclusively established; it is a limitation of the attempted external measurement procedure. Both reports' stderr is empty after BOM/whitespace decoding. Keep these durations outside the eight direct-invocation sample aggregate.

**P08 is partially established and remains an admission blocker.** Observed invocation latency, termination and owner-attested responsiveness/no visible freeze are supported. Precise CPU consumption, peak working set, sustained production-domain cost, worst-case native-call/shutdown duration, polling cost, battery/gaming impact and a validated production resource budget are not established. Finite topology allocation/retry bounds in W2 are not a hard synchronous native-call timeout.

The smallest follow-up is a separately authorized P08 resource-evidence package: review numerical CPU/memory/allocation/handle/thread and latency budgets first; validate a measurement method that reliably captures process lifetime CPU and memory high water for short invocations, with defined sampling/precision and external baseline, retained handles where appropriate and explicit unavailable results. Use finite approved samples on the exact reviewed artifact, no automatic retry loop or security changes. If adequate memory high-water capture needs a different procedure or artifact, review and authorize that separately; never silently rebuild the accepted executable. No follow-up physical execution is authorized by this record. Persistent-domain budgets/instrumentation must additionally cover inactive/active demand, two consumers, combined battery load, publication/backlog and lifecycle/soak before future production admission, following Step 6I §19.

## 11. Sleep/resume

`16`, `19`, `20` raw reports and metadata, `17-sleep-start.txt`, `18-resume-time.txt`, `21-resume-validation.json` and manual observations were inspected. All three native reports are Success/0 with seven Current measurements, correct memory arithmetic, identical capacity/full topology, expected cleanup, empty stderr and externally recorded exit 0/zero remaining processes.

Before sleep start is `00:50:09.6290319`; after resume start `00:52:16.4448824`; repeat start `00:52:38.3688742`, all +08:00. Exact uptime deltas are **126.813 s** across before/after and **21.937 s** after/repeat. Command timestamps `00:50:20.7442980` and `00:52:15.1956291` yield **114.4513311 s**, reconciling summary floating representation. Before/after invocation wall difference is **126.8158505 s**; repeat wall difference **21.9239918 s**. The sleep command window is shorter than the encompassing acquisition interval and includes user interaction; it does not measure hardware sleep residency.

The owner attests normal entry/resume, approximately one minute asleep, responsive desktop and no unusual behavior. No instrumented sleep state, actual residency or Fast Startup behavior is proven. This establishes fresh standalone acquisition after the observed sleep/resume event. Separate processes do not validate a persistent production provider's suspend/resume, scheduling, cancellation, generation invalidation, retained state or shutdown behavior.

## 12. Errors, cleanup and privacy

P07 successful-path output exposes independent native and semantic error fields, all null here. No physical partial/native/semantic failure, denied access, malformed output, stall or output-write failure was observed or induced. W1/W2 synthetic error-path coverage is preserved separately; absence of failures is not failure-path physical acceptance. No unsafe fault injection is recommended as a prerequisite.

All ten native owner-cleanup strings agree. Eight direct metadata records and both resource metrics report zero remaining matching diagnostic processes; direct external exits are all zero, retry external exit zero, initial external exit unavailable. `22-final-cleanup.json` independently records another zero matching-process observation at `00:54:51.5271210+08:00`. Source review supports one synchronous owner, lexically released topology buffers and no persistent worker/driver/service; that is W2 implementation evidence. Matching-process absence corroborates termination, not absence of all possible system resources, services, drivers or leaks. No global leak audit was performed.

Privacy review covered all 43 decoded members/all JSON fields, stderr/text, filenames and both complete visible screenshot frames. No username, machine name, serial, machine-specific path, raw native buffer, individual process inventory or unrelated personal content was found. Context includes OS/build/device model, local test timestamps, hashes, ordinals and aggregate Task Manager information; incidental fields were inspected for privacy but are not newly admitted telemetry. No claim is made about unseen desktop content, screenshot provenance beyond supplied files, or every container metadata field. Originals remain private; only minimized filenames/digests/relevant observations/calculations are published here.

## 13. P01–P12 acceptance matrix

Requirement names and meanings below follow the exact W2 proposed W3 matrix; dispositions qualify their evidence ceilings. “Established” always means within this observed target/sample scope, never universal production acceptance.

| ID / W2 requirement                           | Supporting evidence / independent verification                                                                            | Observed result / disposition                                                                        | Limitation and remaining gate                                                                                                             |
| --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| P01 Steam Deck LCD / Windows 11 applicability | `01`, `23`; reconcile environment/version and model attestation                                                           | **Established for observed target**: LCD, Windows 11 Pro 26300 x64                                   | Model manually supplied; no other device/build applicability proven                                                                       |
| P02 Provenance and privileges                 | `01`, `02`, all ten raw reports; PR38/tree/CI/artifact download/hash/static checks, §§2–5                                 | **Established for tested executable record and observed non-elevated context**                       | Physical executable hash is recorded evidence, not independently collected Deck bytes; no general policy/account guarantee                |
| P03 MEM01–MEM04 plausibility                  | All ten raw reports; `04`, `08`, memory screenshot; 10 exact bounds/subtraction/floor/attribution checks                  | **Established**: stable OS-visible total and correct same-acquisition derived values                 | Installed RAM and Task Manager in-use are distinct; rounded, non-simultaneous reference                                                   |
| P04 MEM05 semantics                           | All ten raw reports; `04`, `08`, memory screenshot; exact charge/limit parsing and reference reconciliation               | **Established**: system commit pair, separate from resident physical RAM                             | Raw page inputs absent; no commit-ratio capability or invented charge≤limit rule                                                          |
| P05 CPU03 topology                            | All ten complete objects; `09`, CPU screenshot; partitions/coverage/reference/count/equality checks                       | **Established within observed single-group scope**: 1 group/1 package/4 cores/8 logical              | Reference counts do not prove every membership; multi-group physical not observed; ordinals local                                         |
| P06 SYS01                                     | All ten raw values; direct metadata, CPU screenshot, `17`, `18`, `21`; exact progression/wall deltas                      | **Established within observed kernel-session scope**                                                 | Native resolution/retrieval/wall-time caveats; no reboot cause or Fast Startup experiment                                                 |
| P07 Partial/error visibility                  | All ten reports and stderr; inspect family errors/latest semantic status                                                  | **Successful path established; physical failure scenarios not observed**                             | W1/W2 synthetic error coverage separate; future integration must preserve independent successes/error visibility                          |
| P08 Latency/resources/responsiveness          | Eight direct metadata; `13`, both `14` reports/stderr, both `15` metrics, `23`, `24`; independently recomputed statistics | **Partially established**: finite latency/termination and attested responsiveness                    | CPU precision and memory high water incomplete; resource budget unvalidated; separately authorized follow-up required before W4 readiness |
| P09 Cleanup                                   | All cleanup fields, eight direct metadata, two metrics, `22`; W2 ownership/source review                                  | **Established for observed termination with ownership qualifications**                               | Initial external exit unavailable; no matching process does not prove every resource/system-wide leak absent                              |
| P10 Privacy                                   | Every member and both actual screenshot frames visually/textually inspected                                               | **Established for inspected evidence**: only relevant/minimized output, no identifying leakage found | Scope limited to supplied content; retain immutable originals privately; no raw evidence publication                                      |
| P11 Repeatability                             | `10`, `11`, `12` raw/metadata/stderr and `12-repeatability-summary.json`; exact arithmetic/topology/delta comparison      | **Established for three bounded manual samples**                                                     | Changing gauges expected; no sustained polling/stress/performance interval selected                                                       |
| P12 Sleep/resume                              | `16`, `19`, `20` raw/metadata/stderr, `17`, `18`, `21`, `23`; exact deltas/full topology/arithmetic/cleanup               | **Established for fresh standalone acquisition after owner-attested event**                          | Not instrumented sleep residency or persistent-provider lifecycle; integration validation still required                                  |

No physical requirement is marked failed on the supplied successful acquisition evidence. P08 is incomplete and blocks full acceptance/W4 readiness; P07 explicitly records faults not observed as permitted by W2, without manufacturing passes.

## 14. Capability-level physical dispositions

| Capability | Meaning and physical evidence disposition                                                                   | Production status / qualification                           |
| ---------- | ----------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| MEM01      | OS-visible total: **established**, same 15944105984 bytes in ten reports, rounded Windows corroboration     | Unavailable; not installed-RAM capacity                     |
| MEM02      | Available physical bytes: **established**, ten bounded valid values                                         | Unavailable; includes reclaimable resources                 |
| MEM03      | Same-acquisition derived used bytes: **established**, ten exact subtractions                                | Unavailable; not universal Task Manager in-use accounting   |
| MEM04      | Derived utilization: **established**, ten exact floor calculations                                          | Unavailable; hundredths percent truncated                   |
| MEM05      | Commit charge/limit: **established**, ten exact valid pairs, Windows committed context agrees               | Unavailable; not physical resident memory; no new ratio     |
| CPU03      | Group-aware topology: **established on this single-group target**, all ten complete objects consistent      | Unavailable; multi-group physical not observed              |
| SYS01      | Kernel-session uptime ms: **established in observed session**, ten increasing values including after resume | Unavailable; not power-button elapsed/reboot-cause evidence |

Measurement semantics are physically corroborated; cross-cutting P08 cost acceptance is incomplete for every capability's future production domain. Availability in diagnostic output is not production admission.

## 15. Preserved restrictions and proposed W4 handoff

Full formal W3 acceptance cannot be claimed under the inherited W1–3 accepted/measured-budget W4 prerequisite. This record closes the bounded documentation/assessment task with explicit unresolved evidence; it does not complete or redefine that prerequisite. Owner review must retain P08 as a separately scoped follow-up before assessing W4 authorization. No implementation fix, rebuild, live diagnostic execution or further physical test is authorized here.

Proposed W4 remains limited to MEM01–MEM05/CPU03/SYS01 after gates are met and separate authorization. It must deliberately select/review a production source identity; `WindowsDiagnosticV1` remains diagnostic-only. One application-owned system domain shared by eligible Dashboard/QAM consumers must preserve W1 independent family validity/latest-attempt/retained-observation/time/source/generation/request fences, one flight/zero queued acquisition model, actual completion ownership and bounded publication. Reuse contracts without assuming CLI process-local IDs are persistent identities or importing a generic registry.

Before integration admission, require rights/security/dependency/ordinary-privilege review, resolved P08 measurement evidence and reviewed numerical budgets; then separately approved production design, minimal DTO/IPC/permission/UI changes, synthetic/native correctness and exact Windows CI/package/manifests. Validate end-to-end same-owner fan-out, interest/visibility/background behavior, partial failures and retained data, stale native/renderer results, source changes, cancellation without premature slot release, shutdown and persistent suspend/resume generation invalidation. Physically unobserved fault paths stay explicit; do not invent unsafe fault tests or infer persistent lifecycle from fresh CLI invocations. Production resource instrumentation must distinguish acquisition, publication/rendering and combined domains, with finite buffers/history and actual high-water measurements. No cadence is selected from these manual samples.

Preserve every battery admission/identity/cache/scheduler/handoff/visibility/epoch/generation/manual/AC/charge/Mock contract and both lifecycle corrections, plus controller/HID/QAM/input/settings behavior, `cfg(test)` production exclusion, ordinary privileges, asInvoker/uiAccess=false and v0.5.0-alpha.2. No source/test/schema/binding/IPC/dependency/lockfile/workflow/manifest/installer change belongs to W3. Thermal, cooling, APU, GPU, FPS and control remain excluded; ADLX consumer/runtime rights, PawnIO provenance/client trust/protection, PresentMon G13 continuity, fan ownership/restoration and all independent physical/licensing/security gates remain unchanged. No agreements, upstream contact, privileged operation, driver/service/helper or security modification is authorized.

**Exactly one recommended next action:** Review this documentation branch; after review/merge and verified actual post-merge main CI, separately authorize the smallest P08 resource-evidence follow-up with an approved measurement method and budgets. Resolve that evidence gate before separately assessing and authorizing W4. No PR creation, merge, release or subsequent work package starts automatically.

## 16. Documentation validation and delivery boundaries

Newly executed local checks and final protected-file/link/diff audit are recorded with delivery. Standard application regressions validate unchanged application behavior only, never physical correctness. Existing W1/W2/Step 6I and other historical decision bytes remain protected. Only this new record and the current milestone summaries in seven guidance documents may differ from starting main. Raw evidence/temp tooling/build outputs must remain untracked/ignored and absent from the staged delivery.

Newly executed locally: `pnpm format:check`, explicit `pnpm exec prettier --check --ignore-path /dev/null AGENTS.md`, `pnpm typecheck`, `pnpm lint`, `pnpm test`, `pnpm bindings:check`, `pnpm rust:check`, `pnpm rust:test`, `pnpm rust:lint`, `pnpm licenses:js` and `pnpm licenses:rust` all passed. Actual application totals are **199 frontend tests across nine files and 150 Rust tests passed**, zero failures, two intentionally ignored exporters. These are W3 regression executions, not copied W2 totals. Web builds/checkers passed false/disabled → exact true/enabled → restored false/disabled. Final documentation formatting and `git diff --check` passed.

The baseline audit verified **165 protected tracked files byte-identical**, including **26 existing decision records** and all existing screenshots, application/diagnostic source/tests, generated bindings, dependencies/lockfiles, workflows, manifests and installer configuration. The seven policy prefixes and historical suffixes remain byte-identical; only new current summaries and the former W2 summary heading change. All **177 local Markdown paths/anchors across the eight delivery documents** resolve. No original evidence or temporary verification file is included. A temporary verifier initially sorted retry before initial resource lexically; correcting to procedure order reconciled uptime. Decimal timing comparisons preserve insignificant serialized floating tails rather than asserting byte-level numeric equality of rounded summaries. Neither correction altered evidence.

Use unchanged Desktop CI workflow_dispatch on the exact pushed W3 branch with `build_system_snapshot_diagnostic=false`: normal Windows app tests/NSIS/manifest/exclusion/inventories only. The branch is not in automatic push filters; do not edit workflows. Optional hosted macOS/HWiNFO, standalone probe and diagnostic rebuild/tests, manual QAM packaging and local native macOS packaging are not required for these documentation-only changes and are not physical acceptance evidence. Final delivery distinguishes executed checks, inherited W2 evidence and not-run suites.

## 17. Full immutable archive member ledger

Every member below was read and inspected. Hashes cover original uncompressed member bytes including encoding/BOM/newlines; the ZIP digest in §4 additionally identifies the original container. Files are named as evidence references, not public repository links. Empty stderr files intentionally have the standard empty SHA-256; retry stderr contains BOM/CRLF. Together with §§6–12 this ledger accounts for all 43 files without publishing raw reports or machine-specific data.

| Member                                     | Bytes | SHA-256                                                            | Encoding     |
| ------------------------------------------ | ----: | ------------------------------------------------------------------ | ------------ |
| `01-environment.json`                      |   589 | `21d2ecb065072c5f0b5051bfd191a1377c1354a239542f7117cabed8caa382ae` | UTF-8 BOM    |
| `02-diagnostic-version.json`               |   169 | `fba51053cd241cbcf7ac3d6be4094055ee72307e8683074e8efacbc4a8338c62` | UTF-8 BOM    |
| `03-baseline.json`                         |  9618 | `195b3dd911c8cb3393cf34d541fdc46376a5a752c8789163b86e47c183e872b8` | UTF-16LE BOM |
| `03-baseline.metadata.json`                |   459 | `778c7ad0f9e8ac8cd06aae68418490ad28a3a1695238cb3f040725b6432fed3e` | UTF-8 BOM    |
| `03-baseline.stderr.txt`                   |     0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | UTF-8/ASCII  |
| `04-measurement-summary.json`              |   439 | `95e2fca27f0cba6c7944744bed882cb63204d84d0d632f0502a10af6046d2812` | UTF-8 BOM    |
| `07-task-manager-comparison.json`          |  9618 | `84dad3cf970d0c241753459243740d8b2c3a4b8aefbf7bc065b625a9948ff328` | UTF-16LE BOM |
| `07-task-manager-comparison.metadata.json` |   485 | `f36ed7a4e3747f4e0e783c6fd045c046d087a72311ccf16f8e9654ee4130c9c8` | UTF-8 BOM    |
| `07-task-manager-comparison.stderr.txt`    |     0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | UTF-8/ASCII  |
| `08-memory-validation.json`                |   353 | `ba9a9a9ef95d4893a1dd76ea9c7c926048c6be397df6297e3ba23800dcaa773d` | UTF-8 BOM    |
| `09-cpu-reference.json`                    |    72 | `27850be87d3377785c1ba2e39f21da0b9ad5c34ff4b8e4d84c26c71fead3e9e5` | UTF-8 BOM    |
| `10-repeat-1.json`                         |  9618 | `59046c149330151aacda72393317413a275c8ba34fa82d37d4eca9c562ea37d1` | UTF-16LE BOM |
| `10-repeat-1.metadata.json`                |   459 | `1775b931a5b41611c5486717dc6e63d87ff5b4ed9bcab4722e2a5f0306157a27` | UTF-8 BOM    |
| `10-repeat-1.stderr.txt`                   |     0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | UTF-8/ASCII  |
| `11-repeat-2.json`                         |  9618 | `abce218c61528dc5a4ff0c332444916ac267a9ce0f25af03d05aec2bcd8dc7f4` | UTF-16LE BOM |
| `11-repeat-2.metadata.json`                |   459 | `f450f1988035d47daea486028824835f7d96c003b5058bf56b7f47b9d8da4d05` | UTF-8 BOM    |
| `11-repeat-2.stderr.txt`                   |     0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | UTF-8/ASCII  |
| `12-repeat-3.json`                         |  9618 | `7cd21952a3ec7664ea2aafe58f479a1cd50e6169b84111033f4292bfba806c7c` | UTF-16LE BOM |
| `12-repeat-3.metadata.json`                |   458 | `0069ae014a537b334fadd748b298eaaa6bc5bcd608dcb0c388489cfe8863da2a` | UTF-8 BOM    |
| `12-repeat-3.stderr.txt`                   |     0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | UTF-8/ASCII  |
| `12-repeatability-summary.json`            |  1535 | `c84a310f4c9b99948aa46ab450cddf429e0ec97f8fe293ebc0d8a3f07cd6808e` | UTF-8 BOM    |
| `13-performance-summary.json`              |   174 | `de9d68a48616ea13f9259ace6e35b0e713729d5360353db6d613b39e48c1cfc4` | UTF-8 BOM    |
| `14-resource-retry.json`                   |  4812 | `6bea9d50f78ec86e689287cd8ac673505b315c10cec48ad8fff80455923bfcb8` | UTF-8 BOM    |
| `14-resource-retry.stderr.txt`             |     5 | `f01a374e9c81e3db89b3a42940c4d6a5447684986a1296e42bf13f196eed6295` | UTF-8 BOM    |
| `14-resource.json`                         |  4807 | `cad3ce172ae427d52f756aa5038304e3c96ec1c38e9e3e7aaf38fe35dfa89693` | UTF-8/ASCII  |
| `14-resource.stderr.txt`                   |     0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | UTF-8/ASCII  |
| `15-resource-metrics.json`                 |   310 | `30357188405df90832276059b635bf4afd4ed8e8fbbce0e64c2ce630e2e6317e` | UTF-8 BOM    |
| `15-resource-retry-metrics.json`           |   381 | `b0f30f6ada915268b61fd3f5a7550649afdc4b26c570fa9e99a148ea2af979cf` | UTF-8 BOM    |
| `16-before-sleep.json`                     |  9618 | `7d7ff3b5f8152d05b37ffd7679bdb7aa59297c900ffda4ae8022371abd335835` | UTF-16LE BOM |
| `16-before-sleep.metadata.json`            |   474 | `6d40bfff6c883f487673098f58b06a0c62dc75feb1e3d2e86f4071e7a5c04e78` | UTF-8 BOM    |
| `16-before-sleep.stderr.txt`               |     0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | UTF-8/ASCII  |
| `17-sleep-start.txt`                       |    35 | `0776fd8412a083a1fe6370540b3adf5388c1e52306397940840a4549b1aa3f94` | UTF-8/ASCII  |
| `18-resume-time.txt`                       |    35 | `270f62270fbd01917b46fc70ba421e16a3ae008a5b539e4af5ef28a010cbb658` | UTF-8/ASCII  |
| `19-after-resume.json`                     |  9618 | `3201a2c6457b84f11e4a1f8c4b0ee6283b952fecf696e626ec6cd16e15a0e78b` | UTF-16LE BOM |
| `19-after-resume.metadata.json`            |   463 | `ac6a119f30656152a30fe254213b661cce4a7c18efde7e2dbd473c908b0d1dde` | UTF-8 BOM    |
| `19-after-resume.stderr.txt`               |     0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | UTF-8/ASCII  |
| `20-resume-repeat.json`                    |  9618 | `071ab67cf04c21dff96329d55f1b4e4d2cbb57db8a34270ebff32235022f5aca` | UTF-16LE BOM |
| `20-resume-repeat.metadata.json`           |   475 | `63ab7009efa8b37f0e040168769a947612712165e522049f8d9704782aa86d59` | UTF-8 BOM    |
| `20-resume-repeat.stderr.txt`              |     0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | UTF-8/ASCII  |
| `21-resume-validation.json`                |  1022 | `3a5e30faa007bc7ef6e09abb4bc39d8175bff683dd61a3ba7fb65b1dd36643d9` | UTF-8 BOM    |
| `22-final-cleanup.json`                    |   105 | `02a783b61afa2debb381f99977a0872e7992a455ff9933e7c01d9c9bd40123cf` | UTF-8 BOM    |
| `23-manual-observations.txt`               |  2532 | `e1945d08727deb68304a369270706916c68a1ba8b4c27dcee1a70706a1a3e61e` | UTF-8/ASCII  |
| `24-final-performance-summary.json`        |   297 | `fe6658ee0ce63b6f1826b40804802f784251207c49969eb583240c9160249e28` | UTF-8 BOM    |
