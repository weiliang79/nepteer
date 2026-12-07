# Nepteer · v0.5.0-alpha.2

## Current policy — CI Optimization 01

[CI Optimization 01 decision and acceptance record](docs/decisions/ci-optimization-01-streamline-desktop-ci.md) supersedes earlier routine runner requirements prospectively. Desktop CI (`.github/workflows/ci.yml`) now requires one Windows application job, `validate (windows-latest)`, with full tests, NSIS packaging, extracted asInvoker/uiAccess=false manifest verification, normal diagnostic exclusion and license inventories. Existing historical CI records retain their original scope.

macOS remains a supported development environment with local Mock behavior and all applicable local checks. Hosted **Optional macOS Validation** (`macos-validation.yml`, `macos-26-intel`) and **Optional HWiNFO Probe Validation** (`hwinfo-probe-validation.yml`, Windows) run only on explicit `workflow_dispatch`. Neither is automatically required for unrelated milestones. Consider them for macOS/cross-platform changes, probe source/dependency changes, compatibility issues or an explicit maintainer request. Report unexecuted optional suites as not run/outside scope.

After default-branch registration, use Actions → the exact optional workflow name → Run workflow → select the intended code branch/ref. Alternatively use `gh workflow run macos-validation.yml --ref <code-ref>` or `gh workflow run hwinfo-probe-validation.yml --ref <code-ref>`. New optional hosted execution is deferred before registration; prior jobs do not prove relocated workflow execution. Dispatch authorizes build/synthetic validation only, never hardware acquisition. No HWiNFO mapping/parser, monitoring execution, driver or physical sensor testing is authorized. Existing manual QAM diagnostic workflow and its exact ref restrictions remain unchanged.

Future milestones retain relevant local and standard application checks, exact-commit Windows Desktop CI, packaging, manifests, diagnostics and license inventories; physical Windows acceptance applies when behavior warrants it. Do not automatically require hosted macOS packaging or unrelated standalone probe tests. Historical totals are 199 frontend + 121 Rust application = 320 application tests, plus six optional standalone synthetic CLI tests = 326 when all suites run, with two intentionally ignored exporters. Do not report historical totals as new results.

Step 6D historical Decision C remains correct under its original architecture. [Step 6D.1 research](docs/decisions/step-6d1-hardware-monitoring-architecture.md) selects **Decision B — Credible architecture, conditional feasibility** for an optional isolated .NET monitoring helper with an ordinary-user main application. LibreHardwareMonitorLib 0.9.6 / official PawnIO 2.2.0 / embedded modules 0.2.2 are researched candidates, not adopted dependencies. Driver security/provenance, protection compatibility, minimum CPU initialization, failure semantics, intended-client authentication and complete consumer licensing remain gates. No prototype or physical execution is authorized. Production CPU/GPU temperature and measured fan RPM remain unavailable with false capabilities; asInvoker/uiAccess=false, v0.5.0-alpha.2 and all battery/controller/lifecycle contracts remain unchanged.

## Current milestone — W3.1A.2 standalone resource screening and harness completion

The owner approved [Version 0.3 and W3.1A.2](docs/decisions/w31a2-p08-resource-screening-and-harness-completion.md) before physical resource measurements. Verified W3.1A.1 PR #41 merged at `0b5c8c32ef67187cc0c67a948236c4af9080b0a4`; actual main-push CI [47755130440](https://github.com/weiliang79/nepteer/actions/runs/47755130440) passed. Reviewed feature and starting-main tree `9566f06c8eda3b9fef9163a6da2bfb8605b41c77` match exactly; no intervening changes.

Version 0.3 is **coarse standalone screening**, not precise actual CPU-duration assurance: per invocation latency target/ceiling 50/100 ms; returned user+kernel CPU target/ceiling 25/50 ms (250000/500000 native 100 ns ticks); positive native cycles with no numerical ceiling; lifetime peak working set target/ceiling 8/16 MiB (8388608/16777216 bytes). Peak commit uses the same supplementary memory limits. Targets are desirable, ceilings inclusive and independent per sample. Returned-zero CPU with positive cycles is eligible with explicit precision qualification, never zero CPU consumption. Complete valid reports and confirmed zero remaining owned children are mandatory.

The unapproved reference-workload/cycle-ceiling/calibration proposal is superseded prospectively. Historical W3.1A/W3.1A.1 decisions and evidence remain unchanged. The existing isolated Rust workspace now implements fixed W2 identity checks, retained-handle accounting, restricted standard-handle inheritance, bounded original stdout/stderr preservation, separate timeout/cleanup outcomes and an external exact-integer evaluator. Controlled Windows validation has passed; exact-final CI and independently verified artifact provenance accompany delivery and are required for readiness. No original W2 execution occurs here. Synchronous native calls/exceptional cleanup have no hard total deadline guarantee; CPU precision and standalone-versus-production limitations remain explicit.

A proposed complete W3.1B procedure has exactly five explicit one-shot measurements, no calibration/loop/retry. Review/merge and separate owner authorization are required before physical execution. W3.1C independently assesses actual evidence and P08; **P08, full W3 and W4 remain unresolved/gated**. Preserve production, W1/W2, battery/controller/QAM/lifecycle, ordinary privileges, manifests, version and all backend rights/trust/physical/control requirements. Commit/push and opt-in controlled Windows CI are authorized on `feat/w31a2-resource-screening-harness-completion`; no automatic PR, merge or release.

Exactly one recommended next action: **Review W3.1A.2 implementation, policy, artifact and procedure; after merge and verified actual main CI, separately authorize W3.1B.**

## Historical W3.1A.1 — CPU evidence and harness admission review

The [W3.1A.1 decision record](docs/decisions/w31a1-p08-cpu-budget-and-harness-completion.md) follows verified W3.1A PR #40, merge `29945ce0086e0921ddaebcee592056e4f3d1381c`, and successful actual main-push [CI 47742215207](https://github.com/weiliang79/nepteer/actions/runs/47742215207). The reviewed feature and starting-main trees match exactly. The [historical W3.1A partial investigation](docs/decisions/w31a-p08-resource-measurement-harness.md) and its verified original evidence remain unchanged.

**Partial CPU methodology: no physical harness or reference executable is admitted.** Native cycles distinguish the tested bounded work levels; conventional CPU-time effective precision remains unestablished. Step 6I does not mandate the provisional 5/10 ms thresholds, but a stable synthetic workload does not itself justify a maximum W2 CPU allowance. No independently justified reference workload, multiplier or calibration variability limit is established; no target-specific CPU ceiling is known. The combined CPU-time/cycle method remains a candidate requiring budget resolution.

The isolated test-only workspace preserves retained-handle peak working-set experiments, adds exact CPU characterization and replaces blocking line handshakes with deadline-checked controlled pipe pumping. Individual synchronous native calls and exceptional cleanup have no hard total deadline guarantee. Physical identity enforcement, arbitrary-output capture and complete exceptional ownership remain unimplemented; there is no W3.1B executable artifact or physical CLI. Production and W1/W2 behavior/dependencies remain unchanged.

