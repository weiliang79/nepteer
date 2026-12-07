# Development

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

Run the standard checks, both inventories, standalone synthetic checks and both QAM output modes, restoring normal output. Check AGENTS formatting explicitly and compare all protected inputs/history to the verified baseline. Dispatch unchanged ordinary Desktop CI on the research ref; do not change workflows.

Preserve the entire Step 6C battery contract: two actual power slots/zero waiters, one-shot zero-wait identity, one scheduler/five seconds after completion, one outstanding automatic operation/zero backlog, one unacknowledged result per consumer, visibility/epochs, foreground priority, both lifecycle corrections and native/renderer fences. All source/bindings/dependencies/permissions/manifests/workflows and v0.5.0-alpha.2 remain unchanged. GPU and measured fan remain deferred; screenshots and historical research remain unchanged. Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh remain.

Exactly one next action: **Review and merge the documented blocked conclusion through a research PR, keeping production CPU temperature unavailable until genuinely new evidence warrants reconsideration.** Do not open/merge the PR automatically or begin Step 6D.1, 6E, 6F or physical testing.

## Historical Step 6C.3 — Battery power source and charge-state clarity

Step 6C.3 exposes the already acquired Windows ACLineStatus independently of charge state. The [implementation and acceptance record](decisions/step-6c3-battery-power-source-clarity.md) selects authorized Alternative B: one new PowerSource enum and required Snapshot `powerSource` field (`offline`, `online`, `unknown`), synchronized generated bindings and shared Dashboard/QAM text. AC 0 maps Offline, 1 Online, all other bytes Unknown; acquisition failure yields Unknown. Existing percentage, charge-state, status and issue conversion remains unchanged. Online power does not prove active charging; 95% may truthfully show **Plugged in · Charging state unknown**. NoBattery uses literal external-power text and no charging claim.

