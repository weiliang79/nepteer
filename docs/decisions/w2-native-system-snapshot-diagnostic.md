# W2 — Ordinary-User Native System Snapshot Diagnostic (P1B)

## Outcome and evidence boundaries

W2 implements an original standalone Windows x64/MSVC diagnostic for **MEM01–MEM05, CPU03 and SYS01 only**. One explicit `--snapshot` request acquires four independent synchronous families, passes typed inputs through W1 and projects publishable views into versioned JSON. Native execution is reserved for separately authorized W3; production integration is reserved for W4. **All seven capabilities remain unavailable in production.** No thermal/cooling/APU/GPU/presentation/control candidate is adopted, and all inherited licensing, trust, G13 continuity, protection and physical gates remain independent.

This record separates existing application regressions, W1 synthetic acceptance, official native interface/layout evidence, W2 deterministic tests, native compilation/artifact evidence, W3 physical acceptance and W4 production admission. None of the first five establishes physical measurements, actual standard-user target execution, latency or resource cost. No live acquisition is performed by tests, builds or packaging.

## Verified starting point

Fetched `origin` before edits. [W1 PR #37](https://github.com/weiliang79/nepteer/pull/37) is closed/merged at **`e36755c95a808ee04684fe9f192640a5c9c94643`**. Actual main-push [Desktop CI 47663639646](https://github.com/weiliang79/nepteer/actions/runs/47663639646) succeeded, independently of feature run 47651759098. Reviewed head `c7432fee257fc603237b196097e55313f0df23c6` and squash/current main trees both equal **`395c7e72cb5edf21925438a36c7508c57224bc24`**. No intervening main changes existed. The clean worktree branched directly from verified current origin/main as `feat/native-system-snapshot-diagnostic`.

Root AGENTS is the sole repository instruction file. Current guidance, existing standalone probe/build/manifest conventions, workflows, license status, battery provider/coordinator/scheduler and W1's six modules/tests were inspected. Baseline protection uses Git blobs from this exact main commit. Historical decisions/screenshots, production sources, frontend, IPC, bindings, manifests, version, dependencies and lockfiles are protected except the explicitly reviewed changes below. No unrelated work was discarded.

Final immutable provenance is supplied by the delivery commit, exact-commit CI run and artifact `artifact-identity.json`; a source commit cannot truthfully embed its own hash. Verify the recorded revision against Git HEAD and the exact run's head SHA before W3. The final delivery reports executable/archive digests and artifact ID separately from this source record.

## Evidence ledger and implementation

| ID  | Authority / implementation                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | Choice and evidence ceiling                                                                                                                    |
| --- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| E01 | [6G §§9–10, 38](step-6g-ordinary-user-system-telemetry.md), [6I §21](step-6i-unified-hardware-provider-architecture.md), [W1 §§4–9](w1-system-snapshot-contracts.md)                                                                                                                                                                                                                                                                                                                                                                      | Exact seven capabilities; native diagnostic before physical acceptance/integration                                                             |
| E02 | [W1 mod.rs](../../apps/desktop/src-tauri/src/system_snapshot/mod.rs), [lib.rs](../../apps/desktop/src-tauri/src/lib.rs)                                                                                                                                                                                                                                                                                                                                                                                                                   | Existing registration remains exclusively `cfg(test)`; new native discriminator does not relabel SyntheticV1                                   |
| E03 | [diagnostic lib.rs](../../tools/system-snapshot-diagnostic/src/lib.rs) `snapshot`, `project`, `write_report`                                                                                                                                                                                                                                                                                                                                                                                                                              | Direct module inclusion, typed Input/Sample/Completion, Owner, State, Slot::view; standalone projection                                        |
| E04 | [native adapters](../../tools/system-snapshot-diagnostic/src/windows.rs) `memory`, `commit`, `Native`, `status`                                                                                                                                                                                                                                                                                                                                                                                                                           | Official binding types and synchronous calls; initialization/status fixtures, not target results                                               |
| E05 | [topology.rs](../../tools/system-snapshot-diagnostic/src/topology.rs) `acquire`, `parse`, `Buffer`                                                                                                                                                                                                                                                                                                                                                                                                                                        | Finite negotiation; aligned native allocation and safe byte parsing; W1 semantic validation remains authoritative                              |
| E06 | [GlobalMemoryStatusEx](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-globalmemorystatusex), [MEMORYSTATUSEX](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/ns-sysinfoapi-memorystatusex)                                                                                                                                                                                                                                                                                                  | Initialized dwLength, nonzero BOOL success, immediate GetLastError on failure; only total/available physical fields extracted                  |
| E07 | [GetPerformanceInfo](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getperformanceinfo), [PERFORMANCE_INFORMATION](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-performance_information)                                                                                                                                                                                                                                                                                                        | cb argument/field set to structure size; SIZE_T page fields only; PSAPI wrapper import                                                         |
| E08 | [GetLogicalProcessorInformationEx](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getlogicalprocessorinformationex)                                                                                                                                                                                                                                                                                                                                                                                         | RelationAll, NULL size query, ERROR_INSUFFICIENT_BUFFER=122 only; returned length checked                                                      |
| E09 | [native record](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-system_logical_processor_information_ex), [processor](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-processor_relationship), [group](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-group_relationship), [group info](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-processor_group_info), [affinity](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-group_affinity) | Documented field sequence plus official pinned binding offsets; Windows x64 layout assertions; original fixtures do not prove physical buffers |
| E10 | [GetTickCount64](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-gettickcount64)                                                                                                                                                                                                                                                                                                                                                                                                                             | Exact milliseconds since system start, valid zero, no error sentinel/last-error read; timer resolution differs from diagnostic clock           |
| E11 | [Cargo.toml](../../tools/system-snapshot-diagnostic/Cargo.toml), [Cargo.lock](../../tools/system-snapshot-diagnostic/Cargo.lock), THIRD-PARTY-NOTICES.txt in diagnostic directory                                                                                                                                                                                                                                                                                                                                                         | Exact resolved dependencies, separate workspace and lockfile; no application graph change                                                      |
| E12 | [manual CI entry](../../.github/workflows/ci.yml), [artifact verifier](../../tools/system-snapshot-diagnostic/verify-artifact.ps1)                                                                                                                                                                                                                                                                                                                                                                                                        | Existing validate job unchanged; isolated opt-in build/test/package job; extracted manifest, PE/imports/digests; no acquisition                |

Official Microsoft pages were reviewed during W2. Published API minimums are XP for memory/commit, Windows 7 for topology and Vista for uptime; the supported diagnostic is Windows 11 x64/MSVC. Documented interfaces do not request elevation; actual ordinary-user Deck eligibility remains W3. No SDK agreement acceptance or general legal clearance is implied.

### Standalone placement and minimum W1 extensions

The independent executable crate under `tools/system-snapshot-diagnostic/` follows the existing standalone tool pattern. A crate is needed for an independently buildable executable without Tauri linkage/build-script/activation; no shared framework crate is extracted. It includes W1 source via `#[path]`, without changing application module registration. All existing W1 validators and tests remain intact.

Only two shared extensions: `Backend::WindowsDiagnosticV1` identifies native diagnostic observations; `Owner::diagnostic` initializes one diagnostic demand in its existing first demand slot without instantiating Dashboard/QAM consumers. Existing two-consumer transitions and tests remain unchanged. The diagnostic uses no publication consumers, scheduler, worker, UI, battery or IPC.

Reuse is direct: PhysicalInput::validate derives used/utilization with checked subtraction/u128/truncation; CommitInput::validate performs checked page conversion without adding charge<=limit; TopologyInput::validate enforces group-aware membership/coverage/partitions; Uptime::validate preserves exact zero/u64 duration. Owner supplies admission/request sequence, State applies independently validated family completions, and Slot::view provides current availability/age/errors rather than retained private state.

### Dependencies and rights

Application direct Windows binding remains `windows-sys 0.61.2` with its original nine features; wmi 0.18.4 and transitive windows 0.62.2 remain untouched. The standalone crate directly pins windows-sys 0.61.2 with only `Win32_Foundation`, `Win32_System_SystemInformation`, `Win32_System_ProcessStatus`, applicable only to Windows x64/MSVC. This consciously approved direct dependency reuses existing bindings; it does not import a transitive package accidentally. No hand-maintained extern declarations or monitoring package is used.

Direct serde **1.0.229** and serde_json **1.0.154** reuse the actual application lock versions. Diagnostic graph: serde/core/derive 1.0.229, serde_json 1.0.154, windows-sys 0.61.2, windows-link 0.2.1, proc-macro2 1.0.107, quote 1.0.47, syn 3.0.10, unicode-ident 1.0.27, itoa 1.0.19, memchr 2.8.3, zmij 1.0.23. Every external name/version pair already occurs in the application graph. No production feature/dependency/lockfile is changed. Separate diagnostic resolution contains 13 external packages; build-time macros are included in notices conservatively.

Most declare MIT OR Apache-2.0; memchr declares Unlicense OR MIT; zmij MIT; unicode-ident `(MIT OR Apache-2.0) AND Unicode-3.0`. Full package license texts, including Unicode terms and both alternative permissive grants, are retained in THIRD-PARTY-NOTICES.txt; generated artifact inventory records names/versions/declarations without local package paths. Windows kernel32/psapi and standard OS/runtime DLLs are imported, not redistributed. Existing project-wide licensing status stays qualified; no monitoring candidate or proprietary runtime rights are adopted. The artifact includes current LICENSE-STATUS.md and retained notices; no overall project license is selected.

### Native ABI and authorized inputs

Official `windows-sys` 0.61.2 uses `extern "system"` links and repr(C) types. Windows x64 tests assert pointer width 8, MEMORYSTATUSEX size/alignment 64/8 and physical offsets 8/16; PERFORMANCE_INFORMATION size 104 and charge/limit/page offsets 8/16/80; record discriminator/size/union offsets 0/4/8; processor count/masks offsets 22/24; GROUP_AFFINITY size 16/group offset 8; group active/array offsets 2/24; group-info size 48/mask offset 40. These assertions do not invoke APIs.

GlobalMemoryStatusEx uses initialized official storage/dwLength and extracts only ullTotalPhys/ullAvailPhys from one call. dwMemoryLoad and pagefile/virtual fields are ignored. GetPerformanceInfo uses zero-initialized integer-only storage with cb/size=104 and extracts only PageSize/CommitTotal/CommitLimit. Both preserve exact u64 inputs and immediately capture numeric last-error only after failed BOOL. No system error strings or native buffers are published. SYS01 uses every GetTickCount64 return as a value, with no invented failure sentinel. Uptime includes sleep; Fast Startup can preserve the kernel session, so it is not application/logon uptime, a boot wall-clock timestamp or restart-cause evidence.

Unsafe blocks are limited to synchronous official calls, GetLastError, integer-only zero initialization and viewing initialized u64 storage as bounded bytes. Each has adjacent invariants. No references to variable native records/uninitialized storage or arbitrary pointers are constructed. No native handles, threads or callbacks escape adapters.

### Topology negotiation and parsing

One **RelationAll** fill yields required relationships in one returned buffer, avoiding three separately acquired family observations. It is still not a documented atomic hardware transaction. Unrelated cache/NUMA/die/module/unknown payloads are never interpreted or retained; only valid framing is traversed.

Initial NULL/zero query must fail with 122 and nonzero required bytes. Only 122 allows resize; other failures capture native code and disregard undefined length/output. At most **three fill attempts**, each requiring strictly larger required length after another 122, and **1 MiB maximum native buffer**, prevent unbounded retries/allocation. These are diagnostic safety bounds, not target capacity/performance findings. Vec::try_reserve_exact reports allocation failure. Successful returned length must be nonzero and no greater than requested capacity. Buffer ownership drops on every exit and before replacement; parser finishes before returning normalized values. No cleanup acknowledgment relies on a timer.

Native buffer is initialized Vec<u64> (eight-byte alignment). Parser scalar reads copy little-endian bytes, so unaligned borrowed fixture storage is also safe; record offsets/sizes must preserve x64 eight-byte framing. Each header, checked end and relationship-specific minimum/array extent is checked before access. Core requires one group mask; packages may span groups. GroupInfo array positions identify group numbers; active/max counts and mask bit population are checked, zero masks rejected by parser/W1. Duplicate group records are rejected. Missing/duplicate/inconsistent core/package coverage is rejected by W1. Unknown well-framed records contribute no counts. IDs are separate zero-based core/package record ordinals within this report, not persistent identifiers.

Native bytes and W1 synthetic lengths remain separate: normalized record lengths are one header unit plus mask units. Allocation cap and finite u16 native counts make address-space overflow fixtures unrepresentable on x64 for these arrays; checked arithmetic and out-of-record rejection still cover maximal counts/u32 record sizes. A hand-specified core byte array independently checks the fixture builder; official binding assertions reduce circularity. No actual target buffer has been accepted during W2.

## State, timing, lifecycle and errors

One Rust Instant origin supplies checked elapsed millisecond Tick values per invocation. Origin is diagnostic start, request.started is admission; family started/observed/completed, publication and diagnostic completion establish context. Observed is recorded **at adapter return, after native result normalization/topology parsing**, not at a fabricated native physical timestamp. This explicitly includes adapter overhead. Each family has its own retrieval context, even when millisecond quantization produces equal ticks. Clock reversal/conversion overflow is an internal failure. No wall clock or SYS01 uptime drives state freshness; no age cutoff/cadence is selected. Sequential families are not atomic. Projection does not renew observation age.

Source backend is WindowsDiagnosticV1, identity/generation both process-local 1 for the single owner, sequence from Owner. No persistent identity is collected. W1 fences duplicate/superseded requests and generations and detects uptime discontinuity across observations; the CLI deliberately supports one request per process only. There is no queue, retry of whole snapshots, background work or bounded-repeat mode.

Each family produces an acquired or acquisition-failed status with native detail and a typed W1 completion; semantic validity/errors remain per capability. Physical partial validity does not erase unrelated commit/topology/uptime. Owner.finish occurs only after all four outcomes and returned/destroyed adapter resources. Shutdown then reaches Closed before output. Synchronous APIs cannot be safely force-cancelled: finite work/retries is **not a hard native call timeout or bounded total shutdown**. Early internal/output failures still drop owned Rust storage; internal failure does not claim a successfully finished snapshot. Allocation fixtures instrument buffer drops after growth/failure/success. Synthetic cleanup is not actual target-process cleanup evidence.

Diagnostic errors separate Native (operation/numeric code), InvalidNativeOutput, Allocation, AllocationBound, RetryLimit, Time, Ownership and Serialization. Expected buffer negotiation is an internal protocol status, not a failed final capability if it succeeds. W1 latest-attempt errors separately retain semantic category (Bounds, Overflow, ZeroDenominator, Coverage, etc.). Unsupported platform is an explicit non-acquiring CLI outcome; no fake measurements are returned. No arbitrary OS strings/private data are collected.

## CLI and output

See [README.txt](../../tools/system-snapshot-diagnostic/README.txt). `--help` and `--version` never acquire. Empty/invalid/mixed arguments return 64 without calling the acquisition entry. Only exact `--snapshot` admits native acquisition, on the supported target. No file-output feature, overwrite API, repeat mode, shell, process inventory, network or privilege/control command exists.

One stdout JSON document uses schema **nepteer.system-snapshot-diagnostic.v1**, revision/target/request/source, overall outcome/exit_code, four family status/timing/error objects, seven capability measurement views/units, publication/completion, cleanup and explicit limitations. Each Slot::view includes availability, publishable observation/value/attribution, checked age and latest attempt/error. Internal State/retained last_valid history is never serialized directly. Exact u64 values including zero use W1 decimal strings; bounded topology IDs/counts and hundredths percent remain JSON integers. Native code is numeric or null, never stale last-error after success. Native success is not semantic validity. No machine identifiers, native buffers or arbitrary memory are included.

| Exit | Outcome            | Meaning                                                                          |
| ---- | ------------------ | -------------------------------------------------------------------------------- |
| 0    | Success            | All seven capability views Current; help/version separately use 0 without report |
| 2    | PartialSuccess     | At least one but fewer than seven Current                                        |
| 3    | AcquisitionFailure | None Current, including all-invalid semantic output                              |
| 64   | InvalidInvocation  | No acquisition; terminal JSON and stderr guidance                                |
| 65   | Unsupported        | No acquisition or synthetic substitutes                                          |
| 70   | InternalFailure    | Time/owner/internal failure; no successful snapshot claim                        |
| 74   | OutputFailure      | Serialization/write/flush failure; stderr, discard partial stdout                |

Report serializes fully before write; writer failure can still produce partial bytes. Exit 74 and stderr take precedence over any partial JSON. Output is not a production DTO/binding commitment. stdout redirection is an explicit caller action and may overwrite the chosen path.

## Build, packaging and CI

Independent locked cargo commands are in README.txt. macOS runs parser/fixture/W1/CLI tests; only Windows x64/MSVC compiles native code/layout tests. No supported-platform fake provider exists. Existing application lib.rs remains test-only; normal Tauri packaging has no reference to the standalone crate/executable.

The sole workflow extension is optional boolean `build_system_snapshot_diagnostic` (default false) and a separate diagnostic job in the **already registered Desktop CI**. It runs only for workflow_dispatch + true + exact main/W2 branch. Existing application validate job, routine triggers, permissions (`contents: read`), normal artifact paths, manifests and installer remain unchanged. This narrowly scoped manual build entry avoids a new workflow's default-branch registration prerequisite. Optional macOS/HWiNFO and manual QAM workflows remain unchanged/not run. No repository-level setting or release changes.

The diagnostic job runs fmt, Clippy, deterministic tests (including safe CLI startup only), release build, then static inspection. It never passes --snapshot. Artifact **`W2-system-snapshot-diagnostic-windows-x86_64-<commit>`** contains only:

- `nepteer-system-snapshot-diagnostic.exe`
- `README.txt`, `THIRD-PARTY-NOTICES.txt`, `LICENSE-STATUS.md`
- extracted `diagnostic.manifest`, `imports.txt`, `dependency-inventory.json`, `artifact-identity.json`

Verifier checks x64 PE machine 0x8664, actual extracted asInvoker/uiAccess=false manifest, all four required API imports, OS/runtime DLL allowlist and SHA256/size. Review full imports separately; static imports cannot prove every runtime behavior. Build commit/run come from github.sha/run ID; --version reports embedded revision. Local builds without that env are explicitly unverified. Artifact metadata/ZIP digest/entries and normal Windows executable/NSIS/artifact scope are independently reviewed at delivery. No normal release, install, PR creation or merge occurs in W2.

## W2 acceptance matrix

Every row's evidence is bounded to the stated level. `nXX` refers to [W2 deterministic tests](../../tools/system-snapshot-diagnostic/src/tests.rs); `abi`/adapter tests are in windows.rs; W01–W29 remain in W1 tests.rs. Final execution/build/artifact dispositions accompany immutable delivery evidence; unexecuted physical work is never passed.

| ID  | Requirement / implementation              | Test or verification / disposition                             | Limitation / remaining gate                  |
| --- | ----------------------------------------- | -------------------------------------------------------------- | -------------------------------------------- |
| D01 | Exact capabilities; lib projection/Api    | n16, n22; implemented/synthetic                                | W4 production admission                      |
| D02 | Official API contracts                    | E06–E10; established interface evidence                        | W3 runtime availability                      |
| D03 | Binding version/features/rights           | E11, separate lock/metadata/notices; reviewed                  | No overall legal clearance                   |
| D04 | x64 layout and width                      | windows::tests::abi; Windows execution required                | Not physical buffers                         |
| D05 | Memory initialization/status/error        | windows adapter tests + error-capture test                     | Windows synthetic only                       |
| D06 | MEM01/02 same-call extraction             | memory; windows fixtures, n24                                  | W3 physical plausibility                     |
| D07 | MEM03/04 W1 derivation                    | State::apply; W02–W05, n18/n24                                 | No independent derivation                    |
| D08 | MEM05 pages/size/overflow                 | commit; Windows fixtures/W06–W07/n24                           | W3 commit observations                       |
| D09 | Bounded negotiation/status                | topology::acquire; n09–n15                                     | No hard syscall timeout                      |
| D10 | Byte framing/alignment/arrays             | parse; n01/n03–n08                                             | Independent fixture + binding evidence only  |
| D11 | Group masks/core/package                  | parse/W1 validate; n02/n06/n07/W08–W11/W29                     | W3 target coverage                           |
| D12 | Uptime zero/semantics                     | Native::uptime/W1; n16/n24/W12                                 | W3 Fast Startup/resume context               |
| D13 | Distinct source                           | Backend/Owner; n16/n23                                         | IDs process/report-local                     |
| D14 | Independent timing/age                    | snapshot/project; n19/n20/W13/W18/W28                          | Physical source age unknown                  |
| D15 | Partial/complete failure/zero             | n17/n18/W14–W15                                                | Fixtures, not injected target errors         |
| D16 | Native vs semantic errors                 | FamilyReport + views; n10/n17/n18                              | No arbitrary OS strings                      |
| D17 | Generation/request/late fencing           | Owner/State; n23/W17/W19/W25–W26                               | CLI one request only                         |
| D18 | Single owner/zero queue                   | snapshot/Owner; n23/W21–W24                                    | No production consumers                      |
| D19 | Resource destruction before finish        | Buffer lexical ownership; n09/n10/n12/n14/n19                  | W3 actual process cleanup                    |
| D20 | Schema/views/units/exact integers         | n16/n18/n21; implemented/synthetic                             | No production IPC contract                   |
| D21 | Overall outcome/exit consistency          | n16–n18/n22 + CLI process tests                                | I/O partial output uses exit 74              |
| D22 | Privacy/output failure                    | n21 + output projection review                                 | No raw/native/system identities              |
| D23 | Help/version/invalid no acquisition       | main parse gate + three CLI process tests                      | No --snapshot CI invocation                  |
| D24 | Windows standalone build                  | diagnostic job locked release compilation                      | Build success ≠ measurements                 |
| D25 | Exact provenance/integrity                | artifact identity + Actions SHA/ZIP/SHA256                     | Final delivery identifies immutable artifact |
| D26 | PE architecture/manifest/imports          | verify-artifact.ps1 + extracted bytes                          | Static artifact evidence only                |
| D27 | Notices/license inventory                 | staged notices/status/inventory review                         | No unrelated candidate clearance             |
| D28 | Normal packaging exclusion                | unchanged validate job/artifact paths + independent ZIP review | No byte-identity claim across revisions      |
| D29 | macOS compatibility                       | local app + independent diagnostic tests                       | No native Windows execution locally          |
| D30 | All W1/app regressions                    | focused W1, full Rust/frontend suites                          | Counts are actual new executions             |
| D31 | Production behavior/IPC/battery           | protected baseline blob audit/bindings checks                  | W4 remains unauthorized                      |
| D32 | Historical evidence preserved             | baseline historical decision/screenshot comparison             | No physical evidence rewritten               |
| D33 | Physical Deck acquisition/correctness     | Not executed; deferred W3                                      | Explicit separate authorization              |
| D34 | Actual ordinary-user execution            | Interface eligibility only; deferred W3                        | No UAC/security changes                      |
| D35 | Physical latency/resources/responsiveness | Not measured; deferred W3                                      | No benchmark claims                          |
| D36 | Advanced telemetry/control                | Excluded by Api/projection/protected audit                     | Independent inherited gates                  |

### Validation record

Local focused diagnostic execution: 53 library tests (24 new portable W2 + 29 reused W1) and three non-acquiring CLI process tests passed. Windows adds four W2 ABI/adapter/error tests: expected 57 library + three process tests, **31 distinct new W2 tests**, with W1 counted once. App focused W1 and full application regressions are separate executions, not additional unique tests. Final delivery records actual results, local check outcomes, corrected checks and native CI/artifact verification.

Initial CLI fixture compilation had a missing function-keyword typo, corrected before passing. Tightening monotonic cross-family ordering initially produced a final unused-assignment Clippy error, corrected by checking publication against the final family completion. No executable test failure was concealed. A metadata-report helper used json.load on a string once; corrected to json.loads and confirmed zero new external name/version pairs. Git branch creation required normal sandbox permission for index writes; network authentication was verified outside the sandbox after restricted DNS failure. None broadened scope or ran acquisition.

Required delivery checks: root format/explicit AGENTS/typecheck/lint/frontend tests/bindings/Rust check/test/Clippy/web/license inventories/diff; both QAM output configurations then restored normal; local links/anchors; complete protected blob/diff review; unchanged application job and normal packaging; diagnostic Windows ABI/test/build/static inspection/artifact. Optional hosted macOS/probe suites and manual QAM artifact run remain not run/outside scope. Any missing final evidence is a W2 blocker, not an implicit pass.

## Proposed W3 handoff — do not execute in W2

Use only the exact reviewed delivery artifact/commit/run/executable hash from artifact-identity.json and the final completion report, never a later rebuilt binary with the same name. Download the Actions artifact, inspect its eight files and compare archive/executable SHA256 and size against delivery before seeking W3 authorization. Expected target x86_64-pc-windows-msvc, manifest asInvoker/uiAccess=false, ordinary non-elevated session, no additional runtime monitoring software/driver/service. Keep notices/docs with the executable. No normal application launch or game is needed.

After separate W3 authorization only, proposed PowerShell procedure (substitute the exact delivered hash, use a chosen extracted directory; output redirection overwrites the named file):

```powershell
# Open a normal, non-elevated PowerShell session in the extracted artifact directory.
$expected = '<exact executable SHA256 from reviewed W2 delivery>'
$exe = '.\nepteer-system-snapshot-diagnostic.exe'
$actual = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
if ($actual -ne $expected) { throw 'Artifact hash mismatch; stop for review' }
$identity = Get-Content '.\artifact-identity.json' -Raw | ConvertFrom-Json
if ($actual -ne $identity.sha256) { throw 'Artifact identity mismatch' }
Get-Item -LiteralPath $exe | Select-Object Name, Length
# Confirm size, revision, run, architecture and extracted manifest against delivery.
Get-Content '.\artifact-identity.json'
Get-Content '.\diagnostic.manifest'
# Only after the separate W3 approval:
& $exe --snapshot 1> '.\w3-system-snapshot.json' 2> '.\w3-system-snapshot.stderr.txt'
$diagnosticExit = $LASTEXITCODE
$diagnosticExit | Set-Content '.\w3-system-snapshot.exit-code.txt'
Get-Process -Name 'nepteer-system-snapshot-diagnostic' -ErrorAction SilentlyContinue |
    Select-Object ProcessName, Id
Get-Content '.\w3-system-snapshot.json' -Raw | ConvertFrom-Json |
    Select-Object schema, revision, target, outcome, exit_code, cleanup
```

A direct synchronous console invocation waits for that invocation to return; the process-name check can also reveal separately started same-name processes and does not prove global identity. Preserve JSON/stderr/exit code for review; do not transmit automatically. Expected output/exit meanings are above. If security blocks startup, stop and record the condition; do not elevate, bypass SmartScreen, weaken policy or disable security. Failed startup with no JSON is not acquisition failure evidence. Physical errors may remain unobserved; do not force unsafe target failures.

| W3 ID | Proposed acceptance                       | Evidence required after separate authorization                                                                                       |
| ----- | ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| P01   | Steam Deck LCD / Windows 11 applicability | Manually supplied known model/OS context; no serial inventory                                                                        |
| P02   | Provenance and privileges                 | Matching immutable hash/revision/manifest, non-elevated launch, no UAC                                                               |
| P03   | MEM01–MEM04 plausibility                  | OS-visible/available/derived meanings; exact arithmetic; compare time-aligned Task Manager memory context with source/timing caveats |
| P04   | MEM05 semantics                           | Charge/limit as commit, not resident RAM; Task Manager committed context may share Windows accounting source                         |
| P05   | CPU03 topology                            | Group/core/package membership complete/plausible; do not assume advertised topology is observation                                   |
| P06   | SYS01                                     | System uptime includes sleep/kernel session; Task Manager uptime is a related reference, not independent physical truth              |
| P07   | Partial/error visibility                  | Preserve native/semantic errors, independent successes; unobserved faults marked not observed                                        |
| P08   | Latency/resources/responsiveness          | Separately approved measurement procedure, observed duration/Task Manager process context; no benchmark claim from CI                |
| P09   | Cleanup                                   | Process returns/exits, no resident worker/driver/service, output cleanup consistent with actual observations                         |
| P10   | Privacy                                   | Only specified capability output, no identities/native buffers                                                                       |
| P11   | Repeatability                             | Separately approved finite manual observations with timing context; no general polling/stress loop                                   |
| P12   | Sleep/resume                              | Separately authorized before/after observations, kernel-session/Fast Startup context; no inferred reboot cause                       |

Task Manager comparisons can share native accounting and differ in units, caching and observation time; agreement is corroboration, not universal independent physical truth. W3 still cannot admit production; W4 requires separate approval after physical evidence and budget review.

## Exactly one recommended next action

After complete W2 validation/artifact evidence: **Review and complete the W2 implementation PR, merge it, verify successful actual post-merge main CI, then separately authorize W3 — Steam Deck Physical Acceptance (P2) using the exact reviewed and verified diagnostic artifact.** If final native correctness/build/artifact evidence is unresolved, resolve that W2 blocker before progression. No PR/merge/W3/W4 is performed automatically.