Numerical latency/memory proposals remain unapproved. Reference calibration, budget review/freeze, separate W2 acceptance authorization and W3.1C independent assessment must remain distinct. No live W2 acquisition or physical calibration occurs here. **P08, full W3 physical acceptance and W4 remain unresolved.** Preserve all backend rights/trust/physical/control gates and battery/controller/QAM/lifecycle contracts. Commit/push and opt-in fixture CI on `feat/w31a1-cpu-budget-harness-completion` are authorized; no automatic PR, merge or release.

Exactly one recommended next action: **Review and specify the independently motivated CPU-work allowance and calibration variability requirement before admitting a physical harness.**

## Historical W3 — Physical acceptance evidence (P2)

The [W3 assessment and evidence ledger](docs/decisions/w3-steam-deck-physical-acceptance.md) independently reviews the owner's December 7, 2026 Steam Deck LCD / Windows 11 evidence: all 43 archive members and both separate screenshots, ten successful native reports, 70 valid capability observations and 40 successful acquisition families. Exact memory arithmetic, single-group topology, uptime progression and fresh standalone acquisition after owner-attested sleep/resume are corroborated. W2 [PR #38](https://github.com/weiliang79/nepteer/pull/38) merged at `9665807c72afee900048814da0e68bdaa90bc6ab`; actual main-push [Desktop CI 47670369046](https://github.com/weiliang79/nepteer/actions/runs/47670369046) succeeded. Its tree equals reviewed diagnostic source `b41e1287a859bfdcb946138bba420d9232be05ca`.

**Qualified evidence closure only: full physical acceptance and W4 readiness remain incomplete.** Ten P01–P12 requirements are established within observed scope; P07 records successful-path visibility with physical faults not observed; P08 is partial because precise CPU consumption and peak working set remain unestablished. Eight direct invocations average 15.7726 ms; this selects no polling interval or production resource budget. Original evidence remains private and is identified by hashes in the ledger; it is not committed.

W3 is documentation/evidence assessment only. No additional physical testing or diagnostic execution is authorized. Production MEM01–MEM05, CPU03 and SYS01 remain unavailable; WindowsDiagnosticV1 is diagnostic-only and W1 registration remains `cfg(test)`. Preserve independent domain ownership, all battery/controller/QAM/lifecycle contracts, dependencies, workflows, manifests, ordinary privileges, v0.5.0-alpha.2 and every thermal/cooling/APU/GPU/FPS/control licensing, trust and physical gate. Existing W2 standalone source and historical records remain unchanged. Branch: `docs/w3-steam-deck-physical-acceptance`; commit/push and unchanged ordinary exact-ref Desktop CI are authorized; PR creation/merge/release and W4 are not.

Exactly one recommended next action: **Review this documentation branch; after review/merge and successful actual post-merge main CI verification, separately authorize a narrowly scoped P08 resource-evidence follow-up with an approved measurement method and budgets. Resolve that gate before separately assessing and authorizing W4.**

## Historical W2 — Native system snapshot diagnostic (P1B)

[W2 implementation and acceptance record](docs/decisions/w2-native-system-snapshot-diagnostic.md) documents the standalone Windows x64 diagnostic for MEM01–MEM05, CPU03 and SYS01. W1 merged in PR #37 at `e36755c95a808ee04684fe9f192640a5c9c94643`; actual main-push Desktop CI `47663639646` succeeded. Branch: `feat/native-system-snapshot-diagnostic`.

The independent `tools/system-snapshot-diagnostic/` target includes W1 directly, with a distinct WindowsDiagnosticV1 source and one diagnostic owner. Production registration remains `cfg(test)`; battery, IPC, bindings, frontend, privileges and application dependencies stay unchanged. Build/test/package only: **no live acquisition or physical acceptance in W2**. All seven capabilities remain unavailable in production pending separately authorized W3 and W4. The README.txt in that directory documents explicit invocation, JSON schema and exit codes.

Desktop CI retains its existing application job and adds only an opt-in manual `build_system_snapshot_diagnostic=true` job on main/the exact W2 branch. It builds and tests fixtures, verifies the actual x64 manifest/imports, and uploads a separate diagnostic artifact without invoking acquisition. Existing optional and QAM workflows remain unchanged/not run. Commit/push and exact-commit CI/artifact verification are authorized; PR creation/merge and W3/W4 are not.

Exactly one recommended next action: **Review and complete the W2 implementation PR, merge it, verify successful actual post-merge main CI, then separately authorize W3 — Steam Deck Physical Acceptance (P2) using the exact reviewed and verified diagnostic artifact.** Resolve any genuine W2 blocker first.

## Historical W1 — System snapshot contracts (P1A)

[W1 implementation and acceptance record](docs/decisions/w1-system-snapshot-contracts.md) covers original Rust contracts and synthetic validation for MEM01–MEM05, CPU03 and SYS01. Step 6I merged in PR #36 at `cb1dc716bd8745be5449f280cbbf19d4e7bde239`; actual main-push Desktop CI `47643921309` succeeded. Branch: `feat/system-snapshot-contracts`.

The isolated `apps/desktop/src-tauri/src/system_snapshot/` module is registered only under `cfg(test)`. No native acquisition, production metric, diagnostic executable, dependency, workflow, battery, IPC, generated binding, frontend or privilege change is authorized. Production memory, CPU topology and system uptime remain unavailable. Existing battery/Mock/controller/lifecycle contracts and all independent backend gates remain unchanged. Run focused tests with `cargo test -p nepteer --lib system_snapshot --locked`, plus current application regressions; dispatch unchanged Desktop CI on the exact final branch commit. Optional hosted suites remain not run/outside scope. Commit/push is authorized; PR creation/merge and W2 are not.

Exactly one recommended next action: **Review and complete the W1 implementation PR, merge it, verify successful actual post-merge main CI, then separately authorize W2 — Ordinary-User Native System Snapshot Diagnostic (P1B).**

## Historical Step 6I — Architecture only

The [unified hardware provider architecture](docs/decisions/step-6i-unified-hardware-provider-architecture.md) selects **Decision C — Unified application-facing contracts with independent provider domains** (Alternative C in that record). Rust owns authoritative domain state, eligibility, source identity, validity and bounded publication. Battery, system snapshots/CPU intervals, GPU accounting/vendor sessions, CPU thermal, cooling, APU and presentation retain independent acquisition, timing, resources and failure boundaries. Monitoring and control have separate authority. No backend is adopted or implemented.