Verified [PR #23](https://github.com/weiliang79/nepteer/pull/23) squash baseline: `feb99f43560a4047d729344f999e442a5d59a33f`; actual successful main push [Desktop CI 47086266309](https://github.com/weiliang79/nepteer/actions/runs/47086266309). Reviewed feature and squash trees match exactly; no intervening main changes. Branch `feat/battery-power-source` starts from verified origin/main. No PR is opened or merged automatically; Step 6C.3 physical testing remains separately authorized.

Step 6C.2 user-reported Steam Deck LCD / Windows 11 acceptance is complete: tested commit `63772b0d233a6709ddac87033555e9e7d40aeb32`, **W01–W14: 14 passed, 0 failed, 0 not observed**. This supersedes historical pending summaries below without rewriting historical evidence. The 95%/Unknown observation while physically connected conforms to the conservative contract; exact Windows flags and charging-policy explanation remain unverified. Final same-commit [feature CI 47067204744, attempt 2](https://github.com/weiliang79/nepteer/actions/runs/47067204744) succeeded after a hosted Windows runner communication interruption; no precise root cause is asserted.

The additive required field changes the complete Snapshot schema; strict external consumers/old fixtures may need updating. All existing fields and meanings, get_telemetry invocation, automatic event envelope and byte-identical separate automatic transport declarations remain. Manual and automatic results replace power/battery/time together; pending work retains display, failure marks the whole retained Snapshot previous, and new Unknown replaces known power. Stale events cannot contaminate newer manual/Mock results. Mock adds simulated Offline with its original samples and no host power read or periodic update.

Preserve C01–C29 and R01–R45, including both lifecycle corrections: one native scheduler, five seconds after completion, one outstanding automatic operation, zero backlog, one unacknowledged event per consumer, visibility/epochs and foreground priority; two job-owned power slots/zero waiters; one-shot zero-wait identity. Production scheduler/coordinator/automatic transport are unchanged. Five seconds is not a response deadline; scheduling cancellation is not native cancellation or bounded shutdown. Preserve controller/HID, focus/navigation, preferences, unsupported production sensors, permissions/capabilities, dependencies/lockfiles, CSP/manifests/installer privileges, v0.5.0-alpha.2, historical research/screenshots and exact-true/manual-only Slow Refresh. Only the exact feature branch is added to ordinary CI; runner matrix/concurrency/manual authorization remain unchanged. No sensor research, new acquisition, notification API, charging control or hardware execution.

Exactly one next action: **Review the Step 6C.3 implementation and CI evidence before authorizing Steam Deck LCD / Windows 11 hardware acceptance.**

## Historical Step 6C.2 — Automatic battery telemetry refresh

Step 6C.2 implements visibility-aware automatic refresh of existing Windows battery telemetry. The [decision and acceptance evidence](decisions/step-6c2-automatic-battery-telemetry-refresh.md) select one native scheduler, a five-second delay after completion, one outstanding automatic operation and zero automatic backlog. The user explicitly approved one interest command, one targeted result event, one exact command permission for the existing main/QAM consumers and separate transport bindings. Existing Snapshot, `get_telemetry` and existing generated bindings remain unchanged. Step 6C.2 physical acceptance remains separately authorized; do not execute hardware testing or merge automatically.

Verified baseline: [PR #22](https://github.com/weiliang79/nepteer/pull/22) merged at `c94013d919b4fbddbf43091bfebfa15d4c993042`, with successful main push [Desktop CI 47015112058](https://github.com/weiliang79/nepteer/actions/runs/47015112058). Branch: `feat/automatic-battery-refresh`. No intervening main changes; reviewed Step 6C.1 implementation tree matches the squash. Final implementation CI/packaging/artifact evidence is recorded in the delivery and PR; baseline CI is not new implementation evidence.

The user reports Step 6C.1 H01–H13: **13 passed, 0 failed, 0 not observed**, on Steam Deck LCD / Windows 11 at tested commit `9fdcc490df28622225b972f690738200970a853d`. Model Unavailable with other information correct and no automatic percentage increment while charging conform to that contract. This supersedes historical pending-acceptance summaries below; no historical matrix is rewritten. Model investigation stays closed. Step 6C.2 has no physical acceptance result yet.

Dashboard battery-section interest and native visible/not-minimized state are required; QAM needs interest plus native visibility/current epoch. Neither requires Dashboard keyboard focus. Both visible consumers share one actual automatic result and its original retrieval timestamp. Hidden/inactive consumers stop periodic acquisition. Mock/non-Windows Auto never receive periodic Windows reads. Quiet updates retain display/control/focus continuity; completed failure marks retained data previous, while explicit unknown/no-battery/error snapshots replace old values. Manual reads stay fresh and usable; old automatic delivery is fenced. One unacknowledged event per consumer prevents a stalled renderer accumulating results.

This narrowly supersedes Step 6C.1's polling prohibition for eligible visible Windows battery consumers. Preserve two power slots/zero admission waiters, one-shot zero-wait WMI identity, checked native generations, battery conversion, Mock samples, unsupported production CPU/GPU/fan, controller/HID/preferences, dependencies/lockfiles, CSP/manifests/installer privileges, v0.5.0-alpha.2 and exact-true/manual-only Slow Refresh. Only `feat/automatic-battery-refresh` is added to ordinary CI; `macos-26-intel`, concurrency and manual diagnostic authorization are unchanged. Scheduler cancellation stops future scheduling/delivery interest; it does not cancel native work or bound total shutdown. Historical sections below retain their original scope and evidence.

## Step 6C.2 transport development

`pnpm bindings:check` verifies both the byte-preserved existing telemetry bindings and the separate automatic transport. Regenerate only the separate transport intentionally with `cargo test -p nepteer --lib telemetry::automatic::tests::export_transport_bindings -- --ignored --exact`; keep `apps/desktop/src/lib/bindings.ts` unchanged. The generated transport path is excluded from Prettier in the same way as the existing generated file. Use fake instants, controlled promises and native fake adapters for R01–R38; never invoke real WMI/battery hardware in synthetic tests.

Run the full standard suite, both inventories and standalone synthetic checks. Verify disabled and exact-true QAM web output, then rebuild false/normal and verify exclusion again. The native scheduler thread runs only on Windows; pure native scheduling and fake-Windows coordinator tests run on both development/CI hosts. Native macOS Intel/Windows packaging remains ordinary CI evidence, separate from browser tests and future physical acceptance.

## Historical Step 6C.1 — Battery telemetry resilience implementation

Step 6C.1 implements merged Step 6C Decision A. The [implementation record](decisions/step-6c1-battery-telemetry-resilience-implementation.md) maps C01–C29 to deterministic native/IPC/React evidence and records validation separately from physical acceptance. Baseline: PR #21 squash `fd199ae9f4b1b117d96dae0e4bfa3fa2c6284de2`, successful [post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/46885445502). Branch: `feat/battery-telemetry-resilience`; no automatic merge.

One application-managed coordinator serves both windows and every Windows provider. Two power permits are reserved before executor submission and remain owned by actual operations after caller abandonment or provider changes. Excess Windows requests fail `Telemetry is busy; try refreshing.`; Mock bypasses Windows admission. One dedicated, lazily launched identity thread consumes the session's sole attempt. Snapshot assembly observes identity without waiting. Ready metadata is bounded to 1024 UTF-8 bytes per field and reused only for Windows; empty/failure is terminal until restart. No battery cache, retry timer, polling or persistent identity state.

Checked internal provider generations reject stale success and failure while renderer request fences remain authoritative for same-provider ordering. Shutdown closes admission/publication and detaches identity without joining; existing controller/QAM cleanup barriers remain. Native WMI cancellation, cleanup while blocked, a battery latency maximum and bounded total shutdown are not established. Physical Steam Deck LCD / Windows 11 acceptance remains pending separate authorization.

The explicitly approved frontend amendment keeps the existing provider selector available during pending work so Mock can be chosen; manual Refresh remains disabled while loading. Late Windows responses cannot overwrite the newer request. The Dashboard notice now explains that Refresh reads battery again while device information may remain unavailable for the session. Layout, options, QAM production code and preferences are unchanged.

Public IPC/DTOs/bindings, dependencies/lockfiles, battery conversion, mock samples, unsupported production CPU/GPU/fan, controller/HID, permissions/manifests, installer privileges, version and manual workflow authorization are unchanged. Only this exact branch is added to ordinary CI. After hosted arm64 capacity cancelled macOS CI before execution, the user separately approved the sole matrix-label change from `macos-latest` to `macos-26-intel`, keeping all validation/packaging steps identical. Native CI now covers macOS x64; additional local macOS ARM packaging passed. Step 6B remains closed; corrected screenshots confirm CPU-labelled temperatures and no GPU temperature. Preserve Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh, restoring normal output after checks. Historical milestone restrictions below retain their original scope.

Exactly one recommended next action: **Review the Step 6C.1 implementation and its CI evidence before authorizing Windows hardware acceptance.**

## Historical Step 6C — Battery telemetry resilience design

**Decision A — bounded architecture specified for separately authorized implementation.** The [design and acceptance contract](decisions/step-6c-battery-telemetry-resilience.md) confirms that the current sequential Windows power/WMI snapshot can withhold completed battery data while optional identity has not returned. Proposed Alternative B keeps one session-wide identity attempt on a dedicated thread, zero identity wait, no queued identity work, at most two submitted/running power tasks and no power admission wait queue. A blocked identity operation remains occupied without replacement; subsequent battery reads do not depend on it. One successful normalized Windows identity entry may be reused for the session; failure/empty results stop further identity admission until restart. No battery cache, polling or native cancellation claim.

Research baseline is merged Step 6B.9 / [PR #20](https://github.com/weiliang79/nepteer/pull/20), `9a268a788581905ddb6cfab3b695c3b283c41cbf`, with actual successful main push [Desktop CI 46875001894](https://github.com/weiliang79/nepteer/actions/runs/46875001894). Work on `research/battery-telemetry-resilience`; commit/push validated documentation and only the exact ordinary-CI branch filter. Do not merge automatically. Production implementation, DTOs/bindings, dependencies/lockfiles, permissions, manifests, installer identity/privileges, controller/QAM/preferences and manual diagnostic triggers/refs remain unchanged. A blocked power call and total shutdown remain outside the proposed WMI-isolation guarantee.

Step 6B is closed: corrected screenshots show CPU 65.0°C/63.8°C, no GPU temperature and unavailable fan RPM; earlier successful GPU-temperature claims remain superseded. Preserve Step 6B.9 evidence unchanged. CPU/GPU/fan remain deferred and production null/false. No Step 6B.10, repeated hash comparison, new screenshots, monitor survey, WMI research query, probe or physical execution. Step 6B.2 stays unmerged and is not imported. Preserve Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh, with normal output restored after verification.

Exactly one next milestone: **Step 6C.1, narrowly scoped battery telemetry resilience implementation, only after separate explicit approval**. Its scope is the selected native contract, internal provider-generation fence, minimal truthful Dashboard retry copy and deterministic C01–C29 acceptance tests, without a new wire schema or dependency. Step 6C itself implements none of these. No physical test is authorized.

## Historical Step 6B.9 — Compiled evidence and stability validation

**Decision C — bounded to the inspected ordinary official GPU_T path.** The supplied screenshots reconcile the presentation: CPU is 65.0°C in Detail and 63.8°C in Full; neither displays GPU temperature, and both show unavailable fan RPM. Fan Control v0.7.4 shows Default, `KernelDriversLoaded: False`, blank sensor fields and blank CurrentRPM. The earlier successful-GPU-temperature claim is withdrawn. Compiled `GPU Temperature` versus default `GPU Core` exact-name mismatch and missing-field omission remain established; no applicable rename/fallback or successful physical GPU acquisition is demonstrated. Runtime getter, freshness and standard-user support remain unresolved.

Exactly one recommended next action: defer further GPU-temperature investigation and retain unavailable standalone telemetry. The requested three screenshots have been directly inspected and embedded in the decision; no new screenshot, probe, settings change or hardware execution is requested or authorized.

The user reports all four installed binaries match the official release. Three supplied hashes match exactly; the supplied PerformanceOverlay.dll string has 63 hex characters and omits an F relative to the independently rehashed 64-character reference. The report preserves both strings and distinguishes that transcription correction from a device inspection. No repeated hash request.

Research changes only documentation, the three supplied screenshot evidence files and the exact `research/steam-deck-tools-gpu-temperature-display` ordinary-CI branch filter. Run standard checks, both license inventories, standalone synthetic checks, Markdown/local links/anchors/scope and both QAM output verifiers; restore normal output. Preserve native Windows/macOS packaging and existing extracted manifests, manual triggers/ref authorization, battery, controller/QAM and production null CPU/GPU/fan with false capabilities. No implementation, runtime loading, hardware execution, settings changes, elevation experiment, fan-mode change or third-party implementation reuse.

> Current evidence correction: any earlier successful GPU-temperature display claim in the historical material below is superseded by the Step 6B.9 screenshots. The visible temperatures are CPU-labelled; no GPU temperature is confirmed.

## Historical Step 6B.8 — Source and package research validation

Read the [decision and provenance ledger](decisions/step-6b8-steam-deck-tools-gpu-temperature-path.md). **Decision D** leaves the observed installation’s exact acquisition chain unresolved. The official overlay elevates unconditionally; its kernel-driver option changes runtime behavior, not the process token. LibreHardwareMonitor 0.9.1 has credible ADL temperature branches, but its `GPU Core` sensor differs from the overlay’s `GPU Temperature` lookup. Ordinary-user ADL support is plausible but unverified (classification B); no GPU-specific administrator requirement is established.

No new executable, Cargo workspace, dependency, loader, generated binding, native shim, ABI fixture or artifact job. Run all standard checks, both license inventories, existing standalone HWiNFO synthetic format/check/test/Clippy, changed Markdown/local links/anchors/scope and both QAM output modes; restore false/normal output. Add only `research/steam-deck-tools-gpu-temperature-path` to ordinary CI push filters. Preserve manual diagnostic triggers/refs, native Windows/macOS packaging and existing extracted manifest checks. One recommended next investigation: reconcile the installed Steam Deck Tools version/build and four relevant file hashes with official archives and matching immutable source, without launching monitoring or changing settings. No diagnostic implementation or physical execution is authorized.

## Historical Step 6B.7 — Alternatives research validation

Read the [decision and evidence ledger](decisions/step-6b7-standalone-gpu-telemetry-alternatives.md). **Decision B** retains MIT-only ADLX as the best specified technical candidate, with complete-consumer distribution/runtime clearance unresolved. ADL adds MIT headers alongside a restrictive SDK EULA, without verified Deck compatibility. DXCore documents a distinct temperature state, but its typed temperature output, sensor meaning and target support remain unverified. No provider is cleared to implement or ship.

No ADLX/ADL/DXCore workspace, dependency, loader adaptation, generated binding, ABI fixture, executable or artifact job. No SDK install/execution, runtime loading, publisher contact or project-license selection. Run all standard checks, both inventories, standalone HWiNFO synthetic format/check/test/Clippy, Markdown/local links/anchors/scope and both QAM output modes; restore false/normal output. Add only `research/standalone-gpu-telemetry-alternatives` to ordinary CI push filters. Preserve manual diagnostic triggers/refs and native Windows/macOS packaging/extracted-manifest verification. Proposed next milestone is Step 6C battery resilience design, not another sensor survey.

## Historical Step 6B.6 — Licensing and integration research validation

Read the [clearance decision and gated Step 6B.7 proposal](decisions/step-6b6-adlx-rust-licensing-clearance.md). Official Rust MIT permissions are real; combined root/runtime obligations remain scoped questions. Do not create an ADLX workspace, dependency, loader adaptation, ABI fixture, executable or artifact job during this milestone. No SDK or installed-runtime execution; no license selection or publisher contact.

Run all root checks and both license inventories, standalone HWiNFO format/check/test/Clippy, Markdown/local links/anchors/scope, both QAM output verifiers, then restore normal output. Add only `research/adlx-rust-integration-clearance` to ordinary CI pushes; manual diagnostic triggers/refs stay unchanged. Native Windows/macOS packaging and existing extracted manifest checks remain required. Static source/vtable comparison is not a Windows ABI test. Future header retrieval/use in ABI CI needs clearance, pinned provenance and no redistributed SDK payload.

## Historical Step 6B.5 — Documented blocker validation

Read the [ADLX licensing/API report](experiments/step-6b5-adlx-gpu-temperature.md). Outcome B creates no ADLX Cargo workspace, lockfile, FFI fixture or executable. Do not install/execute the SDK or treat upstream Rust MIT metadata as resolution of the root agreement's applicability. ABI/header checks and ADLX synthetic tests are not applicable to this deliverable and must not be claimed passed.

Run all standard root checks, both license inventories, existing HWiNFO standalone format/check/Clippy/six synthetic CLI tests, Markdown/local links and scope audit. Verify normal QAM output, exact-true test output, then restore false/normal output and verify exclusion again. Only `experiment/windows-adlx-gpu-temperature` is added to ordinary CI push filters. Existing Windows/macOS native packaging and extracted Windows manifests remain required; manual diagnostic workflow and release authorization are unchanged. No ADLX artifact or hardware execution in CI.

## Historical Step 6B.4 — Research-only standalone architecture

Read the [decision and gated next-experiment proposal](decisions/step-6b4-standalone-sensor-architecture.md). No new executable, binding, dependency, DTO or native access code belongs to this milestone. Review the ADLX license before any future SDK/header/helper/derived-binding publication; public SDK hosting is not a permissive redistribution grant. Ryzen package acquisition-chain documentation remains unavailable. Do not install/run either SDK or query target hardware.

Run all standard root checks, both license inventories, Markdown/local links and scope audit. Build web output with the exact diagnostic flag true and verify enabled, then build with false and verify disabled to restore normal output. Run the existing 6B.3 standalone synthetic checks separately. Only `research/standalone-sensor-architecture` is added to ordinary push CI; native Windows/macOS packaging and existing manifest checks remain authoritative. Manual QAM diagnostic authorization and release behavior are unchanged. Future ADLX implementation and physical testing are separate milestones, not instructions to execute now.

## Step 6B.3 standalone blocked diagnostic

See the [experiment build commands and gate assessment](experiments/step-6b3-hwinfo-shared-memory.md). Run standalone Cargo formatting/Clippy/tests separately from root checks. Windows CI compiles and extracts the asInvoker/uiAccess=false manifest, tests only synthetic CLI admission, and packages source commit/procedure/notices. No CI hardware invocation. Binary fixtures and native lifecycle tests are blocked until the publisher contract is obtained; CLI tests do not substitute for them.

## Step 6B.1 research development

Branch `research/windows-sensor-feasibility` starts at verified main `8d54db41b8995274ccbe37f57257988bb38dd08f` (merged PR #12). [Post-merge CI](https://github.com/weiliang79/nepteer/actions/runs/45934968732) passed; PR #12 records user-reported Step 6A acceptance, 12/12 LCD/Windows 11 checks. Historical pending text below is retained.

Read the [sensor feasibility decision](decisions/step-6b1-windows-sensor-feasibility.md). This is documentation-only research; no experimental binaries, production sensors, generated-binding/dependency changes or hardware access. Run the usual format/typecheck/lint/frontend/bindings/Rust checks, license inventories, links and diff-scope verification. The exact research branch is added only to ordinary CI pushes for unchanged Windows/macOS validation/packaging. No diagnostic dispatch, new test build or hardware-enabled CI is required; the manual diagnostic workflow remains unchanged. Physical discovery is manual and pending, and any GPU API experiment needs a separately reviewed procedure before execution.

## Step 6A settings development

Step 5F is merged as PR #11 at `a18c6ae47a892c403aff4473c3234fa273b1f1a5`. The PR records user-reported Steam Deck LCD / Windows 11 acceptance, 10/10 passed. [Post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/45866445385) completed successfully on that exact commit. Historical pending statements below describe their original handoffs; they do not replace that later evidence. Step 6A hardware acceptance is pending.

`src/lib/preferences.ts` centralizes validation, field updates, persistence, storage notifications and same-origin BroadcastChannel synchronization. Use `updatePreference(field, value)` rather than writing a stale whole Preferences object. Both roots use the same hook; theme application is in its effect. Metadata extends the existing JSON key, without changing the public model/dependency graph. Session choices survive React remount and transient storage errors; selecting an option retries saving. A read cannot clear a prior failed-write warning. Cross-field concurrency is eventually reconciled; no atomic multi-field transaction is promised.

Run standard root checks, `pnpm licenses:js`, `pnpm licenses:rust`, and both existing `verify-qam-focus-build.mjs` modes. The test suite includes normal/diagnostic expanded control order, A/B, keyboard/touch, stale native claims, storage failures and independent-renderer convergence. Native press-edge-only tests remain unchanged. The script `scripts/verify-preferences-browser.mjs` provides a separate real Chromium storage/channel check with mocked native IPC, not WebView2 verification: start Vite on :1420, launch isolated headless Chrome with `--remote-debugging-port=9226 --user-data-dir=<temporary-profile>`, then run `node scripts/verify-preferences-browser.mjs`. `BROWSER_CDP` can override the loopback debugging URL. It opens/closes its own pages, uses synthetic mock telemetry, asserts bidirectional/rapid changes and fresh-renderer persistence, and saves light/dark screenshots in the OS temporary directory. Never attach it to a personal browser profile. No project dependency is required.

For Step 6A manual TEST ONLY packaging, dispatch `gh workflow run qam-focus-diagnostics.yml --repo weiliang79/nepteer --ref feat/qam-functional-settings`. Only this exact branch is added to the existing ref guard; workflow_dispatch remains the sole trigger. Standard CI forces false and builds native macOS/Windows packages with production exclusion verification. Restore `VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS=false pnpm build:web` and checker `disabled` after local diagnostic verification. All earlier helper/cancellation/identity warnings still apply. Windows instructions and profile/delivery checks are in [WINDOWS_TESTING.md](WINDOWS_TESTING.md). No Rust, HID/parser/mappings, arming/deadlines, reader ownership, queue, claim/completion, visibility epochs, foreground/cleanup, bindings, permissions/CSP, manifest, installer identity/privileges, dependency graph or runtime-version changes. Step 5D desktop-only/pass-through and Step 5F press-edge-only decisions remain authoritative. No automatic arming, game-input interception/isolation, hardware writes, drivers, services or held-repeat.

## macOS

Use Node 24, pnpm 12.21.0, current stable Rust, rustfmt/clippy, and Xcode Command Line Tools. See [official Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). This app is developed with Node 24.14.1 and Rust/Cargo 1.100.0; the lockfiles define resolved dependencies.

```sh
pnpm install --frozen-lockfile
pnpm dev
pnpm build --bundles app
```

The bundle is `target/release/bundle/macos/Nepteer.app`. The first native build downloads and compiles the WebView shell and can take several minutes. `pnpm dev` must resolve the `pnpm` executable for its before-dev hook; use `corepack enable` or install the pinned pnpm version. Press Ctrl+C in the launch terminal to stop development. An occupied port 1420 is an error, not an automatic port change.

## Windows build machine

Use a native x86_64 Windows environment, Node 24, pinned pnpm, current stable Rust for `x86_64-pc-windows-msvc`, Microsoft C++ Build Tools (Desktop development with C++, MSVC and Windows SDK), and Microsoft Edge WebView2. The full Visual Studio IDE is unnecessary. Follow [official Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows). Do not attempt to produce a Windows shipping bundle through macOS cross-compilation.

```powershell
pnpm install --frozen-lockfile
pnpm typecheck
pnpm lint
pnpm test
pnpm build:web
pnpm rust:check
pnpm rust:test
pnpm rust:lint
pnpm build --target x86_64-pc-windows-msvc --bundles nsis
```

Tauri automatically merges `tauri.windows.conf.json` to select NSIS on Windows; macOS defaults to an app bundle.

The installer is under `target/x86_64-pc-windows-msvc/release/bundle/nsis/` and the runnable is `target/x86_64-pc-windows-msvc/release/nepteer.exe`. For Rust formatting/checks install the rustfmt and clippy components. `pnpm format:check` checks both languages.

Windows MSVC builds embed `windows-app-manifest.xml` through `build.rs` for both app and test executables. Common Controls v6 is required for Tauri's test harness to load (upstream issue [13419](https://github.com/tauri-apps/tauri/issues/13419)); the manifest explicitly retains `asInvoker` and `uiAccess=false`. This is build metadata, not a driver or privileged helper.

## Quick Access development

Start `pnpm dev`, then use Open Quick Access or Control+Option+Q on macOS / Ctrl+Alt+Q on Windows. The panel starts hidden. Shortcut conflicts are reported in the dashboard; the button remains available. Escape or Close hides QAM; main close exits all windows. Run only one development instance when testing registration. No accessibility/input-hook workaround is installed.

QAM uses the same local Vite/bundled page with `?qam`. Browser preview cannot perform native window operations. Rust owns lifecycle/status; frontend code never calls create-window APIs. Windows skips the QAM taskbar entry; macOS skip-taskbar is unsupported. On macOS, pointer display selection and return-to-dashboard are supported, while external-app/Spaces restoration is not. Native foreground behavior needs manual GUI testing; CI only builds and tests pure/mock-runtime logic.

For changes, run `pnpm format:check`, `pnpm typecheck`, `pnpm lint`, `pnpm test`, `pnpm rust:check`, `pnpm rust:test`, `pnpm rust:lint`, `pnpm bindings:check`, `pnpm build:web`, and `pnpm build --bundles app` on macOS. `pnpm bindings` also generates the Rust-owned QAM status event/response type. The plugin registers in Rust only; do not add frontend plugin/window permissions to work around errors. See ARCHITECTURE.md for the async creation and worker-serialization boundary.

## Providers

macOS Automatic mode uses the fixed Rust mock provider. Windows Automatic uses real battery/device reads. In the native app, select Settings → Telemetry provider → Mock samples (development) to deliberately test mock mode, then return to Automatic to restore live Windows reads. Provider selection is session-only in Rust, defaults to Automatic after application restart, and is not stored with theme/unit preferences. QAM reads it without a mode argument; only the main dashboard may change it. No environment variable, shell plugin or extra IPC command is needed. A failed read never changes providers.

The Windows-only dependencies are `windows-sys` 0.61 and `wmi` 0.18.4 (default chrono feature disabled). `GetSystemPowerStatus` is called through its documented binding, checking success before reading the output. WMI queries only `Manufacturer, Model` from local `Win32_ComputerSystem`. COM/WMI stays on the single dedicated identity thread, including enumeration/destruction before publication; the library initializes COM as needed but does not establish COM uninitialization on drop. Only the first typed result is consumed. Raw errors and identity panic payloads are discarded; the identity-only panic-hook filter delegates ordinary failures to the previous hook. Battery snapshot assembly never waits for identity. There is no background polling or native cancellation.

## IPC and model changes

Edit `apps/desktop/src-tauri/src/telemetry.rs`, then run `pnpm bindings` and review the generated `src/lib/bindings.ts`. Run `pnpm bindings:check` to verify drift without writing files. Ordinary Rust tests always check bindings and never regenerate them; only `pnpm bindings` explicitly runs the ignored export test. Run `pnpm test` for loading/error/retry, settings, zero versus unavailable, and dashboard rendering tests. Rust tests cover synthetic Windows power outputs (including 255, no battery, invalid values, zero and API failure), charge states, device lookup failure/placeholder normalization, provider selection, IPC permissions and binding drift. Native calls are conditionally compiled; conversion tests run on macOS as well.

The browser alone cannot call Rust. A connection error in a browser is expected. Use `pnpm dev` for the native path. If the app reports a command permission failure, inspect the command registration, build manifest and main capability together; do not grant blanket core or filesystem access.

## CI

Pushes to `feat/neptune-qam-shortcut`, `feat/neptune-button-correlation`, `feat/neptune-input-decoding`, `feat/neptune-discovery` and `feat/quick-access-menu` run the same native matrix as main. The workflow runs frontend validation and Rust fmt/check/tests/clippy on native macOS and Windows, then bundles a macOS app and Windows x86_64 NSIS installer. Upload fails if Windows output is missing. Workflow permissions are read-only; nothing publishes a release. License inventories accompany each job. Both local tests and CI use a binding-drift assertion rather than modifying committed models. `.gitattributes` forces LF for text even when Windows Git uses `core.autocrlf=true`; binary icons are excluded from conversion. Hosted runner success is build evidence only; manually validate on Windows Deck hardware.

No automated GUI launch or macOS signing/notarization is claimed. For launch diagnostics use the dev terminal; on Windows use the troubleshooting steps in WINDOWS_TESTING.md.

## Controller diagnostics development

Use Controller → Rescan interfaces → select an eligible collection → Start Monitoring in the native Windows app. Listing/status calls are cached reads. Source selection only takes effect on a deliberate rescan, which first stops any active monitor. No device opens at app startup. Start is opt-in, Stop is idempotent, no auto-reconnect occurs, and sessions expire after five minutes. Leave Controller to stop observation. Opening QAM preserves the active session; controller buttons never operate QAM.

macOS native HID discovery returns unsupported. To exercise the real coordinator/UI without a device, choose Simulated diagnostics (development), rescan and start. This mode is independent of Settings telemetry selection; the SIMULATED INPUT label must remain visible. Never use simulation as automatic recovery from Windows access failure. Browser preview cannot invoke native diagnostics; use `pnpm dev`.

The existing windows-sys dependency now enables SetupAPI, HID, file/overlapped-I/O and threading bindings. Windows links inbox OS libraries; there is no hidapi/libusb DLL to deploy. The read transport deliberately has no write methods. Do not add feature/output/configuration calls to obtain a report stream. See NEPTUNE_RESEARCH.md for API/protocol evidence and why decoding is deferred.

Edit Rust DTOs in `neptune/mod.rs` and run `pnpm bindings`; `pnpm bindings:check` verifies telemetry, QAM and controller declarations together. Run all root validation commands listed above. Rust uses synthetic readers to test candidate policy, duplicate workers, terminal errors, cancellation, expiry, private-ID serialization and permission boundaries. React tests exercise discovery/selection, explicit start/stop, live/simulated/unsupported labels, errors, native-event ordering and cleanup. Neither suite proves Windows driver access or Steam Input coexistence. Build MSVC/NSIS natively in CI and perform the Step 4 hardware checklist separately.

## Step 5A parser development

On macOS, select Simulated diagnostics → Rescan → select interface → Start. The deterministic eight-state cycle repeats each state for ten 50 ms reports: baseline, A press/hold, release, B+⋯ press/hold, release/idle. Phase 1 controls show pressed/held or released with SIMULATED INPUT; other controls stay unavailable. At most 32 ordered transitions show milliseconds since session start. Stop/restart resets history and baseline. No simulated button action affects QAM or Windows.

Native mode classifies candidate framing and exposes safe format/count/error summaries, but **all physical button states remain unavailable**. Hardware framing and per-control meanings have not been independently validated for this Windows reader. There is no setting, environment variable, IPC permission or automatic byte-match path to promote them. Matching a candidate is Level 1 only, not verification. Review NEPTUNE_RESEARCH.md and WINDOWS_TESTING.md before collecting safe hardware observations. No raw input export is provided. Step 5A.1 implements the separate opt-in aggregate correlation probe described below; normal native decoding remains disabled.

Run `pnpm bindings` after Rust DTO changes, then `pnpm bindings:check` and all existing validation/build commands. The parser accepts borrowed bytes with checked lengths/indexing and explicit little endian; synthetic fixtures test protocol logic only. Pure tests cover baseline/held/press/release, simultaneous states, malformed recovery, unsupported/format resets, history limits and the native evidence gate. Worker tests retain cancellation and add simulated stop/restart/expiry cleanup. Frontend tests reject unverified physical highlighting and cover simulation, parser errors and stale cleanup. Native Windows compilation/installer validation stays in CI; user hardware testing is separate.

## Step 5A.1 correlation development

The physical probe is native-Windows-only. Start normal monitoring on a manually selected eligible descriptor-65 vendor collection and observe the zero-prefixed 65-byte candidate. Select exactly one physical control, fill the manual tool/Steam labels (unknown is valid), accept consent, then Start Probe. The UI shows authoritative Rust phases/countdown, never advances based on report counts or a JavaScript clock, and needs no Next click during measurement. Keep keyboard/touch available for Abort. Copy Safe Summary uses the browser's user-initiated clipboard API, with selectable safe JSON fallback; no clipboard plugin or permission is added.

The fixed schedule finishes around 29s, with a hard 30s monotonic bound. A baseline needs multiple stable released samples; sparse/ambiguous input or gaps >1.5s can make evidence inconclusive. Begin with hands off sticks/trackpads and do not change Steam Deck Tools/Steam Input to force reports. This app never configures them. Probe errors do not silently switch interfaces, take exclusive access or publish physical button events. Stop/rescan/page departure/shutdown abort active probes; stale tokens cannot abort a later one.

On macOS, keep using normal simulated diagnostics for the existing parser/UI. Physical-probe development tests use synthetic readers and deterministic fake timestamps; they do not enable a simulated physical probe or imply Windows access. Run all root checks and `pnpm bindings`/`pnpm bindings:check` after model changes. No new dependency or HID API is needed. Manual Windows coexistence, touchscreen/timing accuracy and actual per-control correlations remain pending. See NEPTUNE_RESEARCH.md for counter definitions and WINDOWS_TESTING.md for the user procedure.

## Step 5B shortcut development

Use Dashboard/Settings → Physical Quick Access Shortcut. Rescan native interfaces manually or load the existing cached discovery list; select interface 2/FFFF:0001/descriptor 65, acknowledge the reviewed LCD/Windows 11/Steam Deck Tools Desktop + Steam-running context, consent and Arm. The fields are contextual confirmations, not detection/configuration. A stable release must be observed before any bit-50 edge can toggle. Status and Disarm remain available on other main pages. Do not add page cleanup/minimize disarming or any saved auto-enable preference.

First explicitly stop diagnostic monitoring/probing before Arm. Explicitly Disarm and finish cancellation before switching back. A diagnostic page-leave Stop request is rejected while shortcut owns the slot; it must not kill the independently armed mode. Failed/expired/disconnected sessions require manual rearm, with a fresh generation/baseline. Thirty minutes is native monotonic time; diagnostic five minutes and probe thirty seconds are unchanged. macOS source remains unsupported for physical arming; existing simulated diagnostics still work. Pure/fake-reader and React tests develop the shortcut without a device, not through a hidden simulated physical mode.

Tests cover profile/framing gates, released baseline, initial hold, edge-only toggles, 350ms defensive cooldown, gap recovery, silence/deadline, stale generation/queued actions, bounded dispatch, one-reader conflicts, concurrent arming/disarming, errors/shutdown and existing QAM/native visibility behavior. Run all root checks, bindings generation/drift and native macOS build. CI builds the MSVC/NSIS target and verifies manifest/output paths. Windows hardware integration, rapid-tap behavior and coexistence remain manual; use the 28-item WINDOWS_TESTING.md section before merge. Other utilities may act on ⋯ simultaneously; record conflict and disarm instead of configuring/suppressing them.

### Troubleshooting physical shortcut Arm

Look at **Status**, **Last Arm Attempt**, **Last worker termination**, reader owner and monitor phase separately. Disarmed can be correct after an Arm rejection; the reason/recovery must remain visible. `monitor_active` / `probe_active` means stop diagnostics/probing explicitly; `shortcut_already_active` means Disarm first. Stale candidate/metadata requires native Rescan/reselect; stale generation requires a status refresh/retry. Access/busy/open/read failures require manual retry/rescan as instructed, never elevation or exclusive takeover. Initial report silence has the existing five-second limit, and later >1.5s gaps require a fresh release baseline.

The user reports physical ⋯ successfully toggled QAM during gameplay, followed by an apparently silent rearm attempt after game close/native monitoring. The exact hardware cause is unproven. Prior code returned plain preflight errors without recording them, had no immediate pending indicator, and could disable Arm due to ownership or stale UI selection without a prominent adjacent explanation. Prior `accept` did not clear caught errors on successful polls; that suspected behavior was not reproduced. New tests cover explicit rejected attempts while phase stays Disarmed, worker open/read/spawn/unexpected failure, recovery, delayed responses/events and polling during pending Arm. No game-close detection/reconnect is implemented.

Use **Copy Shortcut Diagnostic Summary** immediately on failure before another attempt replaces the record. It contains only safe enums/booleans/numeric interface metadata/version, not arbitrary OS errors or input. Page departure sends Stop Monitoring asynchronously; wait for owner None, or return to Controller and explicitly Stop. Armed mode intentionally survives navigation/minimization and is not stopped by diagnostic cleanup. New failure details remain in the persistent main-app shortcut section across pages.

## Temporary Step 5E QAM slow-refresh test build

QAM Slow Refresh diagnostics are intentionally retained as a test-only development tool until the controller feature development phase is complete. The user has completed the Step 5E physical acceptance checks on Deck LCD / Windows 11. Retention supersedes the earlier remove-before-merge instruction; this is not a supported production feature.

Default builds (including `pnpm dev`) have no diagnostic control. Only the exact string `VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS=true` enables it. Vite statically replaces this [build-time environment value](https://vite.dev/guide/env-and-mode); localStorage, URL parameters and runtime settings cannot enable a compiled normal build. No dependency is added. Do not persist this flag in an env file or publish the resulting build as a standard release.

macOS authoring / frontend verification:

```sh
VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS=true pnpm build:web
node scripts/verify-qam-focus-build.mjs enabled
# Native test bundle (or replace build with dev to launch locally):
VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS=true pnpm build --bundles app
```

Windows PowerShell, prepared native toolchain:

```powershell
$env:VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS = "true"
try {
  pnpm build --target x86_64-pc-windows-msvc --bundles nsis
  node scripts/verify-qam-focus-build.mjs enabled
} finally {
  Remove-Item Env:VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS
}
```

These commands keep the existing version and application identity. Exit Nepteer before replacing/installing; do not run normal and test instances concurrently. The test-only workflow `qam-focus-diagnostics.yml` runs only on explicit manual dispatch, guarded to exact `refs/heads/main`, `refs/heads/feat/qam-navigation-ux` or `refs/heads/feat/qam-interaction-refinements`, and builds Windows separately, verifies the final frontend contains the test label/button and delay chunk, and extracts/verifies `asInvoker`, `uiAccess=false`. It uploads `TEST-ONLY-qam-focus-diagnostics-windows-x86_64-<SHA>` with explicitly renamed executable/installer and a warning README. It does not create a release. The QAM itself labels **TEST BUILD ONLY**. Ordinary Desktop CI forces the flag false and verifies exclusion after Windows native packaging; Optional macOS Validation preserves the corresponding check after macOS native packaging.

The test-build order is Close → Refresh battery → Test Slow Refresh (5s) → Performance → Controller → Display → Settings. While loading, both refresh buttons retain keyboard focusability (`aria-disabled`/`aria-busy`) but are skipped as D-pad destinations; A on either is ignored. From focused busy Test Slow Refresh, Up reaches Close and Down reaches Performance. Tab/Shift+Tab can still visit both busy buttons. No hold-repeat or new controller capability is added.

The same refresh function starts the native telemetry read immediately, then coordinates a cancelable non-blocking JS timer with its outcome. Early read errors wait for the timer too; reads slower than five seconds remain pending until they settle. Hide, provider replacement, genuine reopen and unmount invalidate/cancel the old timer. Existing sequence/alive checks fence late telemetry. No native read is canceled/replaced by a fake reading, and no diagnostic timer becomes a native navigation lease: activation returns immediately and completes the existing claim normally.

Normal production verification (repeat after diagnostic builds to restore normal output):

```sh
VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS=false pnpm build:web
node scripts/verify-qam-focus-build.mjs disabled
```

On PowerShell set the env variable to `"false"` for that build, then remove it. The checker requires the button text, TEST BUILD ONLY label and dynamic delay chunk all absent, or all present for `enabled`. CI applies the same checks to the frontend input used by native packaging; this is compiled-artifact evidence, not a Windows GUI test. Normal Refresh stays immediate in either build.

The diagnostic UI/flag/helper/types, automated tests and build verification are retained by explicit user decision. Reassess their removal after controller feature development is complete, rather than removing them immediately before Step 5E merge. Keep normal build exclusion and the production focus/duplicate-read fix. See WINDOWS_TESTING.md for the user-reported acceptance and repeatable desktop-only checks.

### Explicit manual packaging in GitHub Actions

1. Open [TEST ONLY - QAM Focus Diagnostics](https://github.com/weiliang79/nepteer/actions/workflows/qam-focus-diagnostics.yml) in the repository's Actions tab.
2. Choose **Run workflow**, then select `feat/qam-interaction-refinements` for Step 5F, the retained `feat/qam-navigation-ux` branch or `main`. Only those exact branch refs pass the job guard; other branches and tags are skipped without an artifact.
3. Click **Run workflow** explicitly. Pushes, PRs, normal CI, releases and tags do not trigger this workflow. No reusable-workflow or completion-event trigger is configured.
4. Open the successful run and download **Artifacts → TEST-ONLY-qam-focus-diagnostics-windows-x86_64-<SHA>**. It contains the explicitly named test executable/NSIS installer and warning README. Check the commit and TEST BUILD ONLY label in QAM before testing.
5. Exit the normal Nepteer instance before installing/running the diagnostic build. The same application identity/version is used; never run both concurrently. Return to the normal artifact for ordinary use.

[GitHub's manual-run documentation](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/manually-run-a-workflow) describes write-access and default-branch prerequisites. Observed here: the explicit CLI request on `feat/qam-navigation-ux` was accepted before merge, while `main` did not contain this workflow. This confirms feature-branch CLI eligibility in this repository, not that the web Run workflow button is always available before merge. Use the CLI below if the web control is unavailable. Report any failed/unavailable dispatch honestly; never add a temporary push trigger or modify main to force it. Once the workflow is merged to main, main is also an allowed manual ref; actual main dispatch remains a post-merge check.

CLI equivalent (authenticated GitHub CLI with repository access):

```sh
gh workflow run qam-focus-diagnostics.yml --repo weiliang79/nepteer --ref feat/qam-interaction-refinements
# After merge, choose main instead when desired:
gh workflow run qam-focus-diagnostics.yml --repo weiliang79/nepteer --ref main
```

Neither command is automatic. Standard Desktop CI keeps `VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS: "false"` and its unchanged `node scripts/verify-qam-focus-build.mjs disabled` post-packaging check. Manual diagnostic packaging keeps the exact true flag, enabled-output verification, x86_64/NSIS build, asInvoker/uiAccess=false manifest check, read-only workflow token and test-only upload; it never publishes a GitHub Release.
