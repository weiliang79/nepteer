# Windows hardware acceptance

## Current policy — CI Optimization 01

[CI Optimization 01 decision and acceptance record](decisions/ci-optimization-01-streamline-desktop-ci.md) supersedes earlier routine runner requirements prospectively. Desktop CI (`.github/workflows/ci.yml`) now requires one Windows application job, `validate (windows-latest)`, with full tests, NSIS packaging, extracted asInvoker/uiAccess=false manifest verification, normal diagnostic exclusion and license inventories. Existing historical CI records retain their original scope.

macOS remains a supported development environment with local Mock behavior and all applicable local checks. Hosted **Optional macOS Validation** (`macos-validation.yml`, `macos-26-intel`) and **Optional HWiNFO Probe Validation** (`hwinfo-probe-validation.yml`, Windows) run only on explicit `workflow_dispatch`. Neither is automatically required for unrelated milestones. Consider them for macOS/cross-platform changes, probe source/dependency changes, compatibility issues or an explicit maintainer request. Report unexecuted optional suites as not run/outside scope.

After default-branch registration, use Actions → the exact optional workflow name → Run workflow → select the intended code branch/ref. Alternatively use `gh workflow run macos-validation.yml --ref <code-ref>` or `gh workflow run hwinfo-probe-validation.yml --ref <code-ref>`. New optional hosted execution is deferred before registration; prior jobs do not prove relocated workflow execution. Dispatch authorizes build/synthetic validation only, never hardware acquisition. No HWiNFO mapping/parser, monitoring execution, driver or physical sensor testing is authorized. Existing manual QAM diagnostic workflow and its exact ref restrictions remain unchanged.

Future milestones retain relevant local and standard application checks, exact-commit Windows Desktop CI, packaging, manifests, diagnostics and license inventories; physical Windows acceptance applies when behavior warrants it. Do not automatically require hosted macOS packaging or unrelated standalone probe tests. Historical totals are 199 frontend + 121 Rust application = 320 application tests, plus six optional standalone synthetic CLI tests = 326 when all suites run, with two intentionally ignored exporters. Do not report historical totals as new results.

Step 6D historical Decision C remains correct under its original architecture. [Step 6D.1 research](decisions/step-6d1-hardware-monitoring-architecture.md) selects **Decision B — Credible architecture, conditional feasibility** for an optional isolated .NET monitoring helper with an ordinary-user main application. LibreHardwareMonitorLib 0.9.6 / official PawnIO 2.2.0 / embedded modules 0.2.2 are researched candidates, not adopted dependencies. Driver security/provenance, protection compatibility, minimum CPU initialization, failure semantics, intended-client authentication and complete consumer licensing remain gates. No prototype or physical execution is authorized. Production CPU/GPU temperature and measured fan RPM remain unavailable with false capabilities; asInvoker/uiAccess=false, v0.5.0-alpha.2 and all battery/controller/lifecycle contracts remain unchanged.

## Current milestone — W3.1A.2 standalone resource screening and harness completion

The owner approved [Version 0.3 and W3.1A.2](decisions/w31a2-p08-resource-screening-and-harness-completion.md) before physical resource measurements. Verified W3.1A.1 PR #41 merged at `0b5c8c32ef67187cc0c67a948236c4af9080b0a4`; actual main-push CI [47755130440](https://github.com/weiliang79/nepteer/actions/runs/47755130440) passed. Reviewed feature and starting-main tree `9566f06c8eda3b9fef9163a6da2bfb8605b41c77` match exactly; no intervening changes.

Version 0.3 is **coarse standalone screening**, not precise actual CPU-duration assurance: per invocation latency target/ceiling 50/100 ms; returned user+kernel CPU target/ceiling 25/50 ms (250000/500000 native 100 ns ticks); positive native cycles with no numerical ceiling; lifetime peak working set target/ceiling 8/16 MiB (8388608/16777216 bytes). Peak commit uses the same supplementary memory limits. Targets are desirable, ceilings inclusive and independent per sample. Returned-zero CPU with positive cycles is eligible with explicit precision qualification, never zero CPU consumption. Complete valid reports and confirmed zero remaining owned children are mandatory.

The unapproved reference-workload/cycle-ceiling/calibration proposal is superseded prospectively. Historical W3.1A/W3.1A.1 decisions and evidence remain unchanged. The existing isolated Rust workspace now implements fixed W2 identity checks, retained-handle accounting, restricted standard-handle inheritance, bounded original stdout/stderr preservation, separate timeout/cleanup outcomes and an external exact-integer evaluator. Controlled Windows validation has passed; exact-final CI and independently verified artifact provenance accompany delivery and are required for readiness. No original W2 execution occurs here. Synchronous native calls/exceptional cleanup have no hard total deadline guarantee; CPU precision and standalone-versus-production limitations remain explicit.

A proposed complete W3.1B procedure has exactly five explicit one-shot measurements, no calibration/loop/retry. Review/merge and separate owner authorization are required before physical execution. W3.1C independently assesses actual evidence and P08; **P08, full W3 and W4 remain unresolved/gated**. Preserve production, W1/W2, battery/controller/QAM/lifecycle, ordinary privileges, manifests, version and all backend rights/trust/physical/control requirements. Commit/push and opt-in controlled Windows CI are authorized on `feat/w31a2-resource-screening-harness-completion`; no automatic PR, merge or release.

Exactly one recommended next action: **Review W3.1A.2 implementation, policy, artifact and procedure; after merge and verified actual main CI, separately authorize W3.1B.**

## Historical W3.1A.1 — CPU evidence and harness admission review

The [W3.1A.1 decision record](decisions/w31a1-p08-cpu-budget-and-harness-completion.md) follows verified W3.1A PR #40, merge `29945ce0086e0921ddaebcee592056e4f3d1381c`, and successful actual main-push [CI 47742215207](https://github.com/weiliang79/nepteer/actions/runs/47742215207). The reviewed feature and starting-main trees match exactly. The [historical W3.1A partial investigation](decisions/w31a-p08-resource-measurement-harness.md) and its verified original evidence remain unchanged.

**Partial CPU methodology: no physical harness or reference executable is admitted.** Native cycles distinguish the tested bounded work levels; conventional CPU-time effective precision remains unestablished. Step 6I does not mandate the provisional 5/10 ms thresholds, but a stable synthetic workload does not itself justify a maximum W2 CPU allowance. No independently justified reference workload, multiplier or calibration variability limit is established; no target-specific CPU ceiling is known. The combined CPU-time/cycle method remains a candidate requiring budget resolution.

The isolated test-only workspace preserves retained-handle peak working-set experiments, adds exact CPU characterization and replaces blocking line handshakes with deadline-checked controlled pipe pumping. Individual synchronous native calls and exceptional cleanup have no hard total deadline guarantee. Physical identity enforcement, arbitrary-output capture and complete exceptional ownership remain unimplemented; there is no W3.1B executable artifact or physical CLI. Production and W1/W2 behavior/dependencies remain unchanged.

Numerical latency/memory proposals remain unapproved. Reference calibration, budget review/freeze, separate W2 acceptance authorization and W3.1C independent assessment must remain distinct. No live W2 acquisition or physical calibration occurs here. **P08, full W3 physical acceptance and W4 remain unresolved.** Preserve all backend rights/trust/physical/control gates and battery/controller/QAM/lifecycle contracts. Commit/push and opt-in fixture CI on `feat/w31a1-cpu-budget-harness-completion` are authorized; no automatic PR, merge or release.

Exactly one recommended next action: **Review and specify the independently motivated CPU-work allowance and calibration variability requirement before admitting a physical harness.**

## Historical W3 — Physical acceptance evidence (P2)

The [W3 assessment and evidence ledger](decisions/w3-steam-deck-physical-acceptance.md) independently reviews the owner's December 7, 2026 Steam Deck LCD / Windows 11 evidence: all 43 archive members and both separate screenshots, ten successful native reports, 70 valid capability observations and 40 successful acquisition families. Exact memory arithmetic, single-group topology, uptime progression and fresh standalone acquisition after owner-attested sleep/resume are corroborated. W2 [PR #38](https://github.com/weiliang79/nepteer/pull/38) merged at `9665807c72afee900048814da0e68bdaa90bc6ab`; actual main-push [Desktop CI 47670369046](https://github.com/weiliang79/nepteer/actions/runs/47670369046) succeeded. Its tree equals reviewed diagnostic source `b41e1287a859bfdcb946138bba420d9232be05ca`.

**Qualified evidence closure only: full physical acceptance and W4 readiness remain incomplete.** Ten P01–P12 requirements are established within observed scope; P07 records successful-path visibility with physical faults not observed; P08 is partial because precise CPU consumption and peak working set remain unestablished. Eight direct invocations average 15.7726 ms; this selects no polling interval or production resource budget. Original evidence remains private and is identified by hashes in the ledger; it is not committed.

W3 is documentation/evidence assessment only. No additional physical testing or diagnostic execution is authorized. Production MEM01–MEM05, CPU03 and SYS01 remain unavailable; WindowsDiagnosticV1 is diagnostic-only and W1 registration remains `cfg(test)`. Preserve independent domain ownership, all battery/controller/QAM/lifecycle contracts, dependencies, workflows, manifests, ordinary privileges, v0.5.0-alpha.2 and every thermal/cooling/APU/GPU/FPS/control licensing, trust and physical gate. Existing W2 standalone source and historical records remain unchanged. Branch: `docs/w3-steam-deck-physical-acceptance`; commit/push and unchanged ordinary exact-ref Desktop CI are authorized; PR creation/merge/release and W4 are not.

Exactly one recommended next action: **Review this documentation branch; after review/merge and successful actual post-merge main CI verification, separately authorize a narrowly scoped P08 resource-evidence follow-up with an approved measurement method and budgets. Resolve that gate before separately assessing and authorizing W4.**

## Historical W2 — Native system snapshot diagnostic (P1B)

[W2 implementation and acceptance record](decisions/w2-native-system-snapshot-diagnostic.md) documents the standalone Windows x64 diagnostic for MEM01–MEM05, CPU03 and SYS01. W1 merged in PR #37 at `e36755c95a808ee04684fe9f192640a5c9c94643`; actual main-push Desktop CI `47663639646` succeeded. Branch: `feat/native-system-snapshot-diagnostic`.

The independent `tools/system-snapshot-diagnostic/` target includes W1 directly, with a distinct WindowsDiagnosticV1 source and one diagnostic owner. Production registration remains `cfg(test)`; battery, IPC, bindings, frontend, privileges and application dependencies stay unchanged. Build/test/package only: **no live acquisition or physical acceptance in W2**. All seven capabilities remain unavailable in production pending separately authorized W3 and W4. The README.txt in that directory documents explicit invocation, JSON schema and exit codes.

Desktop CI retains its existing application job and adds only an opt-in manual `build_system_snapshot_diagnostic=true` job on main/the exact W2 branch. It builds and tests fixtures, verifies the actual x64 manifest/imports, and uploads a separate diagnostic artifact without invoking acquisition. Existing optional and QAM workflows remain unchanged/not run. Commit/push and exact-commit CI/artifact verification are authorized; PR creation/merge and W3/W4 are not.

Exactly one recommended next action: **Review and complete the W2 implementation PR, merge it, verify successful actual post-merge main CI, then separately authorize W3 — Steam Deck Physical Acceptance (P2) using the exact reviewed and verified diagnostic artifact.** Resolve any genuine W2 blocker first.

## Historical W1 — System snapshot contracts (P1A)

[W1 implementation and acceptance record](decisions/w1-system-snapshot-contracts.md) covers original Rust contracts and synthetic validation for MEM01–MEM05, CPU03 and SYS01. Step 6I merged in PR #36 at `cb1dc716bd8745be5449f280cbbf19d4e7bde239`; actual main-push Desktop CI `47643921309` succeeded. Branch: `feat/system-snapshot-contracts`.

The isolated `apps/desktop/src-tauri/src/system_snapshot/` module is registered only under `cfg(test)`. No native acquisition, production metric, diagnostic executable, dependency, workflow, battery, IPC, generated binding, frontend or privilege change is authorized. Production memory, CPU topology and system uptime remain unavailable. Existing battery/Mock/controller/lifecycle contracts and all independent backend gates remain unchanged. Run focused tests with `cargo test -p nepteer --lib system_snapshot --locked`, plus current application regressions; dispatch unchanged Desktop CI on the exact final branch commit. Optional hosted suites remain not run/outside scope. Commit/push is authorized; PR creation/merge and W2 are not.

Exactly one recommended next action: **Review and complete the W1 implementation PR, merge it, verify successful actual post-merge main CI, then separately authorize W2 — Ordinary-User Native System Snapshot Diagnostic (P1B).**

## Historical Step 6I — Architecture only

The [unified hardware provider architecture](decisions/step-6i-unified-hardware-provider-architecture.md) selects **Decision C — Unified application-facing contracts with independent provider domains** (Alternative C in that record). Rust owns authoritative domain state, eligibility, source identity, validity and bounded publication. Battery, system snapshots/CPU intervals, GPU accounting/vendor sessions, CPU thermal, cooling, APU and presentation retain independent acquisition, timing, resources and failure boundaries. Monitoring and control have separate authority. No backend is adopted or implemented.