Verified Step 6H predecessor: [merged PR #35](https://github.com/weiliang79/nepteer/pull/35), squash `4da07e97de8fd5bfa4b9d4a165a988d3265787ed`, successful actual [main push Desktop CI 47616454969](https://github.com/weiliang79/nepteer/actions/runs/47616454969), one Windows job/all 27 recorded steps successful. Reviewed `b0c2feb94fab1ebc8cfdc1f67a8ccc7a3d18c4ba` and squash/current starting origin/main trees equal `b50ecaa51e324fbfc092a392e9de0fce9683cf95`; no intervening changes. Branch `research/unified-hardware-provider-architecture` starts directly from that baseline. Predecessor CI is separate from final Step 6I delivery.

Preserve every Step 6C battery admission/identity/cache/scheduler/handoff/visibility/epoch/generation/manual/AC/charge/Mock contract, both lifecycle corrections, QAM/input/window behavior, ordinary privileges, asInvoker/uiAccess=false and v0.5.0-alpha.2. Production CPU/GPU temperatures and measured fan RPM remain unavailable/capabilities false; no new system/FPS/frame-time metric or hardware control is enabled. Historical decisions and screenshot bytes remain unchanged.

Step 6G Decision A remains narrow to MEM01–MEM05/CPU03/SYS01 future snapshots. Step 6H Decision B remains conditional official PresentMon v2.6.1/API3.4 shared-service preference, PresentData secondary and pinned CLI diagnostic reference; process lifetime/stream attribution, independent collection/publication and unresolved G13 loss/continuity stay mandatory. CPU/PawnIO, ADLX, cooling and APU rights/trust/physical/control gates remain independent. No automatic fallback weakens privileges, semantics, rights or safety. Research and future acceptance specifications are not physical results.

Step 6I authorizes documentation, existing regressions, commit/push and exact-ref ordinary Desktop CI only. No production code/models/bindings/IPC/UI/provider/scheduler/dependency/lockfile/workflow/version change, candidate prototype/build/loading/execution, hardware/ETW/process inventory, service/driver installation/start, control/security change, benchmark, agreement acceptance, upstream contact or automatic PR/merge. Optional hosted suites remain not run/outside scope.

The roadmap uses local work-package names, not new global step numbers: W1 synthetic system snapshot contracts → W2 standalone native diagnostic → W3 physical acceptance → W4 production slice; each requires separate authorization. Independent ordinary telemetry need not wait for privileged candidates. W5 interval/GPU/context slices and W6–W8 conditional backends/privileged monitoring/control retain their own gates.

Exactly one recommended next action: **Review and complete the Step 6I architecture PR; merge it, verify successful actual post-merge main CI, then separately authorize W1 — System Snapshot Contracts and Synthetic Validation for MEM01–MEM05, CPU03 and SYS01.** No subsequent package starts automatically.

## Historical Step 6E — Cooling architecture research

The [Steam Deck cooling architecture decision](docs/decisions/step-6e-steam-deck-cooling-architecture.md) selects **Decision B — Credible but conditional**. Preferred conditional measured system-fan RPM architecture: an original narrow UMDF 2 device-specific driver in the legitimate Valve ACPI device stack, consumed by an ordinary-user standalone native process. Valve source distinguishes measured RPM, requested target and fan fault; exact Windows VLV0100 binding/firmware, signing/distribution, rights/trust, validity/freshness and monitoring-only ownership preservation remain gates. KMDF is secondary if actually required. No existing additional-driver-free Windows fan API or acceptable official Jupiter PawnIO cooling module is established. Generic EC access lacks target semantics and Windows/firmware arbitration; SDT/HC InpOut paths are reference-only and unsuitable for adoption.

Manual control and custom fan curves remain **blocked** by ownership, operating-domain, validated thermal-input and restoration/abnormal-failure prerequisites. Source-visible normal EC-return attempts do not establish independent restoration or a firmware watchdog. Monitoring and control are independent; no candidate is adopted and no driver/consumer/prototype is implemented, compiled, installed or executed. M01–M24/S01–S24 are future specifications, not executed acceptance tests.

Verified predecessor: [merged PR #31](https://github.com/weiliang79/nepteer/pull/31), squash `d0213457ef5906fd86adf5772cf9e00ad927a3a9`, actual successful [main push Desktop CI 47490891489](https://github.com/weiliang79/nepteer/actions/runs/47490891489), one Windows job/all 27 steps successful. Reviewed `36a47bacbae1a9736289e8aa474d55abb8cd273e` and squash trees both equal `5d4c59182caef14566f85dac7122e5287745ffb6`; no intervening main changes at branch creation. Branch `research/steam-deck-cooling-architecture` starts directly from verified origin/main. Final research SHA/CI/artifact are delivery evidence, distinct from predecessor evidence.

[Step 6D.1D](docs/decisions/step-6d1d-native-cpu-thermal-alternatives.md) remains Decision B for the independent original PawnIOLib/restricted PawnIO/PawnPP/signed AMDFamily17 CPU thermal graph; ADLX 1.1.0.44 remains the independent conditional GPU candidate under 6D.1C. Neither supplies validated custom-curve inputs or system-fan attribution. Historical 6D C, 6D.1/1A/1B/1C B, corrected CPU-only screenshots and unsent licensing/provenance questions remain unchanged. CPU/GPU temperatures and measured fan RPM stay unavailable/capabilities false. Preserve all battery admission/identity/cache/scheduler/visibility/epoch/generation/freshness/AC/charge/Mock contracts, ordinary privileges, asInvoker/uiAccess=false and v0.5.0-alpha.2.

User-approved research-first sequence: **6D.1D CPU thermal → 6E cooling → 6F APU power/performance → 6G ordinary-user system performance → 6H FPS/frame-time → 6I unified provider architecture**. Each later milestone needs separate authorization. Proposed 6D.2–6D.4 implementation/physical stages and P1A/P1B/P2/P3 are deferred pending research consolidation and applicable gates. P0 authorizes static research/documentation/application regressions only: no hardware/ACPI/EC/register/kernel-memory access, driver/module/runtime/cooling execution, candidate compilation, consumer/binding/dependency/helper/prototype, control/ownership/thermal changes, security/privilege change, agreement acceptance, upstream contact or legal commissioning. No production/CI change or automatic PR/merge.

Exactly one recommended next action: **Review and complete the Step 6E research PR; after merge and successful actual post-merge main CI verification, separately authorize Step 6F — APU Power and Performance Control Research.** Carry cooling ownership/restoration/arbitration, driver signing/trust and CPU/ADLX rights/physical prerequisites into consolidated review; do not repeat equivalent source surveys or begin later work automatically.

## Historical Step 6D — CPU temperature feasibility reassessment

**Decision C — No suitable acquisition path established.** The [focused research and acceptance record](docs/decisions/step-6d-cpu-temperature-feasibility.md) traces SDT 0.7.4 CPU_T through LHM 0.9.1's matching Core (Tctl/Tdie) sensor to Ring0 PCI access, including selection writes and monitoring-driver initialization. The CPU name match avoids the GPU-specific mismatch, but does not establish safe read-only ordinary-user acquisition. Physical semantics, actual runtime path, freshness and complete consumer provenance/licensing remain qualified. No CPU implementation is authorized.

Verified [PR #24](https://github.com/weiliang79/nepteer/pull/24) merged at `ce2eedf9ffb06936246e9a31fc178b69c33d70cc`; actual main push [Desktop CI 47153780026](https://github.com/weiliang79/nepteer/actions/runs/47153780026) succeeded on that SHA. Reviewed feature/squash trees match exactly, with no intervening main changes. Research branch: `research/cpu-temperature-feasibility` from verified origin/main.

Step 6C battery work is complete. User-reported Steam Deck LCD / Windows 11 acceptance at `cd8e0ba3ac1e5297c1d17120cff8d87633a0a145`: **B01–B14: 14 passed, 0 failed, 0 not observed**, including conditional B06. Valid 93% with Unknown charge state conforms to conservative conversion; raw Windows flags and charging policy remain unverified. This supersedes historical pending summaries without changing historical decisions or evidence.

This research enables no sensor. Live CPU/GPU temperature and measured fan RPM remain unavailable with false capabilities; Mock remains explicitly simulated.

Preserve the entire Step 6C battery contract: two actual power slots/zero waiters, one-shot zero-wait identity, one scheduler/five seconds after completion, one outstanding automatic operation/zero backlog, one unacknowledged result per consumer, visibility/epochs, foreground priority, both lifecycle corrections and native/renderer fences. All source/bindings/dependencies/permissions/manifests/workflows and v0.5.0-alpha.2 remain unchanged. GPU and measured fan remain deferred; screenshots and historical research remain unchanged. Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh remain.

Exactly one next action: **Review and merge the documented blocked conclusion through a research PR, keeping production CPU temperature unavailable until genuinely new evidence warrants reconsideration.** Do not open/merge the PR automatically or begin Step 6D.1, 6E, 6F or physical testing.

## Historical Step 6C.3 — Battery power source and charge-state clarity

Step 6C.3 exposes the already acquired Windows ACLineStatus independently of charge state. The [implementation and acceptance record](docs/decisions/step-6c3-battery-power-source-clarity.md) selects authorized Alternative B: one new PowerSource enum and required Snapshot `powerSource` field (`offline`, `online`, `unknown`), synchronized generated bindings and shared Dashboard/QAM text. AC 0 maps Offline, 1 Online, all other bytes Unknown; acquisition failure yields Unknown. Existing percentage, charge-state, status and issue conversion remains unchanged. Online power does not prove active charging; 95% may truthfully show **Plugged in · Charging state unknown**. NoBattery uses literal external-power text and no charging claim.

Verified [PR #23](https://github.com/weiliang79/nepteer/pull/23) squash baseline: `feb99f43560a4047d729344f999e442a5d59a33f`; actual successful main push [Desktop CI 47086266309](https://github.com/weiliang79/nepteer/actions/runs/47086266309). Reviewed feature and squash trees match exactly; no intervening main changes. Branch `feat/battery-power-source` starts from verified origin/main. No PR is opened or merged automatically; Step 6C.3 physical testing remains separately authorized.

Step 6C.2 user-reported Steam Deck LCD / Windows 11 acceptance is complete: tested commit `63772b0d233a6709ddac87033555e9e7d40aeb32`, **W01–W14: 14 passed, 0 failed, 0 not observed**. This supersedes historical pending summaries below without rewriting historical evidence. The 95%/Unknown observation while physically connected conforms to the conservative contract; exact Windows flags and charging-policy explanation remain unverified. Final same-commit [feature CI 47067204744, attempt 2](https://github.com/weiliang79/nepteer/actions/runs/47067204744) succeeded after a hosted Windows runner communication interruption; no precise root cause is asserted.

The additive required field changes the complete Snapshot schema; strict external consumers/old fixtures may need updating. All existing fields and meanings, get_telemetry invocation, automatic event envelope and byte-identical separate automatic transport declarations remain. Manual and automatic results replace power/battery/time together; pending work retains display, failure marks the whole retained Snapshot previous, and new Unknown replaces known power. Stale events cannot contaminate newer manual/Mock results. Mock adds simulated Offline with its original samples and no host power read or periodic update.

Preserve C01–C29 and R01–R45, including both lifecycle corrections: one native scheduler, five seconds after completion, one outstanding automatic operation, zero backlog, one unacknowledged event per consumer, visibility/epochs and foreground priority; two job-owned power slots/zero waiters; one-shot zero-wait identity. Production scheduler/coordinator/automatic transport are unchanged. Five seconds is not a response deadline; scheduling cancellation is not native cancellation or bounded shutdown. Preserve controller/HID, focus/navigation, preferences, unsupported production sensors, permissions/capabilities, dependencies/lockfiles, CSP/manifests/installer privileges, v0.5.0-alpha.2, historical research/screenshots and exact-true/manual-only Slow Refresh. Only the exact feature branch is added to ordinary CI; runner matrix/concurrency/manual authorization remain unchanged. No sensor research, new acquisition, notification API, charging control or hardware execution.

Exactly one next action: **Review the Step 6C.3 implementation and CI evidence before authorizing Steam Deck LCD / Windows 11 hardware acceptance.**

## Historical Step 6C.2 — Automatic battery telemetry refresh

Step 6C.2 implements visibility-aware automatic refresh of existing Windows battery telemetry. The [decision and acceptance evidence](docs/decisions/step-6c2-automatic-battery-telemetry-refresh.md) select one native scheduler, a five-second delay after completion, one outstanding automatic operation and zero automatic backlog. The user explicitly approved one interest command, one targeted result event, one exact command permission for the existing main/QAM consumers and separate transport bindings. Existing Snapshot, `get_telemetry` and existing generated bindings remain unchanged. Step 6C.2 physical acceptance remains separately authorized; do not execute hardware testing or merge automatically.

Verified baseline: [PR #22](https://github.com/weiliang79/nepteer/pull/22) merged at `c94013d919b4fbddbf43091bfebfa15d4c993042`, with successful main push [Desktop CI 47015112058](https://github.com/weiliang79/nepteer/actions/runs/47015112058). Branch: `feat/automatic-battery-refresh`. No intervening main changes; reviewed Step 6C.1 implementation tree matches the squash. Final implementation CI/packaging/artifact evidence is recorded in the delivery and PR; baseline CI is not new implementation evidence.

The user reports Step 6C.1 H01–H13: **13 passed, 0 failed, 0 not observed**, on Steam Deck LCD / Windows 11 at tested commit `9fdcc490df28622225b972f690738200970a853d`. Model Unavailable with other information correct and no automatic percentage increment while charging conform to that contract. This supersedes historical pending-acceptance summaries below; no historical matrix is rewritten. Model investigation stays closed. Step 6C.2 has no physical acceptance result yet.

Dashboard battery-section interest and native visible/not-minimized state are required; QAM needs interest plus native visibility/current epoch. Neither requires Dashboard keyboard focus. Both visible consumers share one actual automatic result and its original retrieval timestamp. Hidden/inactive consumers stop periodic acquisition. Mock/non-Windows Auto never receive periodic Windows reads. Quiet updates retain display/control/focus continuity; completed failure marks retained data previous, while explicit unknown/no-battery/error snapshots replace old values. Manual reads stay fresh and usable; old automatic delivery is fenced. One unacknowledged event per consumer prevents a stalled renderer accumulating results.

This narrowly supersedes Step 6C.1's polling prohibition for eligible visible Windows battery consumers. Preserve two power slots/zero admission waiters, one-shot zero-wait WMI identity, checked native generations, battery conversion, Mock samples, unsupported production CPU/GPU/fan, controller/HID/preferences, dependencies/lockfiles, CSP/manifests/installer privileges, v0.5.0-alpha.2 and exact-true/manual-only Slow Refresh. Only `feat/automatic-battery-refresh` is added to ordinary CI; `macos-26-intel`, concurrency and manual diagnostic authorization are unchanged. Scheduler cancellation stops future scheduling/delivery interest; it does not cancel native work or bound total shutdown. Historical sections below retain their original scope and evidence.

## Historical Step 6C.1 — Battery telemetry resilience implementation

Step 6C.1 implements merged Step 6C Decision A. The [implementation record](docs/decisions/step-6c1-battery-telemetry-resilience-implementation.md) maps C01–C29 to deterministic native/IPC/React evidence and records validation separately from physical acceptance. Baseline: PR #21 squash `fd199ae9f4b1b117d96dae0e4bfa3fa2c6284de2`, successful [post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/46885445502). Branch: `feat/battery-telemetry-resilience`; no automatic merge.

One application-managed coordinator serves both windows and every Windows provider. Two power permits are reserved before executor submission and remain owned by actual operations after caller abandonment or provider changes. Excess Windows requests fail `Telemetry is busy; try refreshing.`; Mock bypasses Windows admission. One dedicated, lazily launched identity thread consumes the session's sole attempt. Snapshot assembly observes identity without waiting. Ready metadata is bounded to 1024 UTF-8 bytes per field and reused only for Windows; empty/failure is terminal until restart. No battery cache, retry timer, polling or persistent identity state.

Checked internal provider generations reject stale success and failure while renderer request fences remain authoritative for same-provider ordering. Shutdown closes admission/publication and detaches identity without joining; existing controller/QAM cleanup barriers remain. Native WMI cancellation, cleanup while blocked, a battery latency maximum and bounded total shutdown are not established. Physical Steam Deck LCD / Windows 11 acceptance remains pending separate authorization.

The explicitly approved frontend amendment keeps the existing provider selector available during pending work so Mock can be chosen; manual Refresh remains disabled while loading. Late Windows responses cannot overwrite the newer request. The Dashboard notice now explains that Refresh reads battery again while device information may remain unavailable for the session. Layout, options, QAM production code and preferences are unchanged.

Public IPC/DTOs/bindings, dependencies/lockfiles, battery conversion, mock samples, unsupported production CPU/GPU/fan, controller/HID, permissions/manifests, installer privileges, version and manual workflow authorization are unchanged. Only this exact branch is added to ordinary CI. After hosted arm64 capacity cancelled macOS CI before execution, the user separately approved the sole matrix-label change from `macos-latest` to `macos-26-intel`, keeping all validation/packaging steps identical. Native CI now covers macOS x64; additional local macOS ARM packaging passed. Step 6B remains closed; corrected screenshots confirm CPU-labelled temperatures and no GPU temperature. Preserve Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh, restoring normal output after checks. Historical milestone restrictions below retain their original scope.

Exactly one recommended next action: **Review the Step 6C.1 implementation and its CI evidence before authorizing Windows hardware acceptance.**

## Historical Step 6C — Battery telemetry resilience design

**Decision A — bounded architecture specified for separately authorized implementation.** The [design and acceptance contract](docs/decisions/step-6c-battery-telemetry-resilience.md) confirms that the current sequential Windows power/WMI snapshot can withhold completed battery data while optional identity has not returned. Proposed Alternative B keeps one session-wide identity attempt on a dedicated thread, zero identity wait, no queued identity work, at most two submitted/running power tasks and no power admission wait queue. A blocked identity operation remains occupied without replacement; subsequent battery reads do not depend on it. One successful normalized Windows identity entry may be reused for the session; failure/empty results stop further identity admission until restart. No battery cache, polling or native cancellation claim.

Research baseline is merged Step 6B.9 / [PR #20](https://github.com/weiliang79/nepteer/pull/20), `9a268a788581905ddb6cfab3b695c3b283c41cbf`, with actual successful main push [Desktop CI 46875001894](https://github.com/weiliang79/nepteer/actions/runs/46875001894). Work on `research/battery-telemetry-resilience`; commit/push validated documentation and only the exact ordinary-CI branch filter. Do not merge automatically. Production implementation, DTOs/bindings, dependencies/lockfiles, permissions, manifests, installer identity/privileges, controller/QAM/preferences and manual diagnostic triggers/refs remain unchanged. A blocked power call and total shutdown remain outside the proposed WMI-isolation guarantee.

Step 6B is closed: corrected screenshots show CPU 65.0°C/63.8°C, no GPU temperature and unavailable fan RPM; earlier successful GPU-temperature claims remain superseded. Preserve Step 6B.9 evidence unchanged. CPU/GPU/fan remain deferred and production null/false. No Step 6B.10, repeated hash comparison, new screenshots, monitor survey, WMI research query, probe or physical execution. Step 6B.2 stays unmerged and is not imported. Preserve Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh, with normal output restored after verification.

Exactly one next milestone: **Step 6C.1, narrowly scoped battery telemetry resilience implementation, only after separate explicit approval**. Its scope is the selected native contract, internal provider-generation fence, minimal truthful Dashboard retry copy and deterministic C01–C29 acceptance tests, without a new wire schema or dependency. Step 6C itself implements none of these. No physical test is authorized.

## Historical Step 6B.9 — GPU display reconciliation

**Decision C — bounded to the inspected ordinary official GPU_T path.** The supplied screenshots reconcile the presentation: CPU is 65.0°C in Detail and 63.8°C in Full; neither displays GPU temperature, and both show unavailable fan RPM. Fan Control v0.7.4 shows Default, `KernelDriversLoaded: False`, blank sensor fields and blank CurrentRPM. The earlier successful-GPU-temperature claim is withdrawn. Compiled `GPU Temperature` versus default `GPU Core` exact-name mismatch and missing-field omission remain established; no applicable rename/fallback or successful physical GPU acquisition is demonstrated. Runtime getter, freshness and standard-user support remain unresolved.

Exactly one recommended next action: defer further GPU-temperature investigation and retain unavailable standalone telemetry. The requested three screenshots have been directly inspected and embedded in the decision; no new screenshot, probe, settings change or hardware execution is requested or authorized.

The user reports all four installed binaries match the official release. Three supplied hashes match exactly; the supplied PerformanceOverlay.dll string has 63 hex characters and omits an F relative to the independently rehashed 64-character reference. The report preserves both strings and distinguishes that transcription correction from a device inspection. No repeated hash request.

Research changes only documentation, the three supplied screenshot evidence files and the exact `research/steam-deck-tools-gpu-temperature-display` ordinary-CI branch filter. Run standard checks, both license inventories, standalone synthetic checks, Markdown/local links/anchors/scope and both QAM output verifiers; restore normal output. Preserve native Windows/macOS packaging and existing extracted manifests, manual triggers/ref authorization, battery, controller/QAM and production null CPU/GPU/fan with false capabilities. No implementation, runtime loading, hardware execution, settings changes, elevation experiment, fan-mode change or third-party implementation reuse.

> Current evidence correction: any earlier successful GPU-temperature display claim in the historical material below is superseded by the Step 6B.9 screenshots. The visible temperatures are CPU-labelled; no GPU temperature is confirmed.

## Historical Step 6B.8 — Steam Deck Tools GPU temperature path

**Decision D** leaves the observed installation’s exact acquisition chain unresolved. The official overlay elevates unconditionally; its kernel-driver option changes runtime behavior, not the process token. LibreHardwareMonitor 0.9.1 has credible ADL temperature branches, but its `GPU Core` sensor differs from the overlay’s `GPU Temperature` lookup. Ordinary-user ADL support is plausible but unverified (classification B); no GPU-specific administrator requirement is established. See the [source/privilege decision](docs/decisions/step-6b8-steam-deck-tools-gpu-temperature-path.md).

One recommended next investigation: reconcile the installed Steam Deck Tools version/build and four relevant file hashes with official archives and matching immutable source, without launching monitoring or changing settings. No diagnostic implementation or physical execution is authorized. Production CPU/GPU/fan remain null/false, existing battery telemetry is unchanged, and no external monitor is required.

## Historical Step 6B.7 — Standalone GPU telemetry alternative paths

The [focused alternatives decision](docs/decisions/step-6b7-standalone-gpu-telemetry-alternatives.md) records **Decision B**. MIT-only ADLX remains MIT-only ADLX as the best specified technical candidate, with complete-consumer distribution/runtime clearance unresolved. ADL adds MIT headers alongside a restrictive SDK EULA, without verified Deck compatibility. DXCore documents a distinct temperature state, but its typed temperature output, sensor meaning and target support remain unverified. No provider is cleared to implement or ship.

Recommend one next milestone: **Step 6C — Battery telemetry resilience design**, explicitly deferring GPU temperature and ending the general sensor-research loop. No implementation, dependency, SDK execution or hardware access is added. Production CPU/GPU/fan remain null/false and no external monitoring application is required.

## Historical Step 6B.6 — ADLX Rust licensing and integration clearance

The [ADLX Rust clearance decision](docs/decisions/step-6b6-adlx-rust-licensing-clearance.md) recommends **B — conditional, further clarification required**. AMD's official Rust component has an explicit MIT grant; root §7 recognizes separately licensed components. The remaining questions concern ABI-only SDK header use, original consumer/executable obligations and installed-runtime terms. Raw bindings cover the GPU edge-temperature path, but the default loader needs hardening; compiled ABI and Valve-driver compatibility remain unverified. No diagnostic, dependency or hardware query is added. Production sensors remain null/false, with no external monitor requirement.

## Historical Step 6B.5 — ADLX experiment blocked by licensing

The [ADLX feasibility report](docs/experiments/step-6b5-adlx-gpu-temperature.md) delivers Outcome B: the pinned SDK agreement and official Rust component's MIT notice leave public source/artifact permission unresolved. No ADLX implementation, executable or artifact is delivered. The report records the official edge-temperature API, trusted-loading and freshness gaps, and a future manual procedure that remains blocked and separately authorized. Custom APU 0405 / Valve-driver compatibility is unknown. Production CPU/GPU/fan remain null with false capabilities; standalone Nepteer requires no external monitor.

## Historical Step 6B.4 — Standalone sensor architecture

The [standalone sensor decision](docs/decisions/step-6b4-standalone-sensor-architecture.md) evaluates CPU temperature, GPU temperature and measured fan RPM independently. Nepteer must not require another running monitor. CPU and Jupiter fan remain deferred; ADLX is the strongest conditional next GPU experiment, with unverified Valve-driver support and a material SDK licensing gate. No sensor or diagnostic is implemented here. Production readings remain null with false capabilities.

Step 6B.3 merged as [PR #14](https://github.com/weiliang79/nepteer/pull/14) at `8ef71e11c3f770e96ae8c7c3e03aa92e37a904a0`, with successful [post-merge CI](https://github.com/weiliang79/nepteer/actions/runs/46027156422). HWiNFO remains a research reference. Step 6B.2 remains on unmerged `experiment/windows-gpu-temperature-d3dkmt`; its user-reported successful query produced no admissible temperature, with no raw value disclosed. It was not imported. Historical records below retain their original context.

## Historical Step 6B.3 — HWiNFO interface investigation

The [HWiNFO shared-memory experiment](docs/experiments/step-6b3-hwinfo-shared-memory.md) is **interface blocked**: official consumer permission was found, but the full authoritative ABI/synchronization contract could not be retrieved. The isolated Windows x86_64 diagnostic builds with an ordinary-user manifest; both access modes report blocked without opening a mapping. No parser, sensor extraction or physical access is claimed. CI runs synthetic CLI tests and packages a clearly labeled standalone artifact only. Production CPU/GPU/fan stay null with false capabilities. HWiNFO is separate and user-managed; its sharing expiry is respected. Hardware testing remains pending a reviewed implementation and deliberate user authorization.

## Historical milestone: Step 6B.1 Windows sensor feasibility research

The [sensor feasibility decision](docs/decisions/step-6b1-windows-sensor-feasibility.md) audits telemetry and evaluates CPU temperature, GPU temperature and fan RPM separately. No sensor access is implemented: Windows keeps all three unavailable. GPU adapter temperature through documented D3DKMT is the first investigation candidate; LCD/Valve-driver support, attribution and freshness remain unknown. CPU/fan and monitoring-tool integration are deferred. [Safe manual discovery](docs/decisions/step-6b1-windows-sensor-feasibility.md#16-proposed-safe-manual-physical-discovery) is pending; no drivers, elevation or register probes.

Step 6A merged as [PR #12](https://github.com/weiliang79/nepteer/pull/12) at `8d54db41b8995274ccbe37f57257988bb38dd08f`, recording user-reported LCD/Windows 11 acceptance, 12/12 passed. [Post-merge CI](https://github.com/weiliang79/nepteer/actions/runs/45934968732) succeeded. Earlier pending text below is historical and does not replace this evidence. Research does not validate new sensors.

## Historical milestone: Step 6A functional QAM Settings

Step 5F is merged as PR #11 at `a18c6ae47a892c403aff4473c3234fa273b1f1a5`. The PR records user-reported Steam Deck LCD / Windows 11 acceptance, 10/10 passed. [Post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/45866445385) completed successfully on that exact commit. Historical pending statements below describe their original handoffs; they do not replace that later evidence. Step 6A hardware acceptance is pending.

QAM → Settings now offers **Dark / Light** and **Celsius / Fahrenheit**. Selection applies immediately and stays focused. Dashboard and QAM share the same preferences and local persistence key; field-wise revisions and same-origin browser messaging reconcile changes from either window. A storage failure keeps session choices and displays an unsaved warning; a missing messaging API displays a synchronization warning. Real WebView2 delivery and restart persistence must pass the [Windows checklist](docs/WINDOWS_TESTING.md); Chromium integration evidence alone does not validate the target platform.

Collapsed controller order remains Close → Refresh → Performance → Controller → Display → Settings. Expanding Settings adds Dark → Light → Celsius → Fahrenheit. Up/Down wraps approved visible controls; A activates; B collapses and focuses Settings, then closes on the next B. Left/Right remain no-op and held buttons do not repeat. Tab/Shift+Tab, Enter/Space, Escape, mouse and touch work without arming. The scrollable section area retains large targets and actual-focus outlines in either theme. Battery refresh and external updates do not move focus.

The TEST ONLY manual workflow additionally permits `feat/qam-functional-settings`; normal output still excludes Slow Refresh and its delay chunk. No Rust, HID/parser/mappings, arming/deadlines, reader ownership, queue, claim/completion, visibility epochs, foreground/cleanup, bindings, permissions/CSP, manifest, installer identity/privileges, dependency graph or runtime-version changes. Step 5D desktop-only/pass-through and Step 5F press-edge-only decisions remain authoritative. No automatic arming, game-input interception/isolation, hardware writes, drivers, services or held-repeat.

An independently implemented, read-only handheld companion targeting **Windows 11 on Steam Deck LCD**, developable on macOS with Tauri 2, Rust, React and TypeScript.

Windows defaults to **LIVE WINDOWS**: actual battery percentage/charging status from `GetSystemPowerStatus` and manufacturer/model from a local WMI query selecting only those fields. Missing, unknown and failed readings remain unavailable; zero remains a valid value. CPU/GPU temperatures and fan RPM are not implemented in the real provider. LCD/OLED identification remains unverified.

macOS uses the preserved **MOCK DATA** provider. On any host, Settings → Telemetry provider → Mock samples deliberately selects fixed development samples. This selection resets to Automatic at restart; it is never a fallback for failed Windows reads. Theme/units persist separately. Telemetry refresh is manual, with an additional read on QAM open/provider change: no timer, subprocess, service, driver, unique-identifier collection or hardware write is added.

## Historical Step 5F interaction refinements

Step 5C.2 passed user-reported Windows Steam Deck acceptance. The [controller input-routing decision record](docs/decisions/step-5d-controller-input-routing.md) recommends retaining **desktop-only controller navigation** and non-invasive touch/keyboard alternatives. QAM navigation observes buttons without suppressing input to games or other tools. Research does not identify a universal supported isolation API under the current safety boundaries; controlling game-visible virtual output or device filtering would require separate architectural/security approval. Step 5E improves setup, guidance and readiness messages without changing native input behavior or the runtime version. The user reports Step 5E hardware acceptance complete on Steam Deck LCD / Windows 11, including pending-refresh interaction and safe cleanup; this does not establish input isolation.

Step 5F adds a QAM-only outline tied to actual DOM focus in dark/light themes, explicit approved focus targets and predictable recovery to Close (or the first available control) only when an explicit controller action finds missing/hidden focus. No activation occurs on that recovery. Hover has no focus outline; expanded sections use +/−, `aria-expanded` and a separate content border, so expansion can remain while focus moves elsewhere. Refresh and Slow Refresh retain the accepted busy-focus behavior; no async update resets focus. Mouse/touch use the browser's actual focused element without forced pointer focus handlers. New Step 5F Windows/WebView2 visual acceptance is pending.

**Held-repeat remains disabled.** Holding D-pad emits no repeated navigation. The [feasibility note](docs/decisions/step-5f-dpad-held-repeat.md) proposes only a separately approved future experiment, not an implemented feature. Existing native input, lifecycle, permissions, explicit arming and desktop-only/no-isolation boundaries are unchanged.

### Retained test-only focus diagnostics

Only explicit `VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS=true` builds show **TEST BUILD ONLY / Test Slow Refresh (5s)** in QAM. Normal artifacts exclude the button and delay module. The separately named test Windows artifact uses the same application identity: exit Nepteer before replacing it and never run both instances. See [build instructions](docs/DEVELOPMENT.md#temporary-step-5e-qam-slow-refresh-test-build) and [manual checks](docs/WINDOWS_TESTING.md). QAM Slow Refresh diagnostics are intentionally retained as a test-only development tool until the controller feature development phase is complete. The [diagnostic workflow](https://github.com/weiliang79/nepteer/actions/workflows/qam-focus-diagnostics.yml) is **manual-only**: use Actions → TEST ONLY - QAM Focus Diagnostics → Run workflow, select `feat/qam-interaction-refinements`, `feat/qam-navigation-ux` or `main`, then download its clearly marked TEST-ONLY Windows artifact. Explicit feature-branch CLI dispatch has been accepted before merge; GitHub documents a default-branch prerequisite for manual-workflow discovery, so use the CLI instructions if the web button is unavailable. Normal push/PR CI cannot launch diagnostic packaging. It remains development infrastructure, not a supported production feature; no native input/telemetry behavior changes.

## Quick Access Menu

Use **Open Quick Access** in the dashboard or **Ctrl + Alt + Q** on Windows (**Control + Option + Q** on macOS). The separate panel starts hidden and shows battery/source information from the same session provider. Escape or Close hides it; clicking outside hides it after activation. Closing the dashboard exits the app and panel. No tray/startup persistence is added.

The opaque, borderless panel fits the display work area and sits above ordinary desktop windows while visible. Shortcut conflicts leave the dashboard button available. Windows focus return is best effort and respects OS restrictions; outside clicks do not force focus back. macOS uses the pointer's display and returns focus to the dashboard on explicit hide; external-app/Spaces restoration is not implemented. Exclusive fullscreen is not guaranteed. Performance/controller/display rows remain informational. No game hooks or hardware controls are added.

## Physical controller sessions (Step 5E)

Choose an explicitly armed, session-only mode under **Physical Quick Access Shortcut** in Dashboard/Settings:

| Session choice                           | Existing behavior                                    | Manually reviewed environment                                      |
| ---------------------------------------- | ---------------------------------------------------- | ------------------------------------------------------------------ |
| **Physical shortcut only** (default)     | Physical ⋯ opens/closes QAM; no D-pad/A/B navigation | Steam Deck Tools Desktop mode                                      |
| **Controller navigation (desktop only)** | ⋯ toggle, Up/Down focus, A activate, B back/close    | Steam Deck Tools X360 mode, Windows desktop without an active game |

These choices describe your existing configuration; Nepteer does not detect or change Steam Deck Tools or Steam Input. Stop diagnostics, rescan/select the reviewed vendor collection, choose a mode and complete both acknowledgments before Arm. Changing modes clears both acknowledgments and never arms automatically. Disarm before reconfiguring an active session. Opt-in is not persisted; restart is Disarmed/shortcut-only.

The status bar reflects native phase, reader ownership and navigation status independently of the next-session selection. It distinguishes navigation enabled/disabled/error, waiting for a released baseline, Disarming and terminal states. Connection failure shows **Last known**, not confirmed readiness. A navigation-only error can leave ⋯ available if native status confirms it; otherwise use the dashboard, keyboard or touch. Disarm/rearm explicitly to recover, respecting any pending cleanup. **Technical session diagnostics** retains safe summary copying and detailed troubleshooting.

The navigation warning appears before Arm, with the essential controls alongside it. **Other ways to use Quick Access** explains the native platform shortcut, Tab/Shift+Tab, Enter/Space, Escape, dashboard Open Quick Access and mouse/touch. QAM repeats compact static guidance without assuming that navigation is currently enabled. These alternatives do not pause or isolate gameplay.

Open with ⋯, move using Up/Down, activate the focused enabled button with A, and use B to collapse an informational section or close. Left/Right remain no-op; use Up/Down and A to select preference options. Release before pressing again; held buttons, diagonals or multiple controls do not repeat navigation. Keyboard, mouse and touch remain available. Disarm ends both routes; only one reader exists and the thirty-minute shortcut limit is unchanged.

**Desktop testing without an active game only. Controller navigation observes physical buttons without suppressing them. Games or other controller utilities may still receive the same input.** There is no input isolation, injection or Steam Input/Tools configuration. Native lifecycle tokens and claim/completion prevent stale offers from becoming actions; a completely unresponsive renderer/IPC after a granted claim can delay cleanup, which is never reported as successful early. See the current [hardware checklist](docs/WINDOWS_TESTING.md) and [handoff](docs/HANDOFF.md).

## Read-only controller diagnostics

Open **Controller** in the main dashboard, then **Rescan interfaces**. Windows enumerates candidate Valve 0x28DE / 0x1205 HID collections and displays safe metadata only. Select an eligible vendor-defined collection and explicitly press **Start Monitoring** to attempt shared, read-only input. Discovery is not proof of readability. Steam Input may prevent access or no reports may arrive; Nepteer never takes exclusive ownership or sends configuration commands.

Reports are counted and length/time summarized. A safe candidate parser recognizes a published 64-byte Deck message or its proposed zero-prefixed 65-byte Windows framing. **Normal diagnostics keep physical button states unavailable and never automatically promote verification.** The separately armed QAM route enables the reviewed ⋯ toggle and, only in the explicitly selected X360 session, the six scoped navigation actions. Raw input is not saved or sent to React. Stop is explicit, leaving Controller requests stop, and sessions expire after five minutes. Closing main joins the worker before exiting. No startup scan/open or auto-reconnect exists. Diagnostic/probe events cannot operate QAM.

On macOS, native input discovery is unavailable. Select **Simulated diagnostics (development)** and rescan to test the complete UI/worker lifecycle without hardware. Simulation runs deterministic press/hold/release sequences through the candidate parser and transition detector: Phase 1 A/B/X/Y, D-pad, L1/R1, Steam and ⋯; it shows current simulated state and at most 32 recent transitions. Triggers, rear buttons, sticks and trackpads remain unavailable. This is independent of telemetry mock selection and always labeled SIMULATED INPUT. Read failures never choose simulation. See [research and limitations](docs/NEPTUNE_RESEARCH.md).

### Physical Button Correlation

On Windows, select the eligible vendor-defined descriptor-65 interface, start normal monitoring and observe `deck_v1_zero_prefixed65`. In **Physical Button Correlation**, nominate one of the twelve Phase 1 controls, record tool/Steam status (Unknown is valid), read/accept consent and separately press **Start Probe**. Rust guides preparation, idle control and five press/hold/release cycles, normally finishing at 29 seconds with a hard 30-second deadline. No timed Next clicks are needed; Abort remains available. Stop/rescan/page departure/owner failure or expiry ends an active probe.

The result contains local, memory-only aggregates and can be shared with **Copy Safe Summary**. Observed candidate-bit correlation is pending independent review, never physical verification. Missing reports, unstable baseline, out-of-window transitions or incompatible framing give an honest inconclusive/error result. This reuses the same reader, changes no controller/tool settings and never enables native physical events or controller QAM actions itself. The separate shortcut mode requires diagnostics/probing to stop first. The original Desktop-mode framing observations alone did not verify button bits; later X360 correlations support only the scoped navigation route described above. Follow the [Step 5A.1 checklist](docs/WINDOWS_TESTING.md).

## Physical Quick Access Shortcut

Dashboard/Settings provides **Arm Physical ⋯ Shortcut**, disabled by default and never saved. Manually rescan/select the reviewed native interface, confirm the test configuration and consent to passive observation. Required metadata is Valve 28DE:1205, interface 2, usage FFFF/0001, descriptor 65; only exact zero-prefixed65 Deck-v1 reports are accepted. The reviewed environment is Steam Deck LCD/Windows 11, Steam Deck Tools controller in Desktop mode, Steam running; Steam Input status was unknown. Nepteer does not detect or change tool settings.

After compatible reports and >=3 released samples over 200ms, released→pressed bit 50 toggles the existing QAM. Initial held state, holds, releases, Steam and face buttons never trigger it. A defensive 350ms minimum between accepted presses discards shorter intervals without delayed actions. Gaps over 1.5s require a new released baseline; invalid reports, disconnect/read errors and expiry close the session. Initial silence beyond 5s ends with a clear error, without retry.

The separate session lasts at most **30 minutes**, survives page navigation/minimization, and has a persistent **Disarm Shortcut** control on every main-app page. Disarm/exit cancels and joins the reader, discards pending actions and clears input state. No automatic renewal/reconnect or resident service exists. Diagnostics and correlation cannot own a reader concurrently; explicitly stop/disarm to switch. The diagnostic five-minute limit is unchanged.

Steam Deck Tools/Steam may independently react to ⋯, including another overlay. Nepteer does not intercept/suppress their input; disarm if behavior conflicts. Normal desktop/windowed support and best-effort focus restrictions remain, with no exclusive-fullscreen guarantee or anti-cheat testing. [New hardware checklist](docs/WINDOWS_TESTING.md) must pass before merge. No general physical input events, remapping or hardware configuration is added.

## Run on macOS

Install Xcode Command Line Tools (`xcode-select --install`), current stable Rust with rustfmt/clippy, Node.js 24 and pnpm 12.21.0. Follow [Tauri's official prerequisites](https://v2.tauri.app/start/prerequisites/). If pnpm is absent, enable Corepack (`corepack enable`) or use `corepack pnpm` in place of `pnpm` below.

```sh
pnpm install --frozen-lockfile
pnpm dev
```

`pnpm dev` opens the native app and starts Vite. `pnpm --filter @nepteer/desktop dev` starts only the browser frontend, which intentionally shows an IPC connection error; it does not fabricate a frontend hardware provider.

```sh
pnpm typecheck
pnpm lint
pnpm test
pnpm build:web
pnpm rust:check
pnpm rust:test
pnpm rust:lint
pnpm format:check
pnpm build --bundles app
```

`pnpm format` formats JS/TS/CSS/JSON/Markdown and Rust. `pnpm bindings` regenerates the checked-in Rust-derived TypeScript models. See [development](docs/DEVELOPMENT.md) for Windows prerequisites, native compilation, and troubleshooting.

## Windows CI and testing

[Desktop CI](https://github.com/weiliang79/nepteer/actions/workflows/ci.yml) validates Windows and compiles an actual x86_64 Windows application. After a successful run, download **nepteer-windows-x86_64-&lt;commit&gt;** from the run's Artifacts section. It contains a per-user NSIS installer and standalone `nepteer.exe`. Microsoft Edge WebView2 must already be installed; the installer deliberately skips runtime installation to avoid requesting privilege. No Visual Studio is needed to run the artifact.

Steps 1–4 passed native CI and user-reported Windows Steam Deck checks, including 14 Step 3 tests. **Step 5B was merged and physically tested; repeatable user-supplied X360 D-pad evidence supports the new route, but Step 5C.2 navigation/focus/lifecycle hardware acceptance remains pending.** See the [handoff](docs/HANDOFF.md) for this branch's validation, CI and artifacts. An unsigned alpha may show SmartScreen or publisher warnings; do not disable OS security. See the [Windows checklist](docs/WINDOWS_TESTING.md).

## Layout

```text
apps/desktop/src/            React dashboard, settings, UI tests, generated DTOs
apps/desktop/src-tauri/      Tauri shell, telemetry provider, QAM and HID diagnostics
.github/workflows/ci.yml     Routine Windows validation/builds
scripts/                    Dependency license inventory
 docs/                      Architecture, safety, development, handoff
```

Internal Rust modules keep the first vertical slice small; no speculative crates or service are necessary. The provisional application identifier is `io.github.weiliang79.nepteer`, based on the repository account, not a claim of ownership over a separate domain.

Read [architecture](docs/ARCHITECTURE.md), [safety](docs/SAFETY.md), [dependency licenses](docs/LICENSES.md), and [validation handoff](docs/HANDOFF.md). Distribution requires a complete third-party license/notice review. No Steam Deck Tools source is used. The project has not yet selected a project-wide license; do not assume MIT compatibility for the complete application.