Verified Step 6H predecessor: [merged PR #35](https://github.com/weiliang79/nepteer/pull/35), squash `4da07e97de8fd5bfa4b9d4a165a988d3265787ed`, successful actual [main push Desktop CI 47616454969](https://github.com/weiliang79/nepteer/actions/runs/47616454969), one Windows job/all 27 recorded steps successful. Reviewed `b0c2feb94fab1ebc8cfdc1f67a8ccc7a3d18c4ba` and squash/current starting origin/main trees equal `b50ecaa51e324fbfc092a392e9de0fce9683cf95`; no intervening changes. Branch `research/unified-hardware-provider-architecture` starts directly from that baseline. Predecessor CI is separate from final Step 6I delivery.

Preserve every Step 6C battery admission/identity/cache/scheduler/handoff/visibility/epoch/generation/manual/AC/charge/Mock contract, both lifecycle corrections, QAM/input/window behavior, ordinary privileges, asInvoker/uiAccess=false and v0.5.0-alpha.2. Production CPU/GPU temperatures and measured fan RPM remain unavailable/capabilities false; no new system/FPS/frame-time metric or hardware control is enabled. Historical decisions and screenshot bytes remain unchanged.

Step 6G Decision A remains narrow to MEM01–MEM05/CPU03/SYS01 future snapshots. Step 6H Decision B remains conditional official PresentMon v2.6.1/API3.4 shared-service preference, PresentData secondary and pinned CLI diagnostic reference; process lifetime/stream attribution, independent collection/publication and unresolved G13 loss/continuity stay mandatory. CPU/PawnIO, ADLX, cooling and APU rights/trust/physical/control gates remain independent. No automatic fallback weakens privileges, semantics, rights or safety. Research and future acceptance specifications are not physical results.

Step 6I authorizes documentation, existing regressions, commit/push and exact-ref ordinary Desktop CI only. No production code/models/bindings/IPC/UI/provider/scheduler/dependency/lockfile/workflow/version change, candidate prototype/build/loading/execution, hardware/ETW/process inventory, service/driver installation/start, control/security change, benchmark, agreement acceptance, upstream contact or automatic PR/merge. Optional hosted suites remain not run/outside scope.

The roadmap uses local work-package names, not new global step numbers: W1 synthetic system snapshot contracts → W2 standalone native diagnostic → W3 physical acceptance → W4 production slice; each requires separate authorization. Independent ordinary telemetry need not wait for privileged candidates. W5 interval/GPU/context slices and W6–W8 conditional backends/privileged monitoring/control retain their own gates.

Exactly one recommended next action: **Review and complete the Step 6I architecture PR; merge it, verify successful actual post-merge main CI, then separately authorize W1 — System Snapshot Contracts and Synthetic Validation for MEM01–MEM05, CPU03 and SYS01.** No subsequent package starts automatically.

## Historical Step 6E — Cooling architecture research

The [Steam Deck cooling architecture decision](decisions/step-6e-steam-deck-cooling-architecture.md) selects **Decision B — Credible but conditional**. Preferred conditional measured system-fan RPM architecture: an original narrow UMDF 2 device-specific driver in the legitimate Valve ACPI device stack, consumed by an ordinary-user standalone native process. Valve source distinguishes measured RPM, requested target and fan fault; exact Windows VLV0100 binding/firmware, signing/distribution, rights/trust, validity/freshness and monitoring-only ownership preservation remain gates. KMDF is secondary if actually required. No existing additional-driver-free Windows fan API or acceptable official Jupiter PawnIO cooling module is established. Generic EC access lacks target semantics and Windows/firmware arbitration; SDT/HC InpOut paths are reference-only and unsuitable for adoption.

Manual control and custom fan curves remain **blocked** by ownership, operating-domain, validated thermal-input and restoration/abnormal-failure prerequisites. Source-visible normal EC-return attempts do not establish independent restoration or a firmware watchdog. Monitoring and control are independent; no candidate is adopted and no driver/consumer/prototype is implemented, compiled, installed or executed. M01–M24/S01–S24 are future specifications, not executed acceptance tests.

Verified predecessor: [merged PR #31](https://github.com/weiliang79/nepteer/pull/31), squash `d0213457ef5906fd86adf5772cf9e00ad927a3a9`, actual successful [main push Desktop CI 47490891489](https://github.com/weiliang79/nepteer/actions/runs/47490891489), one Windows job/all 27 steps successful. Reviewed `36a47bacbae1a9736289e8aa474d55abb8cd273e` and squash trees both equal `5d4c59182caef14566f85dac7122e5287745ffb6`; no intervening main changes at branch creation. Branch `research/steam-deck-cooling-architecture` starts directly from verified origin/main. Final research SHA/CI/artifact are delivery evidence, distinct from predecessor evidence.

[Step 6D.1D](decisions/step-6d1d-native-cpu-thermal-alternatives.md) remains Decision B for the independent original PawnIOLib/restricted PawnIO/PawnPP/signed AMDFamily17 CPU thermal graph; ADLX 1.1.0.44 remains the independent conditional GPU candidate under 6D.1C. Neither supplies validated custom-curve inputs or system-fan attribution. Historical 6D C, 6D.1/1A/1B/1C B, corrected CPU-only screenshots and unsent licensing/provenance questions remain unchanged. CPU/GPU temperatures and measured fan RPM stay unavailable/capabilities false. Preserve all battery admission/identity/cache/scheduler/visibility/epoch/generation/freshness/AC/charge/Mock contracts, ordinary privileges, asInvoker/uiAccess=false and v0.5.0-alpha.2.

User-approved research-first sequence: **6D.1D CPU thermal → 6E cooling → 6F APU power/performance → 6G ordinary-user system performance → 6H FPS/frame-time → 6I unified provider architecture**. Each later milestone needs separate authorization. Proposed 6D.2–6D.4 implementation/physical stages and P1A/P1B/P2/P3 are deferred pending research consolidation and applicable gates. P0 authorizes static research/documentation/application regressions only: no hardware/ACPI/EC/register/kernel-memory access, driver/module/runtime/cooling execution, candidate compilation, consumer/binding/dependency/helper/prototype, control/ownership/thermal changes, security/privilege change, agreement acceptance, upstream contact or legal commissioning. No production/CI change or automatic PR/merge.

Exactly one recommended next action: **Review and complete the Step 6E research PR; after merge and successful actual post-merge main CI verification, separately authorize Step 6F — APU Power and Performance Control Research.** Carry cooling ownership/restoration/arbitration, driver signing/trust and CPU/ADLX rights/physical prerequisites into consolidated review; do not repeat equivalent source surveys or begin later work automatically.

## Historical Step 6D — CPU temperature feasibility reassessment

**Decision C — No suitable acquisition path established.** The [focused research and acceptance record](decisions/step-6d-cpu-temperature-feasibility.md) traces SDT 0.7.4 CPU_T through LHM 0.9.1's matching Core (Tctl/Tdie) sensor to Ring0 PCI access, including selection writes and monitoring-driver initialization. The CPU name match avoids the GPU-specific mismatch, but does not establish safe read-only ordinary-user acquisition. Physical semantics, actual runtime path, freshness and complete consumer provenance/licensing remain qualified. No CPU implementation is authorized.

Verified [PR #24](https://github.com/weiliang79/nepteer/pull/24) merged at `ce2eedf9ffb06936246e9a31fc178b69c33d70cc`; actual main push [Desktop CI 47153780026](https://github.com/weiliang79/nepteer/actions/runs/47153780026) succeeded on that SHA. Reviewed feature/squash trees match exactly, with no intervening main changes. Research branch: `research/cpu-temperature-feasibility` from verified origin/main.

Step 6C battery work is complete. User-reported Steam Deck LCD / Windows 11 acceptance at `cd8e0ba3ac1e5297c1d17120cff8d87633a0a145`: **B01–B14: 14 passed, 0 failed, 0 not observed**, including conditional B06. Valid 93% with Unknown charge state conforms to conservative conversion; raw Windows flags and charging policy remain unverified. This supersedes historical pending summaries without changing historical decisions or evidence.

Step 6D has no hardware acceptance procedure or new executable. Do not run monitors, change driver options/fan profiles, query sensors or repeat screenshots/hashes. The earlier B01–B14 checklist below is historical; completed user acceptance supersedes its pending wording.

Preserve the entire Step 6C battery contract: two actual power slots/zero waiters, one-shot zero-wait identity, one scheduler/five seconds after completion, one outstanding automatic operation/zero backlog, one unacknowledged result per consumer, visibility/epochs, foreground priority, both lifecycle corrections and native/renderer fences. All source/bindings/dependencies/permissions/manifests/workflows and v0.5.0-alpha.2 remain unchanged. GPU and measured fan remain deferred; screenshots and historical research remain unchanged. Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh remain.

Exactly one next action: **Review and merge the documented blocked conclusion through a research PR, keeping production CPU temperature unavailable until genuinely new evidence warrants reconsideration.** Do not open/merge the PR automatically or begin Step 6D.1, 6E, 6F or physical testing.

## Historical Step 6C.3 — Battery power source and charge-state clarity

Step 6C.3 exposes the already acquired Windows ACLineStatus independently of charge state. The [implementation and acceptance record](decisions/step-6c3-battery-power-source-clarity.md) selects authorized Alternative B: one new PowerSource enum and required Snapshot `powerSource` field (`offline`, `online`, `unknown`), synchronized generated bindings and shared Dashboard/QAM text. AC 0 maps Offline, 1 Online, all other bytes Unknown; acquisition failure yields Unknown. Existing percentage, charge-state, status and issue conversion remains unchanged. Online power does not prove active charging; 95% may truthfully show **Plugged in · Charging state unknown**. NoBattery uses literal external-power text and no charging claim.

Verified [PR #23](https://github.com/weiliang79/nepteer/pull/23) squash baseline: `feb99f43560a4047d729344f999e442a5d59a33f`; actual successful main push [Desktop CI 47086266309](https://github.com/weiliang79/nepteer/actions/runs/47086266309). Reviewed feature and squash trees match exactly; no intervening main changes. Branch `feat/battery-power-source` starts from verified origin/main. No PR is opened or merged automatically; Step 6C.3 physical testing remains separately authorized.

Step 6C.2 user-reported Steam Deck LCD / Windows 11 acceptance is complete: tested commit `63772b0d233a6709ddac87033555e9e7d40aeb32`, **W01–W14: 14 passed, 0 failed, 0 not observed**. This supersedes historical pending summaries below without rewriting historical evidence. The 95%/Unknown observation while physically connected conforms to the conservative contract; exact Windows flags and charging-policy explanation remain unverified. Final same-commit [feature CI 47067204744, attempt 2](https://github.com/weiliang79/nepteer/actions/runs/47067204744) succeeded after a hosted Windows runner communication interruption; no precise root cause is asserted.

The additive required field changes the complete Snapshot schema; strict external consumers/old fixtures may need updating. All existing fields and meanings, get_telemetry invocation, automatic event envelope and byte-identical separate automatic transport declarations remain. Manual and automatic results replace power/battery/time together; pending work retains display, failure marks the whole retained Snapshot previous, and new Unknown replaces known power. Stale events cannot contaminate newer manual/Mock results. Mock adds simulated Offline with its original samples and no host power read or periodic update.

Preserve C01–C29 and R01–R45, including both lifecycle corrections: one native scheduler, five seconds after completion, one outstanding automatic operation, zero backlog, one unacknowledged event per consumer, visibility/epochs and foreground priority; two job-owned power slots/zero waiters; one-shot zero-wait identity. Production scheduler/coordinator/automatic transport are unchanged. Five seconds is not a response deadline; scheduling cancellation is not native cancellation or bounded shutdown. Preserve controller/HID, focus/navigation, preferences, unsupported production sensors, permissions/capabilities, dependencies/lockfiles, CSP/manifests/installer privileges, v0.5.0-alpha.2, historical research/screenshots and exact-true/manual-only Slow Refresh. Only the exact feature branch is added to ordinary CI; runner matrix/concurrency/manual authorization remain unchanged. No sensor research, new acquisition, notification API, charging control or hardware execution.

Exactly one next action: **Review the Step 6C.3 implementation and CI evidence before authorizing Steam Deck LCD / Windows 11 hardware acceptance.**

## Step 6C.3 future Windows acceptance

Prepared for later explicit authorization only; no Step 6C.3 physical test has run. Use the reviewed normal Windows x86_64 artifact and record its exact commit/CI/artifact URL, Steam Deck LCD / Windows 11 context and each result as Passed, Failed or Not observed. The QAM uses spaces before `%`, with the independent state line underneath; Dashboard adds Windows power status and QAM adds Read only. Retrieval time is the Snapshot's assembly time, not a proven sensor measurement time.

| ID  | Later user action                                                                | Expected result                                                                                                    |
| --- | -------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| B01 | Launch reviewed normal artifact                                                  | Initial LIVE WINDOWS reading and independent power-source text                                                     |
| B02 | Observe ordinary charger connection                                              | Plugged in if Windows reports online power; charging state stays independent                                       |
| B03 | Safely disconnect charger once during normal use                                 | On battery if Windows reports offline and battery is available                                                     |
| B04 | Reconnect normally                                                               | Power-source presentation updates on an accepted automatic Snapshot                                                |
| B05 | Observe ordinary active charging                                                 | Charging when the existing conversion reports it; connection alone is insufficient                                 |
| B06 | If naturally encountered, observe connected power below 100% with Unknown charge | Plugged in · Charging state unknown if Windows reports online; otherwise record actual text. Not observed is valid |
| B07 | Inspect Dashboard and QAM                                                        | Consistent independent state semantics; source/time truthful; readings may complete at different foreground times  |
| B08 | Leave visible over multiple automatic cycles                                     | Accepted readings without recurring loading flash; unchanged percentage is valid                                   |
| B09 | Use manual Refresh in both consumers                                             | Existing fresh foreground behavior, no duplicate activation or focus theft                                         |
| B10 | Switch Mock and back to Automatic                                                | MOCK DATA, 78%, On battery · Discharging; then live Windows restored                                               |
| B11 | Hide/reopen QAM; minimize/restore Dashboard                                      | Existing genuine-opening focus, epoch/visibility and immediate restoration behavior                                |
| B12 | Voluntarily focus controls; use reviewed desktop controller navigation           | Same control order, expansion and focus; no new navigation target. No active game                                  |
| B13 | Inspect preferences and unsupported metrics                                      | Theme/unit synchronization preserved; live CPU/GPU/fan unavailable, no hardware controls                           |
| B14 | Inspect normal QAM and exit                                                      | No Test Slow Refresh or TEST BUILD ONLY label; ordinary exit                                                       |

Do not intentionally drain the battery, repeatedly stress the connection, change firmware/thresholds, force WMI faults, install diagnostics/drivers or run stress/monitoring tools. Do not require Windows to report Charging because a charger is attached, or require the prior 95% condition. B06 is conditional; record Not observed when absent. Routine observations cannot establish exact native read cardinality, one-shot identity, cancellation or worst-case latency; use synthetic evidence for those invariants.

If text says Power source unknown while physically connected, record physical connection, displayed power state, charge state, percentage, retrieval time and any previous-reading/failure marker separately. Unknown does not reveal which raw byte was returned; no new raw diagnostic is exposed. A stale previous reading is not newly verified Windows power. Record what was visible without inferring flags, firmware policy or cause.

## Historical Step 6C.2 — Automatic battery telemetry refresh

Step 6C.2 implements visibility-aware automatic refresh of existing Windows battery telemetry. The [decision and acceptance evidence](decisions/step-6c2-automatic-battery-telemetry-refresh.md) select one native scheduler, a five-second delay after completion, one outstanding automatic operation and zero automatic backlog. The user explicitly approved one interest command, one targeted result event, one exact command permission for the existing main/QAM consumers and separate transport bindings. Existing Snapshot, `get_telemetry` and existing generated bindings remain unchanged. Step 6C.2 physical acceptance remains separately authorized; do not execute hardware testing or merge automatically.

Verified baseline: [PR #22](https://github.com/weiliang79/nepteer/pull/22) merged at `c94013d919b4fbddbf43091bfebfa15d4c993042`, with successful main push [Desktop CI 47015112058](https://github.com/weiliang79/nepteer/actions/runs/47015112058). Branch: `feat/automatic-battery-refresh`. No intervening main changes; reviewed Step 6C.1 implementation tree matches the squash. Final implementation CI/packaging/artifact evidence is recorded in the delivery and PR; baseline CI is not new implementation evidence.

The user reports Step 6C.1 H01–H13: **13 passed, 0 failed, 0 not observed**, on Steam Deck LCD / Windows 11 at tested commit `9fdcc490df28622225b972f690738200970a853d`. Model Unavailable with other information correct and no automatic percentage increment while charging conform to that contract. This supersedes historical pending-acceptance summaries below; no historical matrix is rewritten. Model investigation stays closed. Step 6C.2 has no physical acceptance result yet.

Dashboard battery-section interest and native visible/not-minimized state are required; QAM needs interest plus native visibility/current epoch. Neither requires Dashboard keyboard focus. Both visible consumers share one actual automatic result and its original retrieval timestamp. Hidden/inactive consumers stop periodic acquisition. Mock/non-Windows Auto never receive periodic Windows reads. Quiet updates retain display/control/focus continuity; completed failure marks retained data previous, while explicit unknown/no-battery/error snapshots replace old values. Manual reads stay fresh and usable; old automatic delivery is fenced. One unacknowledged event per consumer prevents a stalled renderer accumulating results.

This narrowly supersedes Step 6C.1's polling prohibition for eligible visible Windows battery consumers. Preserve two power slots/zero admission waiters, one-shot zero-wait WMI identity, checked native generations, battery conversion, Mock samples, unsupported production CPU/GPU/fan, controller/HID/preferences, dependencies/lockfiles, CSP/manifests/installer privileges, v0.5.0-alpha.2 and exact-true/manual-only Slow Refresh. Only `feat/automatic-battery-refresh` is added to ordinary CI; `macos-26-intel`, concurrency and manual diagnostic authorization are unchanged. Scheduler cancellation stops future scheduling/delivery interest; it does not cancel native work or bound total shutdown. Historical sections below retain their original scope and evidence.

## Step 6C.2 future physical acceptance checklist

**Pending separate authorization. Do not execute during implementation.** Later use only the reviewed normal Windows x86_64 artifact for the exact implementation SHA, on Steam Deck LCD / Windows 11 under the ordinary user. Record Pass / Fail / Not observed against each row. Step 6C.1's user-reported 13/13 result does not cover this new behavior.

| ID  | Later user action                                                   | Expected result                                                                                      | Current status |
| --- | ------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- | -------------- |
| W01 | Launch the reviewed normal artifact                                 | v0.5.0-alpha.2; initial LIVE WINDOWS battery reading                                                 | Pending        |
| W02 | Leave Dashboard visible while charging normally                     | Retrieval updates; whole percentage changes when Windows reports a change, without Refresh           | Pending        |
| W03 | Safely connect/disconnect the charger                               | Later accepted snapshot shows Windows-reported charge state                                          | Pending        |
| W04 | Open QAM and leave it visible                                       | Battery updates automatically while native QAM remains visible                                       | Pending        |
| W05 | Keep Dashboard and QAM visible together                             | Both display normal current readings without duplicate UI activity                                   | Pending        |
| W06 | Observe several refresh cycles                                      | No recurring loading flash or disappearing/remounted controls                                        | Pending        |
| W07 | Activate manual Dashboard and QAM Refresh                           | Immediate explicit read; normal busy/duplicate-activation behavior                                   | Pending        |
| W08 | Select Mock, then Automatic                                         | Selector remains usable; deterministic 78% Mock/source; live Windows restored without fallback       | Pending        |
| W09 | Hide and genuinely reopen QAM                                       | Fresh opening read; no late old-epoch replacement                                                    | Pending        |
| W10 | Voluntarily focus a control during a periodic completion            | No focus theft, section collapse or unsolicited activation                                           | Pending        |
| W11 | Check theme/unit synchronization and reviewed controller navigation | Existing settings, DOM focus/order, desktop-only/pass-through and press-edge-only behavior preserved | Pending        |
| W12 | Inspect live unsupported metrics                                    | CPU/GPU temperatures and measured fan RPM unavailable; no new controls                               | Pending        |
| W13 | Inspect the normal QAM                                              | No TEST ONLY / Slow Refresh control                                                                  | Pending        |
| W14 | Exit normally                                                       | Existing ordinary exit/controller/shortcut behavior                                                  | Pending        |

Battery whole percentages may remain unchanged for several cycles. Absence of an increase within five seconds is not proof of failure; use truthful retrieval/status and actual Windows-reported changes. Five seconds is scheduling policy, not a native-response deadline. Visibility suspension and duplicate-native-read cardinality are supported by deterministic synthetic tests, not inferred from screenshots. Do not install monitors, force WMI failures, disable services, modify drivers or stress hardware. No new physical test is requested or authorized here.

## Historical Step 6C.1 — Battery telemetry resilience implementation

Step 6C.1 implements merged Step 6C Decision A. The [implementation record](decisions/step-6c1-battery-telemetry-resilience-implementation.md) maps C01–C29 to deterministic native/IPC/React evidence and records validation separately from physical acceptance. Baseline: PR #21 squash `fd199ae9f4b1b117d96dae0e4bfa3fa2c6284de2`, successful [post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/46885445502). Branch: `feat/battery-telemetry-resilience`; no automatic merge.

One application-managed coordinator serves both windows and every Windows provider. Two power permits are reserved before executor submission and remain owned by actual operations after caller abandonment or provider changes. Excess Windows requests fail `Telemetry is busy; try refreshing.`; Mock bypasses Windows admission. One dedicated, lazily launched identity thread consumes the session's sole attempt. Snapshot assembly observes identity without waiting. Ready metadata is bounded to 1024 UTF-8 bytes per field and reused only for Windows; empty/failure is terminal until restart. No battery cache, retry timer, polling or persistent identity state.

Checked internal provider generations reject stale success and failure while renderer request fences remain authoritative for same-provider ordering. Shutdown closes admission/publication and detaches identity without joining; existing controller/QAM cleanup barriers remain. Native WMI cancellation, cleanup while blocked, a battery latency maximum and bounded total shutdown are not established. Physical Steam Deck LCD / Windows 11 acceptance remains pending separate authorization.

The explicitly approved frontend amendment keeps the existing provider selector available during pending work so Mock can be chosen; manual Refresh remains disabled while loading. Late Windows responses cannot overwrite the newer request. The Dashboard notice now explains that Refresh reads battery again while device information may remain unavailable for the session. Layout, options, QAM production code and preferences are unchanged.

Public IPC/DTOs/bindings, dependencies/lockfiles, battery conversion, mock samples, unsupported production CPU/GPU/fan, controller/HID, permissions/manifests, installer privileges, version and manual workflow authorization are unchanged. Only this exact branch is added to ordinary CI. After hosted arm64 capacity cancelled macOS CI before execution, the user separately approved the sole matrix-label change from `macos-latest` to `macos-26-intel`, keeping all validation/packaging steps identical. Native CI now covers macOS x64; additional local macOS ARM packaging passed. Step 6B remains closed; corrected screenshots confirm CPU-labelled temperatures and no GPU temperature. Preserve Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh, restoring normal output after checks. Historical milestone restrictions below retain their original scope.

Exactly one recommended next action: **Review the Step 6C.1 implementation and its CI evidence before authorizing Windows hardware acceptance.**

## Step 6C.1 future physical acceptance checklist

**Pending separate authorization. Do not execute as part of implementation.** Use only the reviewed normal Windows x86_64 artifact, under an ordinary user on Steam Deck LCD / Windows 11. No WMI service changes, forced hangs, driver changes or fault injection.

| Required user-observable check                | Expected result                                                                                                   |
| --------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Install/launch normal artifact                | No new administrator requirement; version remains v0.5.0-alpha.2                                                  |
| Dashboard startup and repeated manual Refresh | Live Windows battery/source; unavailable remains honest; each refresh reads again                                 |
| Provider selection during a pending read      | Selector stays enabled; Mock starts a new request; manual Refresh stays disabled while loading                    |
| Switch Mock/Auto                              | Existing labeled fixed Mock samples; Windows never silently falls back; outstanding work retains native ownership |
| Open QAM and use manual Refresh               | Battery acquisition/source preserved; busy Refresh remains keyboard-focusable and controller-ineligible           |
| Optional identity later becomes available     | No unsolicited update; a later ordinary request may display manufacturer/model                                    |
| Refresh while moving focus; QAM hide/reopen   | No completion focus theft; reopen reads anew, old response never overwrites it                                    |
| Existing preferences/controller navigation    | Theme/unit synchronization, desktop-only/pass-through and press-edge-only behavior preserved                      |
| Unsupported sensors and diagnostic exclusion  | Production CPU/GPU/fan unavailable; no Slow Refresh test-only control                                             |
| Normal application exit                       | Existing controller/shortcut/QAM cleanup behavior preserved; no new mandatory identity join                       |

**Synthetic guarantees:** C01–C29 cover controlled WMI stalls, blocked cleanup, two power slots, abandonment, provider/request ordering and closure races. See the [implementation evidence](decisions/step-6c1-battery-telemetry-resilience-implementation.md#13-c01c29-acceptance-evidence). These use injected operations, not physical WMI failure.

**Unverified native failure modes:** native cancellation, COM cleanup while blocked, battery/IPC maximum latency, total shutdown under blocked power calls, and every possible real WMI/provider failure remain unproven. Routine physical acceptance cannot establish those guarantees. This checklist grants no new execution permission.

## Historical Step 6C — Battery telemetry resilience design

**Decision A — bounded architecture specified for separately authorized implementation.** The [design and acceptance contract](decisions/step-6c-battery-telemetry-resilience.md) confirms that the current sequential Windows power/WMI snapshot can withhold completed battery data while optional identity has not returned. Proposed Alternative B keeps one session-wide identity attempt on a dedicated thread, zero identity wait, no queued identity work, at most two submitted/running power tasks and no power admission wait queue. A blocked identity operation remains occupied without replacement; subsequent battery reads do not depend on it. One successful normalized Windows identity entry may be reused for the session; failure/empty results stop further identity admission until restart. No battery cache, polling or native cancellation claim.

Research baseline is merged Step 6B.9 / [PR #20](https://github.com/weiliang79/nepteer/pull/20), `9a268a788581905ddb6cfab3b695c3b283c41cbf`, with actual successful main push [Desktop CI 46875001894](https://github.com/weiliang79/nepteer/actions/runs/46875001894). Work on `research/battery-telemetry-resilience`; commit/push validated documentation and only the exact ordinary-CI branch filter. Do not merge automatically. Production implementation, DTOs/bindings, dependencies/lockfiles, permissions, manifests, installer identity/privileges, controller/QAM/preferences and manual diagnostic triggers/refs remain unchanged. A blocked power call and total shutdown remain outside the proposed WMI-isolation guarantee.

Step 6B is closed: corrected screenshots show CPU 65.0°C/63.8°C, no GPU temperature and unavailable fan RPM; earlier successful GPU-temperature claims remain superseded. Preserve Step 6B.9 evidence unchanged. CPU/GPU/fan remain deferred and production null/false. No Step 6B.10, repeated hash comparison, new screenshots, monitor survey, WMI research query, probe or physical execution. Step 6B.2 stays unmerged and is not imported. Preserve Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh, with normal output restored after verification.

Exactly one next milestone: **Step 6C.1, narrowly scoped battery telemetry resilience implementation, only after separate explicit approval**. Its scope is the selected native contract, internal provider-generation fence, minimal truthful Dashboard retry copy and deterministic C01–C29 acceptance tests, without a new wire schema or dependency. Step 6C itself implements none of these. No physical test is authorized.

# Historical Step 6B.9 — GPU display reconciliation; no new physical execution

Branch `research/steam-deck-tools-gpu-temperature-display` starts from merged Step 6B.8 main `491e25e81d1fb42c5970d53821a6240d7a24b917` ([PR #19](https://github.com/weiliang79/nepteer/pull/19)); [baseline CI](https://github.com/weiliang79/nepteer/actions/runs/46858408790) passed on that exact SHA, separately from [successful predecessor-branch CI](https://github.com/weiliang79/nepteer/actions/runs/46157346133). See the [report](decisions/step-6b9-steam-deck-tools-gpu-display-reconciliation.md).

**Decision C — bounded to the inspected ordinary official GPU_T path.** The supplied screenshots reconcile the presentation: CPU is 65.0°C in Detail and 63.8°C in Full; neither displays GPU temperature, and both show unavailable fan RPM. Fan Control v0.7.4 shows Default, `KernelDriversLoaded: False`, blank sensor fields and blank CurrentRPM. The earlier successful-GPU-temperature claim is withdrawn. Compiled `GPU Temperature` versus default `GPU Core` exact-name mismatch and missing-field omission remain established; no applicable rename/fallback or successful physical GPU acquisition is demonstrated. Runtime getter, freshness and standard-user support remain unresolved.

Current screenshot observations are the CPU-labelled temperatures, absent GPU temperature, unavailable fan RPM and Default/False/blank Fan Control fields above. Device context, administrator prompt, installed 0.7.4 and reported match of four files remain user reports; the earlier successful-GPU-temperature claim is withdrawn. The agent inspected supplied images, not the device. Three hashes are exact textual matches; PerformanceOverlay.dll's supplied 63-character string omits F. The report independently verifies the corrected reference against Step 6B.8 and the official archive without claiming a fourth literal match or asking for another comparison. No loaded AMD DLL, runtime getter, sensor object, freshness or standard-user support is established.

Exactly one recommended next action: defer further GPU-temperature investigation and retain unavailable standalone telemetry. The requested three screenshots have been directly inspected and embedded in the decision; no new screenshot, probe, settings change or hardware execution is requested or authorized.

No new sensor diagnostic, hardware execution, fan-mode/driver/configuration change or elevated retry. No third-party implementation is copied/adapted. Production battery, unavailable CPU/GPU/fan, QAM/controller, bindings, dependencies, permissions and installer privileges are unchanged. All standard checks, inventories, standalone synthetic checks, documentation/scope and both QAM modes are required, with normal output restored. Final native CI/packaging/extracted-manifest evidence belongs in the delivery report. Historical text below keeps its original evidentiary context, including earlier pending provenance language.

---

> Current evidence correction: any earlier successful GPU-temperature display claim in the historical material below is superseded by the Step 6B.9 screenshots. The visible temperatures are CPU-labelled; no GPU temperature is confirmed.

# Historical Step 6B.8 — Observation recorded; no new physical test authorized

The [source/privilege report](decisions/step-6b8-steam-deck-tools-gpu-temperature-path.md) preserves the user’s Steam Deck LCD / Windows 11 / Custom APU 0405 / AMD 31.0.21020.1014 observations: GPU temperature is visible in Performance Overlay with Use Kernel Drivers disabled, and launch requests elevation. The user subsequently confirmed installed Steam Deck Tools version 0.7.4; no installed file hashes or successful getter are known. These are user reports, not new agent hardware tests. **Decision D** leaves the observed installation’s exact acquisition chain unresolved. The official overlay elevates unconditionally; its kernel-driver option changes runtime behavior, not the process token. LibreHardwareMonitor 0.9.1 has credible ADL temperature branches, but its `GPU Core` sensor differs from the overlay’s `GPU Temperature` lookup. Ordinary-user ADL support is plausible but unverified (classification B); no GPU-specific administrator requirement is established.

One recommended next investigation: reconcile the installed Steam Deck Tools version/build and four relevant file hashes with official archives and matching immutable source, without launching monitoring or changing settings. No diagnostic implementation or physical execution is authorized. Do not patch Steam Deck Tools manifests, bypass UAC, retry elevated, change driver/tool settings, install drivers/SDKs or run substitute probes. Future original asInvoker/uiAccess=false diagnostic implementation requires separate review/authorization; physical execution requires another explicit authorization after code/artifact review. Existing Windows/macOS CI/packaging/extracted manifests verify unchanged outputs, not ADL target support. Historical checklists below retain their original scope.

---

# Historical Step 6B.7 — No GPU diagnostic or physical execution authorized

The [alternatives decision](decisions/step-6b7-standalone-gpu-telemetry-alternatives.md) is **B — clearance incomplete**. No ADLX, ADL or DXCore diagnostic exists. No hardware query, runtime load/initialization, SDK/driver installation, elevated retry or substitute probe is authorized. New DXCore documentation does not validate this driver or a temperature buffer type. General ADL integrated-GPU support is not Custom APU 0405 certification.

User-reported LCD / Custom APU 0405 / Windows 11 26H2 build 26300.9974 / AMD 31.0.21020.1014 (June 9, 2023) / WDDM 3.1 context is preserved. D3DKMT succeeded but its undisclosed temperature was rejected; no valid reading, no unexpected UAC. No new physical evidence. Existing CI verifies unchanged Windows/macOS packaging and extracted application/blocked-HWiNFO manifests, not sensor compatibility. Future implementation and execution require separate authorization. Proposed Step 6C is battery resilience design with GPU deferred. Historical checklists below retain their original scope.

---

# Historical Step 6B.6 — No ADLX physical execution authorized

The [Rust clearance decision](decisions/step-6b6-adlx-rust-licensing-clearance.md) is **B — conditional**. No ADLX executable exists. MIT component permissions do not settle the exact header/consumer/runtime workflow; trusted runtime discovery, compiled ABI and failure lifecycle also remain gates. Do not load ADLX, run a hardware probe, install an SDK, change the driver or retry elevated. No new physical test is authorized.

A future Step 6B.7 implementation would be separately reviewed before any matching artifact and explicit ordinary-user --run-once authorization. Existing Windows/macOS CI and manifests validate unchanged application/blocked HWiNFO packaging, not ADLX compatibility. Historical user-reported LCD/Custom APU/Valve-driver observations and checklists below retain their original scope.

---

# Historical Step 6B.5 — ADLX physical acceptance blocked and pending

Outcome B is documented in the [ADLX report and future procedure](experiments/step-6b5-adlx-gpu-temperature.md#20-manual-physical-acceptance--blocked-and-pending). No ADLX executable exists. Do not run another experiment, substitute the D3DKMT/HWiNFO artifact, install an SDK, update the Valve driver or retry elevated. Licensing, exact ABI, trusted loading, synthetic checks and reviewed source/artifact must pass before separate explicit approval for at most one ordinary-user `--run-once` invocation.

Known user-reported LCD/Jupiter context: Custom APU 0405, Windows 11 26H2 build 26300.9974, AMD driver 31.0.21020.1014 dated June 9, 2023, WDDM 3.1. D3DKMT API success/rejected undisclosed temperature, Task Manager N/A and HWiNFO's 48.6°C candidate do not predict ADLX compatibility. No new physical evidence is claimed. All earlier checklists retain their original scope and do not authorize Step 6B.5 execution.

---

# Historical Step 6B.4 — No new physical execution

This milestone is research-only; do not run a sensor SDK, WMI discovery, firmware method or hardware diagnostic. The [decision](decisions/step-6b4-standalone-sensor-architecture.md) preserves the user's LCD/Jupiter/Custom APU 0405, Windows 11 26H2/build 26300.9974, AMD driver 31.0.21020.1014 (June 9, 2023), WDDM 3.1 observations. These are user reports, not fresh hardware interrogation.

Step 6B.2 on unmerged `experiment/windows-gpu-temperature-d3dkmt` reportedly selected one adapter/physical adapter and returned API success but rejected its temperature. No raw value was disclosed; do not infer zero or a sentinel. Reported completed timings were 0.020 ms query and 25.199 ms invocation, successful cleanup, no unexpected UAC and responsive Windows/Nepteer. This is not a validated sensor or a verdict on all native GPU interfaces.

Step 6B.3 merged as [PR #14](https://github.com/weiliang79/nepteer/pull/14); its HWiNFO screenshot candidates, elevated launch, suspicious historical minimum and questioned fan reading remain unverified. No shared-memory read occurred. HWiNFO is not selected as a required runtime. A future one-shot ADLX test needs license/contract/code/artifact review and separate explicit physical approval. No checklist below authorizes new Step 6B.4 execution; earlier pending statements retain their historical context.

---

# Step 6B.3 HWiNFO acceptance — pending and blocked

The [manual checklist](experiments/step-6b3-hwinfo-shared-memory.md#12-manual-acceptance--all-pending-physical-modes-blocked) records user-reported HWiNFO64 v8.60 observations separately from untested shared-memory access. Current executable returns interface-blocked and cannot satisfy Test A or B. After a verified implementation is reviewed, use ordinary non-administrator PowerShell; no elevated retry or ACL modification. Candidate extraction requires explicit user approval. Publisher shutdown tests require separate approval. Historical statements below retain their original milestone context.

---

# Step 6B.1 — Manual sensor discovery (pending)

No sensor queries or physical sensor acceptance have been executed. Follow the [safe discovery procedure and evidence template](decisions/step-6b1-windows-sensor-feasibility.md#16-proposed-safe-manual-physical-discovery):

- Record only known LCD model, Windows build, display driver provider/version/date and optional WDDM version from ordinary UI; no full reports or device paths.
- Observe Task Manager GPU temperature availability and sensor labels/units from trusted monitoring apps only if already running/configured. Do not launch/install utilities or change their settings.
- Optionally execute the decision's three projected, local, ordinary-user WMI queries once. Record missing/denied/ambiguous/timeout outcomes without raw error exports; no elevation retry.
- Record exact label/category/unit, numeric availability, tool/API version and source semantics if known. ACPI zone values remain unattributed; DesiredSpeed is requested speed, not actual RPM.
- Do not collect serials/UUIDs/unique paths/account details or sensor history. No register/EC/MSR/PCI/bus/private IOCTL probing, driver changes, protections changes, fan controls or stress experiments.

Step 6B.2 GPU validation is a separate proposal, not a runnable part of this milestone. CPU/GPU/fan remain unavailable in production. CI/browser tests cannot verify physical sensor support.

Step 6A is merged as [PR #12](https://github.com/weiliang79/nepteer/pull/12), with user-reported LCD/Windows 11 acceptance **12/12 passed** and successful [post-merge CI](https://github.com/weiliang79/nepteer/actions/runs/45934968732). The historical Step 6A pending checklist below preserves its original handoff; it does not override that later report.

# Step 6A — Functional Settings acceptance

**Status: pending user testing on Steam Deck LCD / Windows 11.** Step 5F is merged as PR #11 at `a18c6ae47a892c403aff4473c3234fa273b1f1a5`. The PR records user-reported Steam Deck LCD / Windows 11 acceptance, 10/10 passed. [Post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/45866445385) completed successfully on that exact commit. Historical pending statements below describe their original handoffs; they do not replace that later evidence. Step 6A hardware acceptance is pending.

Use the Windows desktop with **no running game**, the already reviewed X360 navigation configuration, explicit consent and Arm. Record app commit, normal/TEST ONLY artifact, Windows/WebView2 versions, manually known Steam/Tools context and display scaling; no serials, paths, handles or raw input. Installers use the same app identity: exit other instances and never run normal and diagnostic apps together. Record **pass / fail / not tested** for every numbered item and any WebView2-specific behavior. Browser and CI evidence do not satisfy these checks.

## A. Functional settings — not tested

1. Launch Nepteer, explicitly Arm reviewed controller navigation and open QAM with physical ⋯.
2. Navigate to Settings with D-pad and expand with A; parent retains focus.
3. Select Light with Up/Down and A. Confirm QAM changes immediately and dashboard also reflects Light.
4. Select Dark. Confirm both windows return to dark and the selected option retains its focus outline.

## B. Temperature units and persistence — not tested

1. In QAM Settings, select Fahrenheit. Confirm dashboard unit selection and supported formatting follow it.
2. Select Celsius and verify both windows. Choose final non-default values, exit Nepteer fully, relaunch and verify both persist.
3. If no real temperature metric is available, verify unit selection; optionally use explicitly labeled mock samples for formatting (54°C / 129°F). Never invent native sensor readings.

## C. Controller navigation — not tested

1. Verify collapsed order: Close → Refresh → Performance → Controller → Display → Settings; Up/Down wraps.
2. Expand Settings. Verify Dark → Light → Celsius → Fahrenheit follows Settings; all visible options are reachable and scroll into view, then wrap to Close.
3. A selects only the focused option. Re-select the active value; no duplicate action, close or focus jump.
4. B from an option collapses Settings and focuses its parent. Repeat with focus on another top-level control. With no expanded section, B closes QAM.
5. Holding Up/Down does not repeat. Left/Right remain no-op. Busy Refresh remains skipped by D-pad.
6. Repeat in the TEST ONLY build: Slow Refresh appears after Refresh; normal output has no diagnostic control.

## D. Mixed input and visual fit — not tested

1. Select an option by touch, then continue with D-pad. Verify navigation starts at the browser's actual focus.
2. Use Tab/Shift+Tab, Enter and Space through every option, including wrapping; then continue with D-pad.
3. Select by mouse. Check theme changes never steal focus/close QAM, and selected marks, hover, outline and expansion are distinct in both themes.
4. At 1280×800 and the chosen Windows scale, confirm readable text, >=48px option targets, section scrolling, reachable Close/Refresh, no horizontal clipping and reduced motion behavior. Escape still closes.

## E. Actual cross-window synchronization — not tested

1. With dashboard open, change theme in QAM and confirm dashboard updates immediately.
2. With QAM open, change theme in dashboard and confirm QAM updates without moving option focus. Repeat both directions for units.
3. Alternate rapidly between windows and edit different fields; confirm neither overwrites the other field and both converge. Simultaneous same-field edits use deterministic revision ordering; no atomic transaction is promised.
4. Hide/reopen QAM, reload its renderer if using a development setup, and remount dashboard; verify current values and Close-first genuine opening. Restart fully and verify persistence.
5. Record whether storage notifications and BroadcastChannel deliver in the actual shared WebView2 profile. A visible synchronization warning is a failed live-sync check, even if storage fallback works. If events are isolated, report the limitation; do not change permissions or profiles to force a pass.
6. In an authoring/test environment only, simulate denied storage reads/quota writes: values apply for the session with an honest warning, repeated reads do not erase unsaved values or clear the failed-write warning, and selecting an option after storage recovery retries persistence. If both renderers and storage fail, session values cannot survive full exit. Mark not tested if fault simulation is unavailable.

## F. Lifecycle and cleanup — not tested

1. Open/close QAM 20 times; each genuine opening focuses Close once. No stale option activation after reopening.
2. Expand/collapse Settings repeatedly. B restores Settings; removed children cannot retain focus or be targeted.
3. Start battery refresh, navigate/select Settings, and wait for completion/error. Focus remains on the option.
4. Repeat with TEST ONLY Slow Refresh. Confirm async delay, duplicate-read protection, immediate close and stale-delay rejection after reopen remain intact.
5. Explicitly Disarm. Confirm native reader ownership, worker, handle and pending navigation cleanup; pending cleanup is not success.
6. Restart Nepteer and verify no automatic arming. No tool/driver/Steam setting changes are part of this test.

No Rust, HID/parser/mappings, arming/deadlines, reader ownership, queue, claim/completion, visibility epochs, foreground/cleanup, bindings, permissions/CSP, manifest, installer identity/privileges, dependency graph or runtime-version changes. Step 5D desktop-only/pass-through and Step 5F press-edge-only decisions remain authoritative. No automatic arming, game-input interception/isolation, hardware writes, drivers, services or held-repeat.

---

# Step 5F · Controller-friendly interaction acceptance

**Step 5F hardware acceptance: pending.** Base Step 5E (PR #10) passed user-reported LCD/Windows 11 desktop acceptance for ⋯, D-pad/A/B, refresh/slow-refresh focus, mixed inputs, immediate close/reopen and Disarm. Those results do not validate the new outline/recovery. Test on Steam Deck LCD / Windows 11 in the reviewed X360 desktop-navigation configuration, Steam running/Input status as manually known, using the reviewed native interface. No active game or input-isolation experiment. Keep keyboard/touch available; no tool/driver configuration changes.

Record matching SHA/artifact, Windows DPI/theme, manually supplied environment and Pass/Fail/Not tested per item. No raw reports, device paths, serials or histories. Normal builds have six controls; manual TEST-ONLY builds insert Slow Refresh after Refresh. The diagnostics workflow permits main, the retained Step 5E branch and feat/qam-interaction-refinements by explicit dispatch only; see DEVELOPMENT.md. Exit other Nepteer instances before installing/running the same-identity diagnostic artifact.

## A. Focus feedback

1. Explicitly Arm navigation, open QAM with ⋯ and confirm Close has a clear outline. Check after an ordinary pointer interaction as well: controller programmatic focus must remain visible even if WebView2 does not apply :focus-visible.
2. Traverse every normal control with Down: Close → Refresh → Performance → Controller → Display → Settings → Close. Reverse/wrap with Up. All focused controls should show the same outline/keyline/shape; hover alone must not look focused.
3. Repeat dark/light themes at the actual LCD resolution/DPI. Ring must not be clipped when a focused item scrolls into view; maintain touch targets. Check reduced-motion preference: no focus movement animation or delayed outline.

## B. Interaction and explicit recovery

1. Focus Performance and activate A: it expands, shows −/aria-expanded and stays focused. Move Down to Controller: Performance stays expanded without the focus ring. Press B: collapse Performance and return focus to its button. B again closes. Left/Right do nothing.
2. Click/tap an existing control, then use D-pad. It must start from the actual focused element; record WebView2 touch behavior rather than assuming it matches another browser. Tab/Shift+Tab and Enter/Space must interleave normally.
3. If DOM focus is naturally lost inside the still-foreground QAM, the next Up/Down/A recovers Close (or first available approved control) without activating it. Do not force OS focus or modify the app to manufacture this case; synthetic tests cover it if Not observed.
4. Redundant visible notifications, refresh completion and provider updates must not restore old focus. If QAM loses OS focus, it must not navigate or force itself forward. Existing blur-hide and native focus return behavior is unchanged.

## C. Async focus

1. Use normal Refresh: no focus jump on start, success or natural failure. Busy Refresh remains keyboard-focusable but D-pad skips it as a destination; A/repeated clicks/Enter/Space must not add reads.
2. In the manually requested diagnostic build, start Slow Refresh with A. From that busy button, Up reaches Close and Down reaches Performance (both refresh controls skipped). Tab/Shift+Tab can still visit busy controls.
3. During the five-second window move focus with D-pad, Tab and touch; completion must not restore stale focus. Activate a section, collapse with B, or hide using B/Escape/Close/⋯ immediately. Reopen before the old delay ends: no obsolete read/loading state may return. Disarm explicitly and wait for actual cleanup confirmation.

## D. Lifecycle / repeat remains disabled

1. Open/close QAM twenty times via existing controls. Each genuine opening initially focuses Close once; no stale or duplicate activation from old epochs. Navigating elsewhere within the same opening must not reset focus.
2. Hold Up/Down: one action per press, no repeat. Release and press again for another action. A/B/Left/Right/⋯ behavior and independent ⋯ cooldown remain unchanged. No held-repeat setting exists in this milestone.
3. Disarm: no controller navigation, normal keyboard/touch remain. Confirm one-reader exclusion with diagnostics and normal cleanup; relaunch stays Disarmed without automatic reader/startup service.

Do not claim this checklist passed from unit tests or Chrome screenshots. Report any native fault separately; Step 5F does not authorize native lifecycle changes. The existing frozen-renderer/claimed-completion barrier limitation remains. Older milestone checklists below preserve their historical scope/status.

---

# Step 5E · QAM UX acceptance

**Step 5E physical acceptance: user-reported complete on Steam Deck LCD / Windows 11.** The reported slow-refresh observations cover responsive D-pad/Tab/Shift+Tab/mouse/touch during loading, no completion focus theft, duplicate prevention, immediate close, no obsolete delay after reopen and safe explicit Disarm. This is scoped user evidence, not a universal compatibility or input-isolation claim; unreported fault-injection/screen-reader/DPI cases are not newly claimed. Step 5C.2 previously passed user-reported hardware acceptance; earlier checklist status is historical. Use this branch's matching artifact/SHA on Steam Deck LCD / Windows 11 with existing WebView2, standard-user install and the reviewed native collection (28DE:1205, interface 2, FFFF/0001, descriptor/actual65, deck_v1_zero_prefixed65). Keep keyboard/touch available. All navigation testing is desktop-only, without an active game. Do not run game input-suppression experiments or alter drivers/tool settings. Run a scenario only when the corresponding SDT profile is already manually confirmed; otherwise record Not run. Steam must be manually confirmed running for the reviewed profile; Steam Input status may be unknown.

## Retained test-only slow-refresh diagnostic artifact

The user reports normal Refresh now completes successfully, retains focus and supports D-pad navigation after completion on Deck LCD/Windows 11. **Pending-interval physical validation has now passed according to the user**, covering the interaction/close/reopen/disarm observations above. The procedures below remain for regression testing during controller development. Install only the matching `TEST-ONLY-qam-focus-diagnostics-windows-x86_64-<SHA>` artifact, not the normal artifact, and confirm **TEST BUILD ONLY** / **Test Slow Refresh (5s)** in QAM. Same version/app identity: exit Nepteer before installing/replacing it; never run two instances. Do not change tools, drivers, privileges or input configuration. Controller tests require the already reviewed X360 profile, explicit navigation arming and the Windows desktop without an active game. Keyboard/touch tests need no armed HID reader.

### A. D-pad focus during a five-second read

1. Open QAM, focus Test Slow Refresh (between Refresh and Performance), activate with A. Check the normal loading indicator stays for at least approximately five seconds, with focus still on that button.
2. During loading, Up must reach Close (busy normal Refresh is skipped). Down from Close must reach Performance (both refresh controls are busy). Confirm reverse movement as well.
3. Let completion occur while focused elsewhere: no automatic focus reset. If left on the test button, focus remains there. After completion, the seven-control test order is restored; normal production has only six.

### B. Keyboard

1. Start Test Slow Refresh. During loading Tab reaches Performance and Shift+Tab returns to the still-focusable test button. Tab can also reach busy normal Refresh.
2. Try Enter/Space repeatedly while a refresh control is focused: no duplicate read/reset of the five-second interval. Completion does not steal focus. Escape closes normally.

### C. Mouse/touch

1. Start Test Slow Refresh, tap/click Performance during loading: the section responds immediately and retains focus after completion.
2. Start a fresh slow refresh and click Close during loading: QAM hides promptly. Reopen before the old delay would finish: only the new opening's normal telemetry request may update the view; no late busy/reset/old data.
3. With QAM open, normal Refresh remains immediate. If a read fails naturally, test-build error display waits for the five-second minimum; do not alter hardware/services to force errors. Slow/error/overlap cases have deterministic synthetic coverage if not observable manually.

### D. Controller navigation and cleanup

1. Arm reviewed navigation mode explicitly, open QAM with ⋯, focus the test button with D-pad and activate once with A. While pending, additional A presses must not add reads or reset the timer.
2. Navigate to Performance, activate if useful, then B collapses it; B again closes. Also test Escape/Close and ⋯. The JS delay must not hold native claim/completion or delay hiding/Disarm.
3. Repeat a test; Disarm and confirm normal cleanup. Provider changes during a delay may supersede the test request, never replay it. Record safe observations only.

Record build/SHA, mode and Pass/Fail/Not observed for A–D; no raw reports or histories. This is a temporary diagnostic artifact, not a release or input-isolation experiment. By explicit user decision, retain the gated button/flag/module/tests/checker as test-only development infrastructure until controller feature development is complete. The workflow is manual-only and allows main or feat/qam-navigation-ux; normal builds/CI exclude diagnostics. See DEVELOPMENT.md for Actions dispatch/ref selection, the verified feature-branch CLI path and GitHub default-branch discovery caveat. Immediate removal before Step 5E merge is superseded. Preserve the production focus fix.

## Step 5E Refresh focus regression check

The user confirms the production focus fix and subsequent slow-refresh physical checks passed; these instructions remain as regression coverage. Test on the desktop in each already reviewed session mode; controller navigation assertions apply only when navigation is explicitly enabled. The user reported the original jump to Performance in both modes.

1. Open QAM and focus Refresh using keyboard, pointer/touch or D-pad. Activate it: focus must stay on Refresh while reading and after completion. Check the busy/unavailable announcement with a screen reader where available.
2. During an observable pending read, repeat click/tap, Enter/Space or controller A. No additional manual read or focus jump should occur. Fast-read timing, delayed/failing reads and exact request counts also have deterministic synthetic coverage; do not alter devices/services to force failure.
3. While Refresh is busy, Up from it goes to Close and Down to Performance. Down from Close/Up from Performance skip busy Refresh. There is still exactly the original six-control order after the read.
4. Tab/Shift+Tab remains functional, including visiting busy Refresh. Voluntarily tap/click or Tab to Performance during loading; completion must leave focus there. Repeat after a naturally observed read failure, if available; otherwise mark that hardware case Not observed.
5. Escape/Close still hide during loading. In navigation mode B collapses a section or closes as before. Keyboard and touch work in shortcut-only mode; no new controller navigation is enabled there.
6. Hide/reopen and provider changes retain normal telemetry refresh behavior and genuine-open initial focus. No old request completion may unlock a newer pending request or replace its data.

## A. Physical shortcut only

1. Launch/relaunch: confirm Shortcut disarmed, shortcut-only radio selected, both acknowledgments clear, QAM hidden and no automatic reader.
2. Confirm the existing reviewed SDT Desktop configuration; stop diagnostics, rescan and select the eligible vendor collection. Choose **Physical shortcut only**. Check only ⋯ is advertised in controller help and other tools may also react.
3. Complete both acknowledgments and explicitly Arm. Confirm startup/report/released-baseline stages before **Shortcut armed — navigation disabled**, with remaining time. Selection alone must never arm.
4. Press/release ⋯: QAM toggles. D-pad/A/B must not navigate QAM. Use the displayed keyboard shortcut, Tab/Shift+Tab, Enter/Space, Escape and mouse/touch instead.
5. Disarm. Wait for native confirmation before treating cleanup as complete or changing modes.

## B. Controller navigation (desktop only)

1. Confirm the existing reviewed SDT X360 configuration, Steam running/Input unknown if applicable. Stop/disarm the active reader. Choose **Controller navigation (desktop only)**; both acknowledgments must reset.
2. Before Arm, read the prominent warning: controller navigation does not block game input; desktop without an active game. Verify it is associated with the radio group and not conveyed by color alone. Selection must not change external tools or arm.
3. Check help: ⋯ toggle; Up previous; Down next; A focused-item activation; B collapse/close; Left/Right no action. No stick navigation or held repeat is promised.
4. Complete both acknowledgments, explicitly Arm and wait for **Shortcut armed — navigation enabled (desktop only)**, not just configured/waiting baseline.
5. Open with ⋯. Down/Up wrap Close → enabled Refresh → Performance → Controller → Display → Settings. Busy Refresh is skipped by controller navigation but remains keyboard-focusable; help text is never a focus target.
6. A activates enabled controls, B collapses an expanded section then closes, Left/Right do nothing. Hold/release/repress behavior is unchanged. Test Escape, ⋯, Ctrl+Alt+Q and touch/click as well.
7. Disarm and confirm physical navigation stops. Re-arm explicitly for a short repeat smoke test; no duplicate reader or automatic renewal.

## C. Status and recovery

1. Check startup, expiry, disconnect/read error and Disarm messages when naturally observable. Waiting baseline/terminal status must never show navigation enabled. Do not forcibly disconnect internal hardware or reproduce driver failures.
2. Attempt mode changes after completing both acknowledgments while disarmed: both clear, Arm disables. During an active session, cards/setup are locked; Disarm remains available in the persistent bar on other pages.
3. Failed Arm must retain a safe reason/recovery action and must not show armed. Monitoring/probe ownership must block Arm; an armed shortcut must still block diagnostics until explicit Disarm.
4. If a navigation-only error occurs, check keyboard/touch/dashboard fallback and physical ⋯ availability against native status. Do not assume ⋯ works after worker termination. Expand **Technical session diagnostics** to copy the sanitized summary if needed.
5. Navigate pages/remount: current availability comes from native status, not the next-session card. Relaunch must reset opted-in mode/consent. A temporary status connection failure must say **Last known**; this transport case is synthetic-test covered and may be Not observed on hardware.
6. Disarming/pending completion must not claim cleanup completed. Respect the existing frozen-renderer/transport limitation; do not kill or reconfigure another tool as recovery.
7. Confirm ordinary QAM operation after successful disarm/rearm; no new device configuration or reader ownership changes.

## D. Display and accessibility

1. At 1280×800 and the actual Windows DPI setting, check readable radio cards, warning/help and acknowledgments without excessive scrolling. Repeat dark/light themes; technical detail may be expanded separately.
2. Keyboard-only: Tab into the native radio group, use arrows/Space, verify selected state/focus outline, fieldset/legend and accessible names/descriptions with a screen reader where available. Confirm checks remain explicit.
3. Check warning text/contrast and status announcements without continual repetition. Check touch targets and pointer selection.
4. QAM: compact limitation/help, native platform shortcut and keyboard alternatives remain readable. All six controls remain reachable; no help becomes a Tab/controller stop. Verify true opening focuses Close, redundant visible/provider updates preserve actual focus, refresh behavior and settings/theme regression.
5. Enable reduced-motion preference and confirm restrained opening animation is suppressed. Check keyboard, mouse and touch; browser automation is not a substitute for Windows screen-reader/touch validation.

Record build/SHA, screen/DPI/theme, manually supplied environment, each scenario's Pass/Fail/Not run, and safe diagnostic summaries only. No raw reports, serials, device paths or controller history. No gameplay-isolation claim follows from these tests. Normal shutdown/uninstall must still leave no process, driver or service added by Nepteer.

---

# Step 5C.2 · Desktop-only physical QAM navigation acceptance

**New navigation hardware results are pending.** The user supplied Step 5C.1 evidence: eight positive D-pad sessions/two per direction, 40/40 cycles, sixteen idle/opposite/A/B negatives with zero false nominated edges, no incompatible/malformed reports/gaps/unexpected bit changes in clean positives. The manually reported mode was **X360**, Steam running/Input unknown, on LCD/Windows 11, native 28DE:1205 interface2 FFFF/0001 length65, deck_v1_zero_prefixed65. Earlier Desktop-mode evidence was for ⋯, not automatic certification of navigation in Desktop mode.

Run this checklist on the **Windows desktop without an active game**. Keep keyboard/touch available. Leave Steam Deck Tools/Steam/Input/driver/firmware configuration unchanged; if not already in the reviewed configuration, report it instead of having Nepteer change it. No anti-cheat/game testing or input isolation is required/claimed.

1. Exit the previous Nepteer process, install this branch's matching current-user NSIS artifact without elevation, then launch with existing WebView2. Confirm the shortcut starts Disarmed, QAM hidden, no automatic reader and no remembered enabled state.
2. Rescan native interfaces, select exact vendor collection interface2/FFFF:0001/descriptor65, and ensure no diagnostic monitor/probe owns the reader. Other profiles/models are outside scope.
3. In Physical Quick Access Shortcut choose **X360 — ⋯ toggle and desktop-only QAM navigation** only if that is your manually confirmed current environment. Confirm both configuration and passive-observation acknowledgments. Mode selection itself must not change another tool. Desktop remains the legacy ⋯-only option.
4. Arm. Observe existing attempt/open/report/released-baseline stages and Armed, with the thirty-minute limit. Missing/incompatible/access errors remain honest terminal states, never simulation or exclusive takeover.
5. Press ⋯ once: QAM opens with Close focused. Release ⋯ before navigating. Hold a direction across opening: no action until released and pressed again. Likewise initially held A/B must not act.
6. Tap Down repeatedly, releasing between taps: Close → enabled Refresh battery → Performance → Controller → Display → Settings → Close. Disabled Refresh must be skipped. No informational paragraph/reading is a focus target.
7. Tap Up and confirm reverse order; test wrap in both directions.
8. Press A on each enabled control. Close hides; reopen with ⋯. Refresh reads the existing provider; section buttons toggle their informational paragraphs only. No adjustable hardware/settings control appears.
9. Expand Performance with A, then B: paragraph collapses and focus returns to Performance. B again closes QAM through existing native Hide/focus restoration. Reopen with ⋯.
10. Hold Down for several seconds: exactly one step. Release, then press again: one more step. No auto-repeat or navigation cooldown derived from the 350ms ⋯ debounce.
11. Left/Right are no-ops throughout the current UI. They do not adjust volume/brightness/display/power or change sections/focus.
12. Hold A or B: no repeated activation, repeated refresh or repeated close. Navigation while multiple D-pad/A/B controls are held (including diagonals/opposites) is suppressed; release the controls before trying again.
13. Steam or X/Y held with D-pad/A/B should suppress navigation conservatively, requiring release of the navigation control. Verify this does not alter the existing ⋯ toggle behavior when Steam/A/B/X/Y are held.
14. Use keyboard Escape, Ctrl+Alt+Q, Tab and Shift+Tab. Keep the previous wrap, hide, native focus restoration/outside-click behavior and dashboard Open button.
15. Click/touch a section or Tab to it, then use Up/Down: start from actual focus. Telemetry/provider refresh and redundant native status events must not reset focus to Close. A focused Refresh becoming disabled moves to Performance, then does not steal focus back when enabled.
16. Change saved theme/provider in main and reopen/refresh QAM. Verify existing theme, source/availability/telemetry behavior. No polling sensor loop or extra permissions should appear.
17. Close QAM with B, Escape, Close, outside click and ⋯ in separate runs. Navigation while hidden must not activate controls, refresh data or affect main. Each genuine reopening starts fresh focus/baselines.
18. Disarm from the main app while QAM is visible or while tapping directions. Navigation and physical toggle stop after successful cleanup. Copied shortcut diagnostics show no active reader/delivery. No queued action executes after Disarmed returns.
19. Re-arm explicitly in the same reviewed mode and repeat a short navigation smoke test. No duplicate reader, overlay window, stale action or automatic renewal.
20. While armed, Controller Start Monitoring/Rescan must reject with explicit Disarm recovery; while diagnostics/probe owns the reader, Arm must reject with Stop/Abort recovery. Explicitly switch modes, never automatic takeover.
21. Check normal thirty-minute expiry/manual rearm (may be a separate extended test), and naturally observable read/disconnect/access failures only. Do not force internal hardware disconnects. After termination no navigation or old action replay; keyboard/touch fallback stays available.
22. Close main while armed and relaunch. Healthy cleanup must complete without orphan helpers/services; new launch starts Disarmed and no automatic scan/open. Uninstall leaves no controller configuration, service or startup task.
23. Optional stress: rapid ⋯/keyboard/dashboard show/hide interleaved with directions/A/B. A command from the previous opening must not execute in the next. Hold a direction through repeated reopening and confirm release is required. Record safe pass/fail/context, not per-button history.
24. If navigation reports overflow/delivery failure/timeout, use keyboard/touch/⋯, copy **Shortcut Diagnostic Summary**, then Disarm/rearm manually. No retry storm, hardware writes or mode changes. A frozen renderer/failed completion transport may leave Disarming/delivering pending; **do not call that successful cleanup**. Record the safe state without raw streams or process details. Synthetic tests cover that barrier; native failure behavior still needs review.

Controller navigation observes physical buttons without suppressing them. Games or other controller utilities may still receive the same input. If gameplay is separately observed later, record pass-through as a limitation, not input isolation; Step 5C.2 acceptance does not require gameplay. Do not hook games, modify tools/drivers or disable security to obtain different routing. Native CI proves builds/logic only, not these GUI/HID/focus/coexistence results.

---

# Step 5C.1 · D-pad physical evidence matrix

**D-pad physical results: pending. Controller QAM navigation: not implemented.** The user reports merged Step 5B physically tested, but those results do not validate D-pad controls. Use the new branch artifact/SHA and collect fresh, independently reviewable sessions. Leave Steam Deck Tools and Steam configured as they are; all tests in this section run on the **Windows desktop without an active game**. Keep keyboard/touch available.

## Scope and setup

1. Launch as a standard user. Explicitly **Disarm Physical Quick Access Shortcut** and wait for cleanup/reader owner None. Do not run diagnostics and the armed shortcut concurrently.
2. On Controller, rescan native HID interfaces and manually select VID 28DE/PID 1205, **interface 2, usage FFFF/0001, descriptor input length 65**. Do not select mouse/keyboard/virtual Xbox or an alternate profile. Missing/inaccessible device means stop and report the safe limitation; no takeover/reconnect loop.
3. Start normal read-only monitoring. Confirm actual 65-byte reports recognized as `deck_v1_zero_prefixed65`. This is framing observation, not verification of a direction. No compatible reports means inconclusive; never use simulated input as physical evidence.
4. Record manual environment labels: Deck LCD / Windows 11, Steam Deck Tools running, Steam Controller.exe Desktop mode, Steam running, Steam Input known state or Unknown. These labels are not automatically detected. Other models/software/modes are outside this milestone.
5. Select exactly one physical direction in Physical Button Correlation, consent and Start Probe. The existing fixed schedule is unchanged: release/rest 0–4s, idle 4–7s, five cycles at 7/11/15/19/23s (1.5s press, 1s hold, 1.5s release), final hands-off 27–29s; hard Rust deadline 30s. Follow the screen prompts, with no Next clicks during measurement. Keep sticks/trackpads untouched, particularly during preparation, idle and final observation. Do not press diagonals in primary tests.
6. After each run use **Copy Safe Summary** before the next Start replaces the result. Paste only the aggregate JSON plus a manual session label and artifact SHA into a review issue/message. The app uploads/records nothing. Do not share raw bytes, report streams, paths, serials, instance IDs or input history. Safe static candidate bit indices and aggregate unknown-change counts are allowed; unknown masks/values are not.

## Primary positives and repeatability

| Session labels (two fresh runs each) | Nominated physical direction | Candidate bit | Physical results | Independent review |
| ------------------------------------ | ---------------------------- | ------------: | ---------------- | ------------------ |
| P-U1 / P-U2                          | D-pad Up                     |             8 | Pending          | Pending            |
| P-D1 / P-D2                          | D-pad Down                   |            11 | Pending          | Pending            |
| P-L1 / P-L2                          | D-pad Left                   |            10 | Pending          | Pending            |
| P-R1 / P-R2                          | D-pad Right                  |             9 | Pending          | Pending            |

Release every physical control for preparation/idle. Press only the nominated direction for each of five prompts; hold and release on schedule. Repeat the four directions in fresh sessions, not just one run each. If the five-minute monitor expires between sessions, copy the current result, then explicitly Start Monitoring again; do not alter timers. Copy unsuccessful runs too, labeling them as such.

Expected **per positive summary** (these are requirements, not reported hardware results):

| JSON field                                                                    | Expected                                                      |
| ----------------------------------------------------------------------------- | ------------------------------------------------------------- |
| `control` / `candidateBit` / `format`                                         | Corresponding direction/bit above / `deck_v1_zero_prefixed65` |
| `outcome` / `reason`                                                          | `observed` / `completed`                                      |
| `counts.compatibleReports`                                                    | Positive, with fresh samples across all phases                |
| `counts.incompatibleReports` / `malformedReports`                             | 0 / 0                                                         |
| `counts.baselineEstablished`                                                  | true                                                          |
| `counts.observedPressEdges` / `observedReleaseEdges`                          | 5 / 5                                                         |
| `counts.expectedPressEdges` / `expectedReleaseEdges` (accepted on-time edges) | 5 / 5                                                         |
| `counts.completedCycles`                                                      | 5                                                             |
| `counts.missingPresses` / `missingReleases`                                   | 0 / 0                                                         |
| `counts.idleTransitions` / `outsidePhaseEdges`                                | 0 / 0                                                         |
| `counts.earlyEdges` / `lateEdges` / `repeatedEdges`                           | 0 / 0 / 0                                                     |
| `counts.reportGaps` / `framingChanged`                                        | 0 / false                                                     |
| `counts.finalReleased`                                                        | true                                                          |
| `counts.unrelatedKnownChanges` / `unknownBitChanges`                          | Record actual counts and review context; never hide them      |

For a clean isolated direction, investigate unrelated-known changes instead of accepting a diagonal/contaminated run merely because outcome is observed. Unknown-bit changes can be ordinary noise; inspect them without automatically calling the mapping wrong. Neither kind of change is exported as a mask or automatically promoted to verification. Missing samples/timing uncertainty require another fresh session, not guessed success or widened timing. Two positives are necessary evidence, not automatic reviewer approval.

## Negative-control sessions

Run each row once **for each nominated direction**, using fresh Start Probe sessions. Keep all controls released for preparation/idle. For idle-only controls remain hands-off throughout; for wrong-control tests follow the five press/hold/release prompts using only the physical control specified below, never the nominated one.

| Session label pattern                     | Probe nominee                         | Physical activity instead | Expected nominated evidence                    |
| ----------------------------------------- | ------------------------------------- | ------------------------- | ---------------------------------------------- |
| N-U-idle / N-D-idle / N-L-idle / N-R-idle | Up / Down / Left / Right respectively | None for whole session    | No press/release edges or idle false positives |
| N-U-opposite                              | Up                                    | Down only                 | No Up edges                                    |
| N-D-opposite                              | Down                                  | Up only                   | No Down edges                                  |
| N-L-opposite                              | Left                                  | Right only                | No Left edges                                  |
| N-R-opposite                              | Right                                 | Left only                 | No Right edges                                 |
| N-U-A / N-D-A / N-L-A / N-R-A             | Corresponding direction               | A only                    | No nominated edges                             |
| N-U-B / N-D-B / N-L-B / N-R-B             | Corresponding direction               | B only                    | No nominated edges                             |

A valid negative can be `inconclusive` / `incomplete_evidence`: baseline true, compatible reports >0, observed/accepted nominated edges 0/0, completed cycles 0 and missing presses/releases 5/5. That expected lack of nominated cycles is the point. Wrong-control edges should contribute unrelated-known counts, not nominated edges. Interpret actual counts/report gaps, not outcome alone; baseline_missing/deadline/no reports do not establish a clean negative. Any nominated edge during opposite/A/B activity blocks acceptance until investigated. Idle false positives are a failure of the negative control, not evidence of a press. If a result is ambiguous, copy it and repeat without changing drivers/tools.

## Secondary combination observations (only after individual repeats are reviewed)

| Session   | Nominated probe | Secondary control held during five cycles               |
| --------- | --------------- | ------------------------------------------------------- |
| C-U-A     | Up              | A                                                       |
| C-D-B     | Down            | B                                                       |
| C-L-Steam | Left            | Steam                                                   |
| C-R-QAM   | Right           | ⋯, only if safe without disturbing the test environment |

Establish the normal all-released preparation **and idle first**. Only after the idle interval ends, hold the secondary control while cycling the nominated direction; release it before final observation. Holding A/B/Steam/⋯ during initial preparation prevents the existing all-known-buttons-released baseline. Expect secondary known-bit changes and review them as intentional context. Never treat combinations as substitutes for clean individual tests. The physical shortcut must stay disarmed, so probe ⋯ cannot toggle Nepteer, but another controller utility may still react. Record Steam Deck Tools side effects; abort/skip if they interfere. Do not suppress, disable or reconfigure tools to obtain a clean result.

## Readiness and regression handoff

Abort one run midway; Stop Monitoring during another; verify terminal reason and no continued observation. Confirm no native D-pad state/transition is published or QAM navigation performed, including when the panel is open. Keep the existing shortcut/diagnostics conflict and Arm failure diagnostics intact. After stopping diagnostics, separately rearm ⋯ for the existing Step 5B keyboard/touch/physical-toggle regression; disarm before returning to probes. Test clean main-window shutdown and restart defaults. Existing NSIS/current-user/manifest and telemetry/theme tests still apply. No forced internal disconnect, driver change, service, elevation or anti-cheat game test is required.

Independent reviewer records per direction: repeat positives accepted/rejected/pending, negative evidence, combination context, hardware/software scope and unresolved noise/timing issues. No automatic physical promotion or production navigation follows. Step 5C.2 needs reviewed mappings, the desktop-only focus/event/fence design in ARCHITECTURE.md and its own implementation tests. The known game input pass-through limitation remains; input isolation requires a separate future routing review.

---

## Step 5B Arm lifecycle reproduction — pending on the diagnostic fix

The user reports ⋯ toggled Nepteer QAM successfully in Mongil: STAR DIVE, then a later Arm appeared to remain Disarmed after game close/native monitoring. This demonstrates one integration success, not a verified cause of the later failure. Do not infer HID reconnect, Steam Input state or process behavior from it. Use the same previously tested environment only; do not add game hooks, process detection, anti-cheat testing or driver/tool changes.

1. Install/launch the new CI artifact as a standard user. Confirm initial Disarmed and no automatic reader.
2. Rescan/select reviewed vendor collection; acknowledge configuration/consent and Arm. Observe request sent, worker/open/report/baseline progress, then Armed.
3. Open the previously tested game. Confirm one ⋯ press opens/closes QAM; keyboard/dashboard/Escape remain functional.
4. Close the game normally. Before another Arm, copy the safe summary and inspect phase, last attempt, worker termination, worker/open flags and report-observed flag. Record only safe status/context.
5. Open Controller and try native monitoring. If shortcut owns the reader, expect explicit Disarm instruction; confirm the shortcut is not silently stopped.
6. If shortcut ended, note its terminal reason. Explicitly Disarm any active shortcut, then Start Monitoring. Confirm one-reader ownership.
7. Return to shortcut controls. While diagnostics owns the slot, Arm must be visibly unavailable with Stop Monitoring recovery. Controller page-leave Stop is asynchronous: note whether owner becomes None after cleanup.
8. Explicitly stop/disarm the active mode and wait for cleanup. Rescan and select the current vendor collection. Retry Arm; observe pending and either active progress or a concrete rejection/termination reason.
9. If it fails, use Copy Shortcut Diagnostic Summary before retrying. Verify it has no path, serial, raw bytes/word/mask, username/process path or button history. Share only this safe summary and manually stated tool context.
10. Repeat Stop Monitoring→Arm and Disarm→Arm several times. Check stale selection recovery, no duplicate readers, no stale queued toggles and failure visibility after status polling/navigation.
11. If naturally observable, record access denied/busy/read failure/disconnect and manually rescan/rearm. Do not force internal disconnects or change firmware/drivers/tool modes.
12. Confirm 30-minute shortcut, five-minute diagnostics, 30-second probe limits and 350ms cooldown remain unchanged. Close main while armed, restart Disarmed; verify normal input/tools and uninstall cleanup.

CI/synthetic tests cannot reproduce the actual game-close/HID lifecycle. New hardware results and summaries are still required; no merge is authorized.

# Step 5B · Physical Quick Access shortcut testing

**New integration tests remain pending until performed on hardware.** Supplied mapping evidence: LCD/Windows 11, Steam Deck Tools controller Desktop mode, Steam running/Input unknown; exact native profile 28DE:1205, interface 2, FFFF/0001, descriptor/actual 65, zero-prefixed65. Five clean Quick Access bit-50 press/release cycles, Steam-only negative control and Steam-held + QAM cycles support this narrow route. They are not proof of all models/modes/software or this new lifecycle/focus path.

Keep keyboard/touch available. Do not disable/configure tools, Steam/Input/HidHide/Lizard Mode, change drivers/firmware, force disconnects, elevate or test anti-cheat-protected games. Record artifact/build, Windows/scaling/window mode, manually confirmed tool context and pass/fail/not tested. Do not share raw reports, device paths, serials or press histories.

1. Install the matching x64 artifact without elevation, using existing WebView2. NSIS is current-user; no drivers/services/startup entries.
2. Launch fresh: Physical Quick Access Shortcut is Disabled, QAM hidden, no automatic HID open. Restart must require manual selection/consent again.
3. Manually rescan/load and select reviewed native vendor interface 2, FFFF/0001, descriptor 65. Mouse/keyboard/virtual Xbox/other collections remain ineligible.
4. Stop normal diagnostics/probe first. Confirm reviewed LCD/Windows 11/Steam Deck Tools Desktop + Steam-running context only if true (Input may be unknown), consent, then explicitly Arm Physical ⋯ Shortcut. No settings are detected/changed automatically.
5. Confirm WaitingReports/WaitingBaseline before Armed, exact compatible reports and source WINDOWS HID. No reports after five seconds yields a terminal error, not guessed input or fallback. No diagnostic reader competes.
6. Safely hold ⋯ while arming: no initial toggle. Continue holding: no action, status waits for release. Keep keyboard/touch Disarm available.
7. Release and allow >=3 released samples over 200ms; then press once: QAM opens using the existing right-side window/coordinator.
8. Release: QAM does not toggle again. A release is not an action.
9. Hold ⋯ for several seconds after a valid press: only one toggle. Check repeated reports do not duplicate actions.
10. Release, then press ⋯ again: QAM closes. No extra visibility cache or duplicate window.
11. Repeat twenty open/close cycles; interleave holds/releases and check no duplicate reader, window, stuck focus or stale action.
12. Test rapid taps. Distinct accepted observed press edges >=350ms apart should toggle once each. <350ms presses are intentionally discarded and must never trigger later merely because held through cooldown. Record driver buffering/timing limitations honestly.
13. Steam alone: no Nepteer QAM action.
14. A/B/X/Y alone: no Nepteer QAM action despite prior correlation evidence.
15. Hold Steam while cycling ⋯: one toggle per valid ⋯ press, no Steam-derived action.
16. Mix Ctrl+Alt+Q, dashboard Open and physical ⋯; all must use actual current native QAM visibility (keyboard opens/physical closes; dashboard opens/physical closes).
17. Physical ⋯ opens, Escape/Close hides; repeat with outside-click hide. A later physical press operates the actual current state. Outside clicks must not force focus back.
18. Check ordinary desktop and non-anti-cheat borderless-windowed games separately: right placement/DPI/touch, focus capture/return and normal game behavior. Exclusive fullscreen is not guaranteed; record invisibility/minimization/OS activation denial without invasive workarounds.
19. Confirm Steam Deck Tools Desktop mode and ordinary controller behavior continue during/after the shortcut. Do not change settings or stop tools to improve outcomes.
20. Observe whether Steam Deck Tools/Steam independently react to ⋯ (including their own overlay). Record conflicts, do not suppress external actions, and disarm Nepteer if undesirable.
21. Disarm from Dashboard, Settings or the persistent bar on another main page. New edges stop immediately, pending tickets are invalidated and resources are joined/drained before Disarmed returns. Physical ⋯ no longer affects Nepteer; keyboard/dashboard fallback still works.
22. Repeat Arm/Disarm, including switching pages/minimizing/restoring while armed. Navigation/minimization must not implicitly disarm; one app-owned session continues until explicit stop/error/expiry/exit. Stale results/actions must not revive a prior session.
23. While diagnostics/probe owns the reader, Arm is rejected. While shortcut owns it, diagnostic Start/Stop/Rescan is rejected with explicit Disarm instructions; page-leave diagnostic cleanup must not kill the shortcut. Close the old mode before opening the next.
24. Allow native thirty-minute expiry. It must close observation, discard pending actions and require manual rearm with a fresh released baseline. There is no auto-renewal or five-minute diagnostic-worker restart loop.
25. Test naturally observable missing/unsupported reports or access/disconnect errors only if safe. >1.5s gaps require a new released baseline; incompatible framing/read errors terminate with a truthful status. No reconnect/interface/bit/source fallback. Synthetic tests cover faults that cannot safely be reproduced.
26. Close main while armed and QAM open. The fence invalidates before cleanup, read cancellation drains safely and process/windows exit without orphan worker/helper. A broken driver may delay cancellation; never free pending I/O or kill threads to hide it.
27. Restart: Disabled with no persisted arming/reader/input history. Verify Ctrl+Alt+Q and preferences/telemetry, normal diagnostic/probe functionality and source labels still work.
28. Uninstall: no retained controller settings, driver/service, startup entry, remapping, background process or input history remains.

Merge only after review and new hardware testing. Native CI is compilation/logic/packaging evidence, not Windows controller coexistence or focus validation. Other models, modes, tools and exclusive-fullscreen behavior remain outside the reviewed guarantee. No general physical input API/remapping/Steam shortcut is implemented.

---

## Historical Step 5A.1 · Physical Neptune button correlation

**Probe hardware results are pending.** Known user-reported baseline: Steam Deck LCD/Windows 11; Steam Deck Tools installed, Steam Controller.exe running, Desktop mode. Separate Steam client/Steam Input status was not confirmed. Reported collections: mouse interface 0 (0x0001/0x0002, length 6), keyboard interface 1 (0x0001/0x0006, length 9), vendor interface 2 (0xFFFF/0x0001, descriptor 65). Vendor reports: actual 65 bytes, deck_v1_zero_prefixed65, candidate ID 0x00/type 0x09, 42,808 candidate reports, 0 unsupported/malformed; intermittent idle and increased input activity. These aggregates do not fully verify framing or any physical mapping.

Keep a keyboard/touchscreen available. Do not uninstall/disable Steam Deck Tools, stop Steam, change Desktop mode/Steam Input/HidHide/Lizard Mode, modify firmware/drivers, unplug internal hardware, elevate or test anti-cheat-protected games. Unknown Steam/Input labels are valid. Mark each item pass/fail/not tested with safe aggregate results only.

1. Install the matching x86_64 artifact as a standard user with WebView2 already present. No elevation, driver/service or startup entry; QAM starts hidden and HID monitoring stopped.
2. Manually Rescan and inspect the three expected HID collections where present. Mouse/keyboard remain discovery-only. No serial/full device path/unique ID should be displayed or copied.
3. Select the eligible vendor-defined usage-1 descriptor-65 interface explicitly. Do not choose an arbitrary first VID/PID match or virtual Xbox controller.
4. Start normal monitoring and confirm actual length 65, zero prefix candidate report ID 0x00/type 0x09, deck_v1_zero_prefixed65 and normal compatible counts. Both hardware verification flags must remain No. Missing/incompatible reports must not enable the probe.
5. Keep normal monitoring running. The probe must reuse that one worker/handle; no second reader or hidden monitor is created. Check ordinary input still works.
6. In Physical Button Correlation, record Steam Deck Tools running Yes and mode Desktop **only if currently true**. Leave Steam running/Input Unknown unless independently known. These labels must change no controller behavior.
7. Select A. Read the explanation, separately consent, then Start Probe. It must never start from opening the page, choosing a control, consent alone or rescan. No Next clicks are needed after Start.
8. Preparation (0–4s): release all controls, rest the Deck, do not touch pads/sticks. Multiple identical released reports over >=500ms are required. No fresh baseline/no frames yields inconclusive, not verification.
9. Idle (4–7s): keep hands off. Follow five automatic cycles starting around 7/11/15/19/23s: press A in the 1.5s Press window, hold through the 1s Hold window, release in the 1.5s Release window. Keep controls released during the final 27–29s interval. Rust countdown may be sampled by the UI; do not anticipate the prompt.
10. Review the aggregate result and Copy Safe Summary. Expect five in-window presses/releases/completed cycles, final released, no nominated idle/outside-phase edges for a plausible observation. Inspect unrelated known/unknown edge counts independently. An Observed result is pending independent review, never physical verification. Save/share only the safe JSON and build/context, never raw packets/paths/serials.
11. Repeat independently for B/X/Y, preferably more than once each. A plausible A result must not mark B/X/Y or other controls verified.
12. Repeat Steam and Quick Access (⋯) separately, keeping touch/keyboard Abort available. Desktop mode may treat them differently; blocked/missing/ambiguous results are valid inconclusive evidence. Do not reconfigure tools to force access.
13. Compare nominated controls and safe summaries: Steam and ⋯ must be tested distinctly. Neither can open QAM. Do not call either verified from format/cadence alone.
14. Run negative controls: nominate A but leave hands off through all phases; expect missing cycles/inconclusive. Check idle counts do not increase just because reports arrive. If safely testing idle activity, record any false positives without changes to system configuration.
15. Optionally nominate A and press a second physical button with it during a cycle. Verify unrelated **edges**, not repeated held samples, are counted separately. Unknown changes are aggregate only; no raw bit mask should be shown. Record possible noise/contamination rather than treating every change as mapping failure.
16. Abort midway. The button must stay available; native status ends immediately (subject only to IPC delivery), retains only aggregates, and no later probe activity resumes automatically.
17. Stop Monitoring during a probe, leave Controller, rescan or switch the selected/owning interface. Active probe must abort; normal stop joins/releases the existing reader. Reopening shows actual current/terminal status and no stale native pressed cards.
18. Check normal ~29s completion and native hard 30s limit. If status/UI stalls safely, no evidence may be analyzed after the deadline; an incomplete/delayed/no-report run remains inconclusive. Do not manufacture driver failures or alter hardware to test this. Synthetic tests cover delayed tick/deadline logic.
19. Repeat probes and Start/Abort, including returning to Controller, without stale results, duplicate sessions or workers. A late response from a previous token must not alter a newer probe. No automatic retry/reconnect.
20. Confirm Steam Deck Tools Desktop-mode behavior and ordinary controller input keep working during/after the probe. Separate Steam/Input status remains observational; do not stop tools/services or claim universal coexistence.
21. Confirm Ctrl+Alt+Q/dashboard Open Quick Access and existing touch/Escape/focus restoration still work while normal monitoring/probe runs. QAM has no probe controls/permissions.
22. Confirm physical Steam/⋯ never opens QAM or sends keyboard/gamepad output from Nepteer.
23. Confirm normal native physical cards remain Unavailable and native recent transition history empty before/during/after the probe. Simulation remains explicitly SIMULATED INPUT and cannot run a physical probe or verify hardware. Retest telemetry/theme/units/navigation.
24. Close main with monitoring/probe and QAM open; process/worker/windows must exit cleanly. Fresh launch is unscanned/stopped with no result history. Uninstall leaves no driver/service/orphan/persistent controller behavior.

Read NEPTUNE_RESEARCH.md for exact windows/counters. >1.5s report gaps, late/early/missing edges, no hold/final samples or baseline instability intentionally prevent a positive observation. Actual timing synchronization, noise and mode-specific behavior need human review. An independent developer must review repeated per-control real summaries before any future mapping acceptance; this build has no promotion mechanism or physical event API.

---

## Historical Step 5A · Windows Neptune decoding validation

**No Step 5A framing or physical button mapping is verified.** Step 4 passed user-reported hardware checks, but no actual report IDs, lengths or control-correlated evidence was supplied to this task. CI/synthetic fixtures do not establish either. Do not disable Steam Input, elevate, change drivers/firmware, unplug internal hardware or test anti-cheat-protected games.

## Phase A: current build and safe framing observations

Record build/commit/artifact, Windows version, scaling and Steam Input running state. Share only safe interface usage/page/number, descriptor/actual lengths, candidate ID/type/format, counts and outcomes. Never paste raw HID streams, full paths, serials or unique IDs into chat.

1. Install/launch as a standard user with WebView2 already present. QAM is hidden; diagnostics are stopped/unscanned and no controller is automatically opened.
2. Open Controller → Windows native HID → Rescan. Confirm plausible candidate metadata, multiple collections stay separate, no paths/serials and mouse/keyboard/missing metadata stays discovery-only.
3. Select an eligible vendor-defined candidate, Start Monitoring explicitly. Record not-found, denied/busy, open-but-silent and reports-observed separately. No interface is selected automatically to force success.
4. Observe Report format: selected candidate, actual length, candidate HID report ID, message type, layout, recognition and aggregate candidate/unsupported/malformed counts. Expected published candidate body is version 1/type 0x09/declared length 64; a zero-prefixed 65-byte variant is proposed, not established. Bare message ID stays unidentified. Both hardware-verification fields must remain **No**, even for a match.
5. Observe idle count changes for 10 seconds, then press exactly one A button, hold, release and repeat five times. Record only count/format stability and Steam Input behavior. Current physical button cards must remain Unavailable with no transition history. Counts are not button evidence; do not mark Level 3 passed based on them.
6. Repeat safe framing observations for B/X/Y, D-pad directions, L1/R1, Steam and ⋯ individually, then simultaneous pairs. Check QAM is never triggered by physical controller input. Note that unrelated false button transitions cannot be evaluated in this build because native mapping is disabled.
7. Keep Steam running/Input enabled and confirm existing input works during/after observation. Optionally compare when Steam was already absent or another controller tool already holds access; do not terminate tools or take ownership to obtain reports. Stop on any interference.
8. Unknown format remains raw observation with unavailable controls; malformed content shows a bounded parser diagnostic and no releases. Transport-invalid lengths may still stop the worker. Do not force malformed packets on hardware or alter devices to test an error; synthetic tests cover these cases.
9. Stop explicitly: input is unavailable, history empty, counts/time labeled historical and no longer increasing. Repeat Start/Stop 20 times, rescan and reselect; no duplicate worker or stale state. Leave/reopen Controller to check cleanup and current native status.
10. Observe normal five-minute expiry, main close with QAM open, and fresh launch. No active monitor, input history, orphan process, driver/service or startup entry survives normal shutdown/uninstall. Natural disconnect/busy recovery is optional when safely observable, never requires internal unplugging or driver changes.
11. Retest Dashboard, theme/units/provider settings, telemetry and keyboard/touch QAM open/hide/focus. Ctrl+Alt+Q/dashboard entry retains existing behavior while monitoring. Physical Steam/⋯ never opens QAM.
12. Deliberately choose Simulated diagnostics → Rescan → select → Start. SIMULATED INPUT must remain visible. Expect A press/held/release then B+⋯ together; at most 32 ordered simulated transitions with session times, no repeated held presses. Phase 1 released values are neutral and unsupported triggers/rear/sticks/trackpads unavailable. Stop/restart clears input/history and establishes a new baseline; simulation cannot mark hardware verified.

Mark each item pass/fail/not tested with safe observations. Matching candidate headers only supplies review evidence; this build never auto-promotes to framing_verified or button_verified. No unsupported native control should visually highlight.

## Phase B: physical mapping evidence needed before enablement

Current native UI cannot correlate physical buttons with candidate bits: decoding is deliberately disabled. The proposed bounded local correlation probe in NEPTUNE_RESEARCH.md is **not implemented** in this milestone. Do not mistake simulated UI transitions for physical validation. First review the safe Phase A results and confirm the format/interface; if further byte analysis is needed, implement/review that explicit memory-only probe before asking the user to continue:

1. Select the reviewed collection/format and one physical control; opt in to a short local probe with a visible timer/abort. No arbitrary byte inspector, raw export or recording.
2. Start with every control released; establish baseline. Press only the selected button, hold, release, repeat five times. Review aggregate expected presses/releases/repeats and unrelated changes, never packet bytes.
3. Repeat independently for each Phase 1 control. Test idle periods and unsupported controls for false positives. A working A result must not promote Steam, ⋯ or another control.
4. Test simultaneous pairs and different release order, checking deterministic independent transitions with no unrelated false positives. Repeated held reports must yield one press, and first held baseline no historical press.
5. Record safe format/interface/build context and independent user observations, review with the developer, and only then consider an explicit per-control allowlist scoped to the verified format/interface. New sessions/reconnects require fresh baselines. Missing/inaccessible/noisy evidence stays unverified.

Outstanding Step 5B evidence includes actual Windows framing, continuous-versus-change delivery behavior, individual physical Steam/⋯ and other button correlations, false-positive/combination tests and Steam Input coexistence. Controller-driven QAM, mappings and all device writes remain excluded here.

---

## Historical Step 4 · Windows 11 Steam Deck LCD testing

**Step 4 hardware checks passed, as reported by the user.** Native CI builds and synthetic tests do not establish HID report availability, physical button compatibility or Steam Input coexistence. Historical Steps 1–3 passed user-reported tests, including 14 Step 3 tests.

Record branch/commit, CI run/artifact, Windows version, Steam running/not running, scaling and each result as pass/fail/not tested. Record only safe VID/PID/usage/interface metadata and summary counts/lengths/state. Never capture serials, full paths, unique IDs or raw input streams. No internal-controller unplugging, driver changes, unsupported hardware modifications or security bypass is required. Do not test anti-cheat-protected games.

| #   | Check                                                                                                                              | Expected / observation to record                                                                                                                                                                                                                            |
| --- | ---------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | Install and launch as a standard user with WebView2 already installed.                                                             | No elevation, service or driver. QAM starts hidden and HID is not scanned/opened automatically.                                                                                                                                                             |
| 2   | Open Controller, select Windows native HID, Rescan interfaces.                                                                     | Candidate count or honest not-found/error; no automatic monitoring.                                                                                                                                                                                         |
| 3   | Inspect every candidate.                                                                                                           | Plausible VID 0x28DE/PID 0x1205, optional usage page/usage/interface/length/descriptions. Multiple collections are separate. Keyboard/mouse/missing metadata remain discovery-only.                                                                         |
| 4   | Inspect UI and any shared diagnostic report.                                                                                       | No serials, full HID paths, unique instance IDs or raw bytes. IDs such as scan1-candidate1 are scan-local.                                                                                                                                                  |
| 5   | With Steam running and Steam Input enabled, select an eligible vendor collection and Start Monitoring.                             | Record access-denied/busy, open-but-awaiting-reports or raw-input-only separately. No exclusive takeover or configuration fallback. Leave Steam running; stop if normal input changes.                                                                      |
| 6   | Observe input count/length/time while operating physical controls.                                                                 | All buttons/sticks/trackpads remain Unavailable: there is no verified parser in this milestone. Increasing raw counts do not prove a specific button. No controller input opens QAM.                                                                        |
| 7   | Press Stop Monitoring, then continue normal input.                                                                                 | State stopped, read handle closed, counts/time historical and no longer increasing; no held state. Leaving Controller also requests stop.                                                                                                                   |
| 8   | Repeat explicit Start/Stop 20 times on an eligible interface.                                                                      | No duplicate worker, crash, accumulating handles or extra devices. Repeated Stop is safe; retry after a terminal error is manual.                                                                                                                           |
| 9   | Verify Steam Input and normal desktop/game controls throughout and after stopping.                                                 | Record any disruption; do not disable Steam Input or competing tools to force success. If Steam is already not running, a separate safe test is optional, not a requirement to terminate it. A preexisting other tool may prevent access; do not change it. |
| 10  | Open/close QAM with Ctrl+Alt+Q and dashboard button while monitoring.                                                              | Existing keyboard/touch/Escape/focus behavior works. Monitoring remains independent and controller buttons never toggle QAM.                                                                                                                                |
| 11  | Observe a natural device removal/reconnect only if safely available.                                                               | Disconnected/read error stops and closes. No auto-reconnect; rescan/start manually after reconnection. Otherwise mark not tested; never unplug the internal controller or change drivers/firmware.                                                          |
| 12  | Record access-denied/busy/unsupported outcomes if observable.                                                                      | Clear terminal error, no silent simulation, no elevation/exclusive fallback, manual recovery. Open-but-no-reports remains awaiting reports and expires after five minutes. No fabricated activity.                                                          |
| 13  | Retest Dashboard, Settings, telemetry and source/theme/units. Select explicit simulated diagnostics separately, rescan/start/stop. | Native labels stay WINDOWS HID; development data stays SIMULATED INPUT. Temperature/fan sensing, TDP, clocks, mappings, haptics and other hardware controls remain absent.                                                                                  |
| 14  | Close main while monitoring and QAM is open; repeat normal launch.                                                                 | Worker cancellation/join precedes clean process exit, no orphan windows/workers. Fresh launch is stopped/not scanned. Observe cancellation delay if a driver fails to complete; never bypass safe I/O cleanup.                                              |
| 15  | Uninstall as the same standard user.                                                                                               | No drivers, services, startup entries, orphan helper/process or remapping persists.                                                                                                                                                                         |

Also leave a session running for five minutes to verify native expiry and resource release even without another input report. Compare monitor handle-open status and report count; neither proves decoded button support. If Steam Input prevents passive access or no reports arrive, that is a valid Step 4 observation, not permission for exclusive takeover. Review NEPTUNE_RESEARCH.md before proposing protocol work.

---

## Historical Step 3 · Windows 11 Steam Deck LCD QAM checklist

Steps 1 and 2: CI and user-reported hardware smoke tests passed. **The user reports 14 successful Step 3 hardware tests; exclusive-fullscreen limitations remain.** Automated fake-backend/mock-runtime tests do not prove native activation or fullscreen behavior.

Record branch/commit, CI run/artifact URL, Windows version, display scaling, test application/window mode and observations. Do not collect serials, private application titles or window handles. Keep a keyboard available; Steam/⋯ and native controller interception are not implemented. Do not test anti-cheat-protected games in this initial validation; do not hook, inject into or modify any game.

1. Install the feature branch's x86_64 NSIS artifact as a standard user with existing WebView2. Record unsigned/SmartScreen behavior without disabling security. Stop on unexpected elevation. The runnable executable is also included.
2. Launch Nepteer fresh. The dashboard should appear; QAM must be hidden, not topmost and have no Windows taskbar entry. Restart after leaving QAM open to verify hidden startup again.
3. Use Open Quick Access from the dashboard. Expect one separate, opaque, borderless panel above an ordinary desktop window. A failure should show a dashboard diagnostic, not crash the app. Open again: no duplicate or unexpected focus change.
4. Press Ctrl+Alt+Q while Nepteer is running: toggle visible/hidden once per keypress. Hold/repeat and retest after window changes. Test a registration conflict if safely available; app startup must survive with a message and usable dashboard button. Do not install hooks or change OS security to force registration.
5. At 1280×800, verify right alignment within the active display work area, readable battery/source, no taskbar overlap and usable scrolling. Test configured DPI scaling, a second display if available, moving between displays, resolution/scale changes and monitor removal. Missing display events may require hide/show to recompute. No mode is changed by Nepteer.
6. Use touch, Tab/Shift+Tab, Enter/Space, planned rows and Close. Initial keyboard focus should be on Close, focus rings visible, Tab stay within the panel. Settings information should point to dashboard preferences; planned rows must not change hardware.
7. Reopen and press Escape: hide immediately, with no delayed closing animation. Alt+F4/native QAM close should also hide and leave dashboard running. Test reduced-motion preference for restrained opening.
8. Open from an ordinary foreground application using the shortcut. Explicit Escape/Close should attempt focus return where Windows permits. Close the prior app before hiding and confirm no crash. Foreground denial is permitted; do not use input synthesis or repeated force-focus. Click outside QAM: it should hide after activation and leave focus on the clicked target, not force it back elsewhere. Check for immediate show/hide loops.
9. Repeat show/hide/toggle 20 times, interleave dashboard button/shortcut/Escape/outside clicks, and check no duplicate windows, crashes or stale visibility. OS/app external hiding and display changes should be reflected by the next native query/show. No tray/helper should appear.
10. Confirm LIVE WINDOWS and actual battery/charging state, explicit unavailable/error/no-battery handling and manual refresh. Select mock in dashboard: QAM should show MOCK DATA and sample battery 78%; return to Automatic restores Windows reads. No sensors are polled while QAM remains hidden. CPU/GPU temperatures/fan sensing remain unimplemented.
11. Test ordinary desktop apps separately: keyboard/touch activation, z-order, blur, explicit focus return, minimized/restored dashboard and no taskbar entry for QAM. Record each outcome.
12. Test a non-anti-cheat game in borderless-windowed mode without modifying it. Record whether the panel is visible/interactable and whether focus/input return works. A game pausing on focus loss is game behavior, not a reason to hook it.
13. Test exclusive fullscreen separately if safe. Record invisible panel, minimized game, blocked activation or focus denial as limitations. **Exclusive-fullscreen compatibility is not guaranteed.** Return to windowed mode through the game's own settings for supported-environment testing; Nepteer must not change its display mode.
14. Change dark/light theme and temperature units in dashboard; QAM should follow saved theme on open/storage changes. Provider selection is shared in Rust for the session and resets to Automatic on application restart. Retest existing navigation/settings and telemetry without regressions.
15. Close main while QAM is open: the process and all windows must terminate. Restart and verify shortcut can register again. Uninstall as the same user; verify no orphan overlay, helper, service, driver, tray resident process or startup entry. No hardware restoration is needed.

## Troubleshooting

- Missing panel/shortcut: read the dashboard diagnostic and use Open Quick Access. Avoid multiple app instances. A conflict/OS restriction is not authorization for a keyboard hook or admin elevation.
- Foreground or fullscreen failure: record desktop/borderless/exclusive mode, scaling and reproduction steps. Windows restricts foreground activation even for topmost windows. Anti-cheat apps are out of scope; stop rather than bypass security.
- Wrong position after display change: hide/show recomputes from the display's current work area. Include resolution/scale/multi-display arrangement, not monitor serials.
- Blank/no launch: verify WebView2 and x86_64 build. Use Event Viewer application errors as needed and redact identities. Developer `pnpm dev` supplies terminal diagnostics; release has no persistent app logging plugin.
- Mark each item pass/fail/not tested and distinguish OS limitation from regression. CI success alone does not establish any of these native GUI/hardware results.

## macOS development differences

Control+Option+Q or the dashboard button opens the same panel with mock telemetry by default. Pointer/primary display placement, Escape/Close and main-close exit are implemented. Tauri skip-taskbar is unsupported on macOS; normal app Dock/Spaces rules remain. Explicit hide focuses the dashboard, not an external application. No private panel/Spaces APIs or accessibility hooks are installed. Test these separately from Windows.
