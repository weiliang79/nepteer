# AGENTS.md — Nepteer

## Mission

Nepteer is an independently implemented, open-source-oriented Windows handheld companion, initially targeting the **Steam Deck LCD running Windows 11**. It aims to provide SteamOS-inspired system telemetry, quick controls, input mapping, power/fan profiles, and a controller-friendly Quick Access Menu. **The current milestone is Step 6C.1, explicitly authorized battery telemetry resilience implementation under merged Step 6C Decision A. Physical acceptance remains separately authorized; corrected Step 6B.9 evidence confirms no GPU temperature.**

Repository: https://github.com/weiliang79/nepteer

## Step 6C.1 — Battery telemetry resilience implementation

Explicitly authorized implementation under the unchanged [Step 6C contract](docs/decisions/step-6c-battery-telemetry-resilience.md). Work on `feat/battery-telemetry-resilience` from verified PR #21 squash `fd199ae9f4b1b117d96dae0e4bfa3fa2c6284de2`, with successful [post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/46885445502). Implement the shared two-slot power coordinator, one-shot dedicated identity thread, zero identity wait, bounded session identity cache, checked native provider generation, shutdown closure, minimal Dashboard retry copy and deterministic C01–C29 coverage. Commit/push validated implementation; do not merge automatically.

The user explicitly amended the frontend scope: remove only the Dashboard provider selector's loading disablement so Mock remains selectable during pending Windows work. Retain layout/options/main-only authority, disabled manual Refresh and effect cleanup; add deterministic late-success/failure/finalizer tests and native saturation evidence. See the [implementation record](docs/decisions/step-6c1-battery-telemetry-resilience-implementation.md).

The user separately approved one additional ordinary-CI line: `matrix.os: [macos-latest, windows-latest]` → `[macos-26-intel, windows-latest]`, following a hosted arm64 capacity cancellation before any macOS step ran. Preserve every validation/packaging step and all triggers/permissions/manual workflow authorization. Report macOS x64 CI separately from the passing local macOS ARM build.

Preserve wire schema/bindings, dependencies/lockfiles, battery conversion, mock samples, permissions/manifests/installer privileges, version, controller/HID/QAM/preferences and manual diagnostic triggers/refs. Add only this exact branch to ordinary CI. Step 6B stays closed; no sensor research or physical execution. Retain Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh; restore normal output. No battery cache, polling, retries or native cancellation/bounded total shutdown claim. Physical acceptance needs separate authorization. Historical restrictions below describe their original milestones.

## Historical milestone: Step 6C — Battery telemetry resilience design

**Decision A — bounded architecture specified for separately authorized implementation.** The [design and acceptance contract](docs/decisions/step-6c-battery-telemetry-resilience.md) confirms that the current sequential Windows power/WMI snapshot can withhold completed battery data while optional identity has not returned. Proposed Alternative B keeps one session-wide identity attempt on a dedicated thread, zero identity wait, no queued identity work, at most two submitted/running power tasks and no power admission wait queue. A blocked identity operation remains occupied without replacement; subsequent battery reads do not depend on it. One successful normalized Windows identity entry may be reused for the session; failure/empty results stop further identity admission until restart. No battery cache, polling or native cancellation claim.

Research baseline is merged Step 6B.9 / [PR #20](https://github.com/weiliang79/nepteer/pull/20), `9a268a788581905ddb6cfab3b695c3b283c41cbf`, with actual successful main push [Desktop CI 46875001894](https://github.com/weiliang79/nepteer/actions/runs/46875001894). Work on `research/battery-telemetry-resilience`; commit/push validated documentation and only the exact ordinary-CI branch filter. Do not merge automatically. Production implementation, DTOs/bindings, dependencies/lockfiles, permissions, manifests, installer identity/privileges, controller/QAM/preferences and manual diagnostic triggers/refs remain unchanged. A blocked power call and total shutdown remain outside the proposed WMI-isolation guarantee.

Step 6B is closed: corrected screenshots show CPU 65.0°C/63.8°C, no GPU temperature and unavailable fan RPM; earlier successful GPU-temperature claims remain superseded. Preserve Step 6B.9 evidence unchanged. CPU/GPU/fan remain deferred and production null/false. No Step 6B.10, repeated hash comparison, new screenshots, monitor survey, WMI research query, probe or physical execution. Step 6B.2 stays unmerged and is not imported. Preserve Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh, with normal output restored after verification.

Exactly one next milestone: **Step 6C.1, narrowly scoped battery telemetry resilience implementation, only after separate explicit approval**. Its scope is the selected native contract, internal provider-generation fence, minimal truthful Dashboard retry copy and deterministic C01–C29 acceptance tests, without a new wire schema or dependency. Step 6C itself implements none of these. No physical test is authorized.

## Historical milestone: Step 6B.9 — GPU temperature display reconciliation

Work on `research/steam-deck-tools-gpu-temperature-display` from merged main `491e25e81d1fb42c5970d53821a6240d7a24b917`, Step 6B.8 / [PR #19](https://github.com/weiliang79/nepteer/pull/19). Predecessor branch commit `4b6e7816badf44c7bcd534ade00061058126c0f5` matches its remote; main contains its research. Baseline [post-merge CI](https://github.com/weiliang79/nepteer/actions/runs/46858408790) passed on that exact SHA, separately from the successful predecessor-branch CI. Follow the [6B.9 decision](docs/decisions/step-6b9-steam-deck-tools-gpu-display-reconciliation.md). Commit/push validated research and only the exact ordinary-CI branch filter; do not merge automatically.

**Decision C — bounded to the inspected ordinary official GPU_T path.** The supplied screenshots reconcile the presentation: CPU is 65.0°C in Detail and 63.8°C in Full; neither displays GPU temperature, and both show unavailable fan RPM. Fan Control v0.7.4 shows Default, `KernelDriversLoaded: False`, blank sensor fields and blank CurrentRPM. The earlier successful-GPU-temperature claim is withdrawn. Compiled `GPU Temperature` versus default `GPU Core` exact-name mismatch and missing-field omission remain established; no applicable rename/fallback or successful physical GPU acquisition is demonstrated. Runtime getter, freshness and standard-user support remain unresolved.

Exactly one recommended next action: defer further GPU-temperature investigation and retain unavailable standalone telemetry. The requested three screenshots have been directly inspected and embedded in the decision; no new screenshot, probe, settings change or hardware execution is requested or authorized.

User-reported installed identity is preserved. Independently rehashed official references match Step 6B.8; the prompt's PerformanceOverlay.dll hash is a 63-character transcription missing F, not evidence of a different binary. Do not silently record four literal matches or request another comparison.

Public SDT/LHM source and official binaries may be inspected read-only for factual interoperability research; no copying, translation, adaptation or vendoring of implementation. No executable, dependency/workspace, loader/binding/shim/ABI fixture, SDK or monitoring execution, runtime loading/query, driver/service/helper, UAC bypass/manifest change, direct hardware access, tuning/fan writes, polling/retries or persistent sensor logs. No AMD contact or project-wide license selection. Native acquisition, semantics/freshness, ordinary-user privilege, ABI/cleanup, licensing and trusted loading remain unresolved. CPU/fan deferred; no mandatory external monitor. Step 6B.2 remains unmerged and is not imported.

Preserve production WindowsProvider/get_telemetry and battery, null CPU/GPU/fan and false capabilities, DTOs/bindings/mocks/frontend/preferences, controller/HID/navigation/arming/reader, permissions, installer identity/privileges, manifests/packaging and dependencies/lockfiles. Keep Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh unchanged. Run standard checks, both inventories, Markdown/local links/anchors/scope, existing standalone synthetic checks and both QAM output verifiers, restore normal output; verify final native Windows/macOS CI/packaging/extracted manifests. No manual trigger/ref changes or new physical test.

> Current evidence correction: any earlier successful GPU-temperature display claim in the historical material below is superseded by the Step 6B.9 screenshots. The visible temperatures are CPU-labelled; no GPU temperature is confirmed.

## Historical milestone: Step 6B.8 — Steam Deck Tools GPU temperature path

Work on `research/steam-deck-tools-gpu-temperature-path` from verified main `585031f696623cbc8651e87db836cf91ec27a9fb`, merged Step 6B.7 / [PR #18](https://github.com/weiliang79/nepteer/pull/18). Actual [post-merge Desktop CI 46154118540](https://github.com/weiliang79/nepteer/actions/runs/46154118540) passed on that SHA. Follow the [6B.8 decision](docs/decisions/step-6b8-steam-deck-tools-gpu-temperature-path.md). Commit/push validated research and only the exact ordinary-CI branch filter; do not merge automatically.

Decision D: the observed installed acquisition chain remains unresolved. Official SDT main/0.7.4 elevates unconditionally; its runtime kernel-driver option does not change the manifest/token or prove Ring0 absence. LHM 0.9.1 release source has legacy OD5, N edge and PMLog edge paths, but GPU Core versus GPU Temperature lookup differs. Ordinary-user ADL candidate classification B is not a demonstrated target path or GPU-specific admin requirement. Exactly one next investigation: reconcile installed version/build and relevant hashes against official archives/matching source without monitoring execution or settings changes. No diagnostic implementation is authorized.

Public Steam Deck Tools source inspection is permitted only for read-only factual interoperability research in this milestone, superseding earlier inspection prohibitions narrowly. No copying, translation, adaptation or vendoring of SDT/LHM implementation. Preserve historical decisions/evidence, licensing gates and 6B.2 unmerged status. No AMD contact or project-wide license selection.

No executable, Cargo workspace, dependency, loader adaptation, generated binding, shim, ABI fixture, artifact job, SDK install/execution, runtime loading/initialization or hardware query. Implementation and physical execution need separate authorization. No UAC bypass, manifest patch/elevation experiment, driver/service/helper installation, direct EC/register/MSR/SMU/PCI/bus/private IOCTL, tuning/writes, polling/retries or persistent sensor logs. No mandatory external monitor. CPU/fan remain deferred.

Preserve WindowsProvider/get_telemetry and battery behavior, null CPU/GPU/fan and false capabilities, DTOs/bindings/mocks/frontend/QAM/preferences, controller/HID/navigation/arming/reader, permissions, installer identity/privileges, manifests/packaging and production dependencies/lockfiles. Keep Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh unchanged. Run all standard checks, both inventories, Markdown/local links/anchors/scope, existing standalone synthetic checks, both QAM output verifiers and restored normal output. Verify final Windows/macOS CI, packaging and existing extracted manifests. Do not change manual diagnostic triggers/ref authorization. No new physical test.

## Historical milestone: Step 6B.7 — Standalone GPU telemetry alternative paths

Work on `research/standalone-gpu-telemetry-alternatives` from verified main `ea352589cce68316948611dd9e200ff1b27c7c03`, merged Step 6B.6 / [PR #17](https://github.com/weiliang79/nepteer/pull/17). Actual [post-merge Desktop CI 46136874511](https://github.com/weiliang79/nepteer/actions/runs/46136874511) passed on that SHA. Follow the [6B.7 decision](docs/decisions/step-6b7-standalone-gpu-telemetry-alternatives.md). Commit/push validated research and only the exact ordinary-CI branch filter; do not merge automatically.

Decision B retains MIT-only ADLX as best specified technical candidate, without complete-consumer/public-binary/runtime clearance. Header-free builds avoid one root-licensed activity, not all obligations. ADL has MIT headers plus restrictive SDK terms and no verified Deck advantage. DXCore documents temperature/support/physical index, but typed temperature output, semantics/freshness and target compatibility remain unresolved. Do not guess buffers or repeat D3DKMT. Exactly one proposed next milestone: Step 6C battery telemetry resilience design, with GPU deferred; no new sensor survey without authoritative evidence. This is a future proposal, not implementation authorization.

Research only: no ADLX/ADL/DXCore workspace/dependency, loader adaptation, generated bindings, ABI fixture/build, executable/artifact job, SDK install/execution, runtime loading/initialization or hardware query. No AMD contact/messages/tickets; no project-wide license selection. Preserve historical decisions/evidence and Step 6B.2 unmerged status; no Steam Deck Tools source reuse. Implementation and physical execution need separate authorization.

Preserve WindowsProvider/get_telemetry, null CPU/GPU/fan and false capabilities, DTOs/bindings/mocks/frontend/QAM/preferences, controller/HID/navigation/arming/reader, permissions, installer identity/privileges, manifests/packaging, production dependencies/lockfiles. CPU/fan remain deferred; no mandatory external monitor or fallback. No driver/service/helper, elevation, direct EC/register/MSR/SMU/I²C/SMBus/PCI/private IOCTL, tuning/writes, polling/retries or persistent sensor logs. Keep Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh unchanged.

Run all standard checks, both inventories, Markdown/local links/anchors/scope, existing standalone synthetic checks, both QAM output verifiers and restored normal output. Verify final Windows/macOS CI, packaging and existing extracted manifests. Do not change manual diagnostic triggers/ref authorization. No new physical test.

## Historical milestone: Step 6B.6 — ADLX Rust licensing and integration clearance

Work on `research/adlx-rust-integration-clearance` from verified main `bddc50de6059409610dfb454c21a913eb2132efc`, merged Step 6B.5 / [PR #16](https://github.com/weiliang79/nepteer/pull/16). Actual [post-merge Desktop CI 46127732100](https://github.com/weiliang79/nepteer/actions/runs/46127732100) passed on that exact SHA. Follow the [6B.6 decision](docs/decisions/step-6b6-adlx-rust-licensing-clearance.md). Commit/push validated research and the exact ordinary-CI branch filter; do not merge automatically.

Decision B recognizes the official `amd-adlx` component's substantive MIT permissions and root agreement §7 component exception. Do not assume the root agreement invalidates MIT or that MIT covers all SDK/runtime materials. Remaining clearance concerns root §§1.10/3/12 applicability to the original consumer after ABI-only header use, public executable/downstream terms and installed-runtime linking. Prepare precise questions only; no AMD messages/tickets. No project-wide license is chosen.

Research only: no ADLX workspace/dependency, loader adaptation, generated bindings, ABI build, executable/artifact job, SDK installation/execution, runtime loading/initialization or hardware query. Trusted runtime location/authenticity/dependencies, Windows x64 compiled ABI, initialization-version choice and partial-init/failed-termination contracts remain gates. MIT raw FFI is write-capable and is not a safe wrapper. Implementation and physical execution each require separate authorization; no new physical test is authorized.

Preserve WindowsProvider/get_telemetry, null CPU/GPU/fan and false capabilities, DTOs/bindings/mocks/frontend/QAM/preferences, controller/HID/navigation/arming/reader, permissions, installer identity/privileges, manifests/packaging and production dependencies/lockfiles. CPU/fan stay deferred; no mandatory external monitor or HWiNFO fallback. No driver/service/helper, elevation, direct EC/register/MSR/SMU/I²C/SMBus/PCI/private IOCTL, tuning/writes, polling/retries or persistent sensor logs. No Steam Deck Tools source reuse or Step 6B.2 implementation import; preserve historical evidence/decisions.

Run all standard checks, both inventories, Markdown/local links/anchors/scope, existing standalone synthetic checks, both QAM output verifiers and restored normal output. Verify final Windows/macOS CI, packaging and existing extracted manifests. Do not change manual diagnostic triggers/ref authorization. Keep Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh unchanged.

## Historical milestone: Step 6B.5 — ADLX feasibility, distribution blocked

Work on `experiment/windows-adlx-gpu-temperature` from verified main `caf71d01d9a1a3af1bf641e170660b20a77a0be4`, merged Step 6B.4 / [PR #15](https://github.com/weiliang79/nepteer/pull/15). Actual [post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/46112493280) passed on that exact SHA. Follow the [6B.5 blocker report](docs/experiments/step-6b5-adlx-gpu-temperature.md) and [6B.4 section 21](docs/decisions/step-6b4-standalone-sensor-architecture.md#21-one-recommended-next-experiment--conditional-adlx-gpu-read). Commit/push validated documentation and the exact ordinary-CI branch filter; do not merge automatically.

The user conditionally authorized an isolated one-shot diagnostic only after licensing and API gates. Gate A remains unresolved: the pinned SDK agreement restricts source/distribution, while the official Rust component has an MIT license whose relationship to the root agreement needs clarification. Deliver Outcome B; no ADLX workspace, bindings, SDK-derived implementation, shim, executable, DLL redistribution or artifact job. Public hosting and a component license do not by themselves resolve the applicable combined terms. No SDK installation/execution or hardware queries by Codex/CI. Obtain scoped licensing clarification before implementation; physical execution still requires separate explicit user approval after reviewed code/artifact/ABI gates.

Preserve WindowsProvider/get_telemetry, null CPU/GPU/fan and false capabilities, DTOs/bindings/mocks/frontend/QAM/preferences, controller/HID/navigation/arming/reader, permissions, installer identity/privileges, packaging and production dependencies. CPU/fan stay deferred; standalone excludes a mandatory external monitor. No elevation, new driver/service/helper, firmware/direct EC/MSR/SMU/bus/PCI/register/private IOCTL access, controls, polling/retries or persistent sensor logs. Do not import 6B.2 at `f8d4581aa8b5c8896a2adf28e2c029cdcaf3d810`; its undisclosed rejected raw value establishes no ADLX conclusion. Preserve 6B.3 evidence and historical decisions.

Run all standard checks, both inventories, links/anchors/Markdown/scope, existing standalone synthetic checks, both QAM output verifiers and restored normal output. Verify final Windows/macOS CI and existing extracted-manifest checks. Do not change manual diagnostic triggers/ref authorization. Keep Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh unchanged. No new physical test is authorized.

## Historical milestone: Step 6B.4 — Standalone sensor architecture

Work on `research/standalone-sensor-architecture` from verified main `8ef71e11c3f770e96ae8c7c3e03aa92e37a904a0`, merged Step 6B.3 / [PR #14](https://github.com/weiliang79/nepteer/pull/14). Actual [post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/46027156422) completed successfully. Follow [the architecture decision](docs/decisions/step-6b4-standalone-sensor-architecture.md). Commit/push validated documentation and exact ordinary-CI branch filter only; do not merge automatically.

Standalone Nepteer must not require a separately running monitor. CPU and measured Jupiter fan RPM remain deferred; ADLX is only a conditional next GPU experiment after license/documentation review and separate implementation/physical authorization. Its API existence is not Custom APU 0405/Valve-driver compatibility. The ADLX SDK agreement is a material source/distribution gate; no SDK-derived bindings, redistributable or hardware diagnostic is authorized here. Ryzen SDK acquisition privileges, custom-APU coverage and applicable redistribution terms remain unresolved. No privileged architecture is selected.

Preserve WindowsProvider/get_telemetry, null CPU/GPU/fan and false capabilities, DTO/bindings, mocks, frontend/QAM, preferences, controller/HID/navigation/arming/reader, permissions, installer identity/privileges and production dependencies. Conceptual per-field provenance/freshness/admission changes require a future scope; do not implement them. No sensors, new executable, polling, hardware queries in CI/on target, SDK installation/execution, driver/service/helper, elevation, firmware methods, direct EC/MSR/SMU/bus/PCI/register/private IOCTL access, writes or persistent sensor logs. Read-only marketing does not establish an unprivileged acquisition chain.

Step 6B.2 remains on unmerged `experiment/windows-gpu-temperature-d3dkmt` at `f8d4581aa8b5c8896a2adf28e2c029cdcaf3d810`; read its procedure there only, never import it. User-reported API success with rejected temperature discloses no raw value/sentinel and rules out no other native API. Preserve 6B.3 screenshot evidence and interface blocker unchanged; HWiNFO is research reference, not production provider. Historical pending language below retains its original context. Keep Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh unchanged. Run standard checks, both inventories, links/Markdown/scope, existing standalone synthetic checks, both QAM output verifiers, restore normal output, and verify final Windows/macOS CI/manifest checks. No new physical test is authorized.

## Historical milestone: Step 6B.3 — HWiNFO shared-memory feasibility

Work on `experiment/hwinfo-shared-memory-feasibility` from verified main `82d16da561de11757b30f4f8d03b68e77b04f755` (Step 6B.1 / PR #13, successful post-merge Desktop CI). Step 6B.2 at `f8d4581aa8b5c8896a2adf28e2c029cdcaf3d810` is unmerged; read its procedure only on its own branch, never import it. Follow [the experiment](docs/experiments/step-6b3-hwinfo-shared-memory.md). Commit/push validated work; do not merge automatically.

Only isolated Windows x86_64 Rust diagnostic, interface/licensing research, synthetic tests, documentation and ordinary CI additions are authorized. Separate workspace/lockfile; no app/installer/QAM inclusion. Official ABI/name/synchronization contract remains unverified because publisher pages could not be retrieved. Current executable must fail closed without mapping access or parsing; do not replace missing contracts with community offsets. Obtain authorized publisher materials and review terms before implementing access. Future read-only ordinary-user access must not elevate, change ACLs, open publisher processes, or acquire hardware directly. No polling/retries/background work, HWiNFO bundling/launch/restart/configuration or sharing-limit bypass. Respect the non-Pro 12-hour limit. No hardware invocation in CI. Physical access awaits reviewed implementation and deliberate user choice; --read-once needs explicit user approval, publisher-off testing separate approval.

Preserve production null CPU/GPU/fan and false capabilities, WindowsProvider/get_telemetry, DTO/mock/frontend/preferences/controller/HID/navigation/arming/reader/permissions/installer identity and production dependencies. Screenshot readings are user-reported candidates, never independently verified shared-memory evidence. Freshness, attribution and ordinary-user compatibility remain unresolved. No elevation/helpers/drivers/services, EC/ACPI/MSR/SMU/bus/PCI/register/private IOCTL access, writes, stress load, network or persistent sensor logs. Keep Step 5D desktop-only/pass-through, Step 5F press-edge-only and manual Slow Refresh unchanged. Run all standard checks, inventories, standalone checks, native CI/manifest, links/scope and both QAM output verifiers; restore normal output.

## Historical milestone: Step 6B.1 — Windows sensor feasibility research

Work on `research/windows-sensor-feasibility` from verified main `8d54db41b8995274ccbe37f57257988bb38dd08f` (PR #12). Step 6A is merged; PR #12 records user-reported LCD/Windows 11 acceptance, 12/12 passed. [Post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/45934968732) succeeded on that commit. Historical pending statements below retain their original handoff meaning.

This milestone changes documentation/research only, plus the exact branch in ordinary CI push filters. Follow [the sensor decision](docs/decisions/step-6b1-windows-sensor-feasibility.md): retain null CPU/GPU/fan and false sensor capabilities. GPU D3DKMT adapter temperature is a candidate for a separately approved bounded experiment; target support, attribution, freshness and lifecycle remain unresolved. CPU/fan and third-party providers are deferred. No hardware probing, SDK/tool execution, sensor implementation, new command, background task, permission, dependency, runtime, mock, manifest or native/controller change. No EC/MSR/bus/PCI/private IOCTL access, driver/service installation, elevation or hardware writes. Do not inspect/reuse Steam Deck Tools source.

Run all standard frontend/Rust/binding/format checks, inventories, documentation-link and scope checks; preserve unchanged Windows/macOS CI and manual diagnostic behavior. Commit/push validated research; do not merge. Physical discovery is optional, manual and pending under the decision procedure. Step 5D desktop-only/pass-through and Step 5F press-edge-only decisions remain authoritative.

## Historical milestone: Step 6A — Functional QAM Settings

Work on `feat/qam-functional-settings` from verified main `a18c6ae47a892c403aff4473c3234fa273b1f1a5` (PR #11). Commit/push validated changes; do not merge automatically. Step 5F is merged as PR #11 at `a18c6ae47a892c403aff4473c3234fa273b1f1a5`. The PR records user-reported Steam Deck LCD / Windows 11 acceptance, 10/10 passed. [Post-merge Desktop CI](https://github.com/weiliang79/nepteer/actions/runs/45866445385) completed successfully on that exact commit. Historical pending statements below describe their original handoffs; they do not replace that later evidence. Step 6A hardware acceptance is pending.

Reuse `Preferences { theme, unit }` and `nepteer.preferences`, including legacy validation/defaults. Dashboard and QAM share the frontend store implementation. Storage notifications plus a same-origin BroadcastChannel exchange validated enum values and bounded per-field revisions; concurrent fields merge, received state is not rebroadcast, startup/reopen requests peer state. Preserve session values on storage failure and expose unsaved/synchronization errors honestly. Browser tests are not native WebView2 evidence. Any necessary native command or permission expansion requires separate approval.

Production collapsed order stays Close, Refresh, Performance, Controller, Display, Settings. Expanded Settings appends Dark, Light, Celsius, Fahrenheit; diagnostics insert Slow Refresh after Refresh. Only actual visible/available marked DOM controls are navigation targets. A reuses each button handler; B collapses the expanded section and restores its owner, otherwise closes. Left/Right remain no-op. Expansion retains Settings focus, selection retains option focus, removal restores its parent safely, updates/refresh never restore old focus. Tab, Enter/Space, mouse and touch work without arming; never force pointer focus. Selected marks, expansion and actual-focus outlines are distinct. Scroll the section navigation within the existing work area.

No Rust, HID/parser/mappings, arming/deadlines, reader ownership, queue, claim/completion, visibility epochs, foreground/cleanup, bindings, permissions/CSP, manifest, installer identity/privileges, dependency graph or runtime-version changes. Step 5D desktop-only/pass-through and Step 5F press-edge-only decisions remain authoritative. No automatic arming, game-input interception/isolation, hardware writes, drivers, services or held-repeat.

Retain exact-true Slow Refresh gate/helper/types/checker/tests and manual-only packaging. Add only this exact feature branch to ordinary CI and diagnostic ref allowlists, preserving existing branches and triggers. Run all standard checks, inventories, documentation links, both output verifiers, native Windows/macOS CI/packaging/manifest verification; restore normal output. New Windows cross-window, visual, touch/controller and cleanup acceptance remains pending per `docs/WINDOWS_TESTING.md`.

## Completed milestone: Step 5F — QAM interaction refinements

Work on `feat/qam-interaction-refinements` from latest main including PR #10 `c246bd268d12bb393f362200e63d44b6cf69c8ba`. Step 5E is complete with user-reported Deck LCD/Windows 11 desktop acceptance for ⋯, D-pad/A/B, refresh focus/pending interaction, immediate hide/reopen and safe Disarm. That evidence does not validate new Step 5F styling or recovery. Commit/push verified changes; do not merge automatically. Step 5D's desktop-only/no-input-isolation decision remains authoritative.

Scope: frontend actual-DOM focus visibility, approved existing control targeting, predictable explicit-action recovery and focused regression coverage. No selected-index state, focus polling, synthetic OS input or foreground manipulation. Production order remains Close, Refresh, Performance, Controller, Display, Settings; busy Refresh stays keyboard-focusable but controller-ineligible. The test-only build adds Slow Refresh after Refresh. Fresh native openings initialize Close once; redundant visibility and async updates never restore old focus. Preserve existing native claim/completion, stale generation/epoch/sequence checks, cancellation and telemetry ordering. CSS may style actual :focus within QAM to cover programmatic controller focus after pointer input; do not label browser tests as Windows WebView2 verification. Expansion must have a distinct cue from focus/hover/busy state. Mouse/touch focus follows the browser's actual active element without forced pointer focus handlers.

Read native code to document held-repeat feasibility, but do not implement or enable it without separate explicit Step 5F.1 approval. Keep press-edge-only semantics, all native tests, HID/parser/mappings/eligibility, ⋯ cooldown, thirty-minute deadline, one-reader ownership, queue capacity, claim/completion/visibility/cleanup/foreground contracts, permissions, bindings, manifest, installer privileges, version and dependency graph unchanged. No writes, services, drivers/elevation, output/feature reports, hooks, input routing/interception, emulation or game isolation. Document any native defect separately instead of fixing outside scope.

Retain the exact-true Slow Refresh build gate/helper/tests/checker and manual-only workflow. Add only the Step 5F branch to ordinary CI triggers and the diagnostic workflow's exact allowed-ref list, preserving main and the Step 5E branch; no automatic diagnostic trigger. Normal CI still forces false and verifies compiled exclusion. Run all standard checks, license inventories, normal/diagnostic verification and native CI. New Windows visual/focus acceptance remains pending until user testing; preserve all historical evidence below.

## Completed milestone: Step 5E — Non-invasive QAM UX

Work on `feat/qam-navigation-ux` from main `335f1e2a6cc1b9871cb04429ad9d2f1bbdb7888e` (PR #9). Step 5D is merged; its decision remains authoritative: retain desktop-only controller navigation and improve non-invasive UX. Commit/push validated changes with native Windows/macOS CI/artifacts; the user reports Step 5E physical acceptance complete on LCD/Windows 11; do not merge automatically.

Frontend-only scope: accessible native radio-style session choices, shortcut-only default (`navigation: false`), explicit desktop navigation (`navigation: true`), both existing acknowledgments reset on mode changes, no auto-arm or saved opt-in. Choices describe a manually confirmed existing SDT Desktop/X360 configuration, never detection or reconfiguration. Active reader sessions lock setup; readiness must come from current native phase/ownership/opened/worker/navigation/error status, not the selected next-session card. Connection failure means last-known state; Disarming is not completed cleanup. Keep safe diagnostics and actionable failures visible.

Prominent text warning before Arm: controller navigation does not block game input; desktop without an active game only. Explain the existing D-pad Up/Down, A, B, Left/Right no-op and physical ⋯ behavior. Reuse platform-native shortcut hints and keyboard/touch/dashboard alternatives. QAM guidance must be static/conditional copy without assuming current navigation mode, adding focus targets or resetting focus. Preserve its exact six-control order, actual focus, wrapping/disabled skipping, A/B handlers, claim/complete, epochs, telemetry and reduced motion.

Do not modify Rust/HID/parser/mappings/session/cooldown/ownership/navigation/window lifecycle/cleanup barriers, Tauri permissions or DTOs/bindings, manifest/installer, dependency graph or runtime version. No new commands, readers, writes, interception, output, hooks, injection, virtual devices, filtering, drivers/elevation/services, provider settings or routing experiments. Add only the feature branch to unchanged CI triggers. Run all standard checks and native packaging CI. Synthetic browser layouts/React tests are not physical Windows acceptance; preserve historical handoffs and Step 5D decision unchanged.

### Retained test-only QAM slow-refresh diagnostics

The user explicitly retains the build-gated **Test Slow Refresh (5s)** capability until controller feature development is complete. It is test-only development infrastructure, not a supported production feature; immediate removal before Step 5E merge is no longer required. Exact `VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS=true` enables it; unset/other values and development mode alone do not. Production keeps its six-control order and no diagnostic delay module. Test builds explicitly add one seventh control between Refresh and Performance, mark TEST BUILD ONLY and use the same telemetry/request ordering with an asynchronous >=5s frontend completion delay, including errors. Both refresh buttons stay keyboard-focusable but are skipped as busy controller destinations and cannot trigger duplicate reads. Timers are canceled/invalidated on hide, new request/provider/open and unmount. Never await the delay in navigation claim/complete or alter native cleanup.

The separate Windows test-artifact workflow must have only workflow_dispatch, with a job guard requiring that event and exact refs/heads/main, refs/heads/feat/qam-navigation-ux or refs/heads/feat/qam-interaction-refinements. No push, PR, tag, release, workflow_call or workflow_run trigger; normal CI must not dispatch it. GitHub documents a default-branch prerequisite for manual workflow discovery; explicit CLI dispatch has been accepted on this feature branch before merge. UI availability can differ. Never work around an unavailable dispatch by changing main or adding automatic triggers. Ordinary Windows/macOS CI forces the flag false and checks the final bundle excludes diagnostics. No version, app identity, installer privileges, Rust/HID/telemetry, permissions, native navigation, mappings or lifecycle changes. Test installer replaces the same app: exit other Nepteer instances and never run both simultaneously. Desktop without an active game; arming remains explicit. The user reports physical slow-refresh acceptance: D-pad, Tab/Shift+Tab, mouse/touch, duplicate protection, no completion focus theft, immediate close, stale-delay rejection on reopen and safe explicit Disarm. Preserve those observations separately from CI and avoid broader compatibility claims. Keep the flag/helper/types/tests/checker and gated UI unchanged. Reassess removal after controller development is complete. Preserve the production Refresh focus fix; no native/IPC/permission changes. Do not merge automatically.

## Completed milestone: Step 5D — Controller input-routing feasibility

Work on `research/controller-input-routing` from main `6f879e542feeee37c95a85615d926e6d5a48d64f` (PR #8). The user reports completed Step 5C.2 Windows acceptance. Preserve historical evidence and scope below; prior pending statements describe their original handoffs. This milestone is documentation/research only: audit the existing observer, compare documented Windows/provider input semantics and record an explicit recommendation in `docs/decisions/step-5d-controller-input-routing.md`. Commit/push reviewed research and verify existing native CI; do not merge.

Do not change production HID reading, QAM navigation/lifecycle, arming, capabilities, bindings, manifest, installer, dependency graph or runtime version. No interception, hooks, output/feature reports, exclusive ownership, virtual devices, injection, device hiding/configuration, tool/Steam settings, drivers, services, elevation, raw recordings or automatic recovery. Published Steam Deck Tools user documentation may be researched; its source must not be inspected/copied/translated. No game input experiment is authorized. A documentation-only PR is preferred; enabling its branch in unchanged CI is appropriate. Local native packaging may be skipped for documentation-only changes; retain full native CI, formatting/typecheck/frontend/Rust/Clippy/binding/whitespace checks and exact reporting.

Separate repository facts, documented API capabilities, inference and unknown physical behavior. Focus and native QAM visibility fence local actions; neither proves universal game input isolation. Research must account for API/runtime versions, SDT/Steam Input duplicate paths, unknown consumer APIs and process-independent crash recovery. Existing user-selected X360 context is not automatic detection. No new hardware verification is implied by CI or a conceptual policy model. Preserve all existing safety rules and previous decisions. Any future privileged filtering or virtual-output architecture requires a separately approved security/architecture milestone.

## Completed milestone: Step 5C.2 — Read-only QAM controller navigation

Work on `feat/qam-controller-navigation` from merged main `f638bdd23981aceaf523beaa4e805f387abeb223` (PR #7). Commit/push verified changes and native CI/artifacts; do not merge before hardware acceptance. User-provided LCD/Windows 11 evidence in manually reported Steam Deck Tools **X360 mode**, Steam running/Input unknown: eight positive sessions (two per direction), 40/40 cycles and sixteen idle/opposite/A/B negatives without false nominated edges; clean positives had no framing errors, gaps or unexpected known/unknown changes. Reviewed navigation mappings: Up 8, Down 11, Left 10, Right 9, A 7, B 5. This authorizes only desktop validation on exact 28DE:1205 interface 2, FFFF/0001, descriptor/actual65, deck_v1_zero_prefixed65. No alternative models/modes/formats are implied.

Reuse the existing armed reader and thirty-minute lifecycle. Desktop mode retains the existing ⋯-only path; explicit X360 session selection enables navigation, with both acknowledgments renewed and no setting persisted/detected/changed. Keep the ⋯ bit-50 behavior/cooldown exactly separate. Navigation has independent released baselines per control/opening, no held repeats, no diagonals/multiple navigation controls, and conservative suppression while X/Y/Steam/⋯ is held. Normal diagnostics/probe remain mutually exclusive with armed mode and keep their five-minute/thirty-second limits and non-promotion policy.

Only abstract Previous/Next/Left/Right/Activate/Back actions and ephemeral session/epoch/sequence tokens may target local quick-access. Native actual visibility/epoch and the shortcut fence must validate each claim. Bound pending work to four plus one delivery, including queued-age expiry. A granted UI delivery is a cleanup barrier until trusted completion or destruction of that specific renderer instance. No reader/status locks during window calls or IPC callbacks; no stale failure may disable a new generation. Never claim successful disarm while a granted delivery is outstanding. Document broken-renderer/transport delays honestly. Two QAM-only claim/complete commands may manage only these native offers, never HID ownership. Keep remote navigation/CSP and main-only arming boundaries intact.

React changes local DOM focus/uses existing handlers only: enabled-button wrapping, A activation, B collapse/close, Left/Right no-op. No synthetic OS/keyboard/gamepad input. Native opening epochs initialize focus once; redundant visibility/provider refresh must not steal focus. Initial tests require desktop with no active game. Shared read-only input is **not game input isolation**; no game/tool detection, interception, exclusive access, remapping/emulation, driver/admin/service, writes or game hooks. Preserve all historical architectural/safety rules below; their milestone exclusions describe prior scope. All new hardware behavior remains pending user acceptance.

## Completed milestone: Step 5B — Physical Quick Access shortcut

Work on `feat/neptune-qam-shortcut` from latest main after `6f1ecdd584ea8f3d53b2d4f38c7902ed3092215d`. Commit/push focused changes, verify native macOS/Windows CI and Windows artifacts; do not merge before review and new hardware testing. The user supplied positive A/B/X/Y/Steam/Quick Access correlations from Deck LCD/Windows 11, Steam Deck Tools controller Desktop mode, Steam running, Steam Input status unknown. Quick Access bit 50 had five presses/releases, stable released baseline, no missing/early/late/idle edges or gaps, distinct Steam bit 13, Steam-only negative control and Steam-held + QAM cycling. This authorizes only a narrowly scoped opt-in bit-50 shortcut test, not universal model/mode compatibility or any other input action.

Require explicit session-only consent and reviewed-configuration acknowledgment, native source and exact profile: VID 28DE/PID 1205, interface 2, usage FFFF/0001, descriptor 65, exact zero-prefixed65 v1/type09/body64 framing. Arm starts passive validation; only compatible reports plus fresh stable released baseline permit a press. No startup arming/persistence. Enforce a native monotonic 30-minute deadline, explicit Disarm, no renewal/reconnect. Diagnostics/probe and shortcut modes share one reader slot; reject conflicts and require explicit stop/disarm before switching. Keep diagnostic five-minute and probe thirty-second limits intact. Navigation/minimization does not stop an explicitly armed app-owned session; normal exit does.

Only released-to-pressed bit 50 may request existing QAM Action::Toggle. Initial held, held repeats, releases, invalid packets and timeouts cannot toggle. Require >=3 released reports over 200ms, invalidate on >1.5s stream gaps, and discard presses <350ms after an accepted press without deferred toggles. Invalid framing/read failure ends the session. Keep dispatch bounded and generation/deadline fenced after QAM lock acquisition; disarm invalidates pending work immediately and waits out already-started actions before returning. No reader/status lock during native window operations. Existing keyboard/dashboard/Escape/blur/focus/placement behavior stays authoritative in quick_access.rs.

Expose only minimal safe status/metadata through three main-only arm/disarm/status commands; QAM gains no management grants. No raw reports, held states, press history, unique IDs, new sensors/writes, input injection, remapping, Steam shortcuts, tool configuration/termination, drivers/admin/services/startup, hooks or game interaction. Normal diagnostics still do not publish physical events or automatically promote verification flags; the reviewed QAM shortcut is a separate narrow route. Do not suppress other tools' ⋯ actions or claim their modes were detected. Preserve all prior safety rules; old milestone exclusions are historical. Prefer no new dependency. Document collision/fullscreen/cancellation limits and require the 28-item new hardware checklist before merge.

## Completed milestone: Step 5A.1 — Physical candidate-bit correlation probe

Work on `feat/neptune-button-correlation` from latest main after Step 5A merge `be08de79c369921dac541a5efcb4d4fc8762a4ca`. Commit/push focused changes and validate native macOS/Windows CI/artifacts. Do not merge before code review and hardware testing. Step 5A is complete; this milestone only gathers correlation evidence, never promotes mappings or adds live physical events.

User-reported Windows 11 Deck LCD evidence: Steam Deck Tools installed, Steam Controller.exe running in Desktop mode; separate Steam/Steam Input status not confirmed. Interfaces: mouse 0x0001/0x0002 length 6, keyboard 0x0001/0x0006 length 9 (discovery only), vendor 0xFFFF/0x0001 descriptor 65 (eligible). The vendor interface returned length 65, zero-prefixed candidate type 0x09, 42,808 candidate reports and zero unsupported/malformed reports, with intermittent idle/increased activity during input. These aggregate observations do not fully verify framing or any bit mapping. Preserve the evidence at that strength.

Require manual discovery/interface/normal monitoring/control selection, separate explicit consent and Start Probe. Only the existing checked zero-prefixed 65-byte classifier and twelve candidate controls may feed the probe. No arbitrary offsets/masks, alternate interface selection or separate reader. Rust owns a fixed <=30s monotonic procedure, baseline/idle/five press-hold-release cycles/final release, deadline even without packets, stale-token/generation checks, immediate Abort and owner stop/rescan/error/disconnect/expiry/shutdown cleanup.

Keep only bounded aggregate counters and minimal private comparison state in memory. Expose/copy safe build/interface/format/control/status/environment labels/counts, never raw packets, changed masks, paths, serials or input history. No recordings, analytics, remote data or persistence. Unrelated changes are edge counts separated into known/unknown candidate-word bits, not changes to packet counters/analog fields. Observed candidate-bit correlation is pending independent review; missing/ambiguous/incompatible evidence cannot be positive. Never set framing_verified, physical_buttons_verified or ButtonVerified; normal physical states stay unavailable, native transition history empty, and physical Steam/⋯ QAM actions disabled.

Preserve native shared GENERIC_READ, one opt-in worker, bounded reads/cancellation, five-minute monitor limit, no auto-reconnect, main-only permissions/CSP, QAM shortcut/focus, read-only telemetry and explicit simulation. No HID writes, output/feature/configuration reports, exclusive access, mode/driver/service/admin changes, input injection, tools/Steam shutdown, remapping or new sensors/power controls. Manual environment labels are observation only. Do not consult/copy/translate Steam Deck Tools source. Prefer no new dependency. Report synthetic/CI results separately from actual probe hardware tests.

## Completed milestone: Step 5A — Evidence-gated Neptune input decoding

Work on `feat/neptune-input-decoding` from latest main after Step 4 merge `fdafc925451d2ae2753e54ad6b188d9b728c2bbd`. The user reports Step 4 hardware checks passed. No Windows report IDs, lengths, framing or physical-button correlations were supplied for Step 5A; those remain unverified. Commit/push focused changes to the feature branch, confirm native macOS/Windows CI/artifacts, and do not merge before code review and hardware testing.

Implement a small original safe Rust candidate parser based on primary published protocol facts, with explicit ID/framing/length/version validation and deterministic synthetic tests. Keep published candidate (Level 1), hardware framing verification (Level 2) and per-control physical verification (Level 3) separate. Synthetic tests, matching bytes and CI cannot promote evidence. With no verified physical mapping allowlist, native controls must stay unavailable and emit no transitions. Simulation is explicit and labeled, never an access-failure fallback. Only Phase 1 candidate buttons are implemented; other controls remain unavailable.

First valid state is a baseline, repeated held state creates no duplicate edge, and invalid packets/timeouts never become releases. Format/interface/session switches reset tracking. Keep history bounded, session-only and in memory; clear displayed input/history on stop, disconnect, expiry and shutdown. Parse only private borrowed bytes in the existing worker and emit bounded summaries at the existing rate. No raw-report export, serial/path exposure or disk input logging. Document a safe physical validation procedure and the missing evidence; do not enable physical mappings before independent validation.

Preserve Step 4 native shared GENERIC_READ, opt-in manual lifecycle, one worker, bounded waits/cancellation, five-minute limit, main-only permissions and Steam Input coexistence. Do not change native reader, capabilities or CSP without a verified need. No device writes/configuration, output/feature reports, exclusive takeover, admin, drivers, input injection/remapping, game hooks, services, sensors/power controls or physical Steam/⋯ QAM action. Step 5B behavior is not authorized by this milestone. Do not copy/translate Steam Deck Tools. Record SDL facts, immutable primary source links and applicable attribution/notices; add no dependency without need and license review.

## Completed milestone: Step 4 — Neptune discovery and read-only diagnostics

Work on `feat/neptune-discovery` from updated main after Step 3 merge `42bf0f4834df61d255b58dad6caab6acc25c30a7`. Steps 1–3 passed native CI and user-reported Windows Deck tests; the user reports 14 Step 3 tests passed. This evidence does not validate Step 4. Commit/push focused changes to the feature branch, verify native CI/artifacts, and do not merge until reviewed and hardware-tested.

Implement opt-in Windows HID candidate enumeration for VID 0x28DE / PID 0x1205, with safe metadata and manual rescan. Identifiers indicate candidates only. Never assume the first collection, a keyboard/mouse collection or a virtual Xbox controller is the physical controller input interface. Missing attributes/caps mean discovery-only. macOS native discovery remains unavailable; explicit simulation is labeled and never a read-failure fallback.

Use existing Windows bindings for SetupAPI/HID metadata and shared GENERIC_READ input only. Metadata opens request access zero. No output/feature reports, write access, exclusive fallback, device reconfiguration, detachment, driver changes or arbitrary keyboard observation. No auto-open at startup. Keep private paths in memory behind scan-local opaque IDs, never serials, instance IDs, path logging/IPC or raw report recording.

Rust owns a single worker, cancellation and actual status. Keep reads off the UI thread, timeouts bounded, notifications aggregated, stop/join deterministic, retries manual and sessions visibly bounded. Close main must stop/join monitoring before exit without blocking the native event loop. Only the main local window receives diagnostics commands/events; QAM gains no device permissions. Keep telemetry independent. Unknown report bytes never become buttons; raw readability is distinct from verified decoding. All button states remain unavailable until independently evidenced parser work is explicitly authorized.

No Steam/⋯ QAM action, controller navigation/remapping, virtual output, Lizard Mode, haptics/LED/firmware commands, input injection, hardware writes/sensors, services, startup persistence, admin, game hooks or anti-cheat interaction. Do not take ownership away from Steam Input or claim universal simultaneous access. Preserve all earlier architectural and safety requirements; prior milestone exclusions below describe their historical scopes.

## Completed milestone: Step 3 — Quick Access Menu foundation

Steps 1 and 2 passed native CI and user-reported Windows Steam Deck smoke tests. Step 2 merged at `dcc5fc4b589dbf5cd8f50150b26b6c6a4e0b5adb`. Work on `feat/quick-access-menu` from latest main. Commit/push reviewable changes to that branch, validate native macOS/Windows CI and upload Windows artifacts; do not merge to main without review.

Add exactly one separate `quick-access` window: hidden on startup, borderless, opaque, right-aligned within the selected display work area, on top while visible and absent from the Windows taskbar. Rust owns actual visibility, show/hide/toggle/query, close-to-hide and main-close-to-exit behavior. Reuse the existing telemetry provider and Rust DTOs. QAM may read the session provider but only main may change it. Keep permissions label-specific and minimal; no frontend window creation or arbitrary shortcut registration.

Use the official global-shortcut plugin with Ctrl+Alt+Q (Control+Option+Q on macOS) and a dashboard Open Quick Access fallback. Handle conflicts without crashing and clean up registration on exit. Windows foreground identity may be retained in memory solely for best-effort focus return; never read titles or log handles. Do not synthesize input, repeatedly force focus, attach input threads, bypass activation restrictions or inject into games. Outside-click blur must not steal focus back. Document macOS/Spaces and exclusive-fullscreen limitations and record new verification separately from the user-reported 14 successful Step 3 tests.

No new sensors, TDP/fan/clock writes, controller interception/mapping, virtual controllers, trackpad access, Neptune HID, Steam/⋯ interception, RTSS, drivers, services, startup persistence, game hooks or anti-cheat interaction. The QAM is the only overlay authorized in this milestone. Preserve the safety and architecture rules below; prior milestone exclusions describe their historical scope.

## Completed milestone: Step 2 — Windows read-only telemetry

Step 1 is complete: native macOS/Windows CI passed and the user reported all eight Windows Steam Deck smoke tests passed. Step 2 introduces Windows battery percentage/charging status using `GetSystemPowerStatus`, and non-identifying manufacturer/model via a narrowly selected native WMI query. Windows defaults to the real provider; macOS retains mock development. Explicit session-only mock selection is visible in Settings. Reads must never silently fall back to simulated values. Missing/unknown readings remain unavailable, zero remains valid, and no serial numbers or other unique identifiers are queried, persisted or logged. LCD/OLED classification remains unverified.

Keep the existing shared read-only trait, one typed IPC command, generated bindings, cross-platform tests and native Windows packaging. CPU/GPU temperatures and fan RPM stay unavailable in the real provider. No hardware writes, input mapping/injection, overlays, drivers or new services. Work on `feat/windows-telemetry`, commit/push to that branch as authorized, and do not merge to `main` before review. Report new hardware verification separately from the completed Step 1 smoke test.

## Completed milestone: Step 1 — Foundation

Produce a genuinely runnable Tauri **v2** desktop application with **Rust, React, TypeScript, Vite, pnpm, Tailwind CSS, and shadcn/ui**. macOS is the primary authoring environment; Windows x86_64 is the primary shipping target. Use a **mock-only hardware provider** to demonstrate a safe UI-to-Rust data path. Add CI that verifies the project on Windows and macOS (where supported by hosted runners).

### Required acceptance criteria

- A clean checkout installs dependencies and launches on a correctly prepared macOS development machine with documented commands.
- An x86_64 Windows build succeeds on GitHub Actions; its installable or runnable output is uploaded as a workflow artifact, if supported by the selected Tauri bundling configuration.
- A responsive desktop dashboard renders battery, temperatures, fan RPM and hardware capabilities from explicitly labeled **mock** data; unsupported metrics render as unavailable, never as zero.
- UI-to-Rust communication is demonstrated with a typed, read-only Tauri command returning a mock telemetry snapshot and capability information.
- A **single reusable mock provider interface** exists; no OS/hardware writes are implemented.
- Basic automated tests, lint/type-check/format commands and a clear README are provided; report any checks not executed.
- No administrator requirement, kernel-driver installation, privileged helper, or dependency on Steam Deck Tools.

## Engineering priorities

1. Safety and reversible behavior over feature breadth.
2. Correct and maintainable Rust/TypeScript interfaces over premature abstractions.
3. A working end-to-end vertical slice over placeholders that only look complete.
4. Minimal, explicit dependencies; prefer stable upstream-maintained packages and official Tauri v2 guidance.
5. Code that a solo developer can understand and iterate on.

## Implementation boundaries

- **Read-only/mock only in Step 1.** Never write fan duty, EC registers, TDP, GPU/CPU frequencies, BIOS/firmware settings, display modes, or input-injection controls. Do not install drivers.
- Do not claim mock readings are live. Label every sample value and data source in UI and API.
- Rust is the authority for device capability and telemetry models. Frontend communicates through typed Tauri IPC, not direct host hardware access.
- Separate read-only `TelemetryProvider` capabilities from future write-oriented control traits. For unsupported values, use `Option<T>` (or a typed unavailable status), not fabricated values or sentinel zero.
- Feature-gate/platform-gate Windows-specific integrations so macOS builds remain viable. Do not assume Windows APIs or devices exist on macOS.
- Keep the Tauri command surface narrow and use least-privilege Tauri v2 capabilities. No shell execution plugin or unrestricted filesystem scopes without a documented need.
- Never copy, mechanically translate, or bundle source from `ayufan/steam-deck-tools` (CC BY-NC-SA 4.0) without separate rights review. Independently implement documented interfaces; review and record every third-party dependency license before distribution. Do not assume the entire project is MIT-compatible until audited.
- Do not bypass Windows UAC, Secure Desktop, driver signing, anti-cheat, or operating-system security checks.
- Do not inject or hook into game processes in Step 1.
- Steam button, ⋯ button, rear buttons, trackpads, Neptune HID, Lizard Mode, virtual gamepads, RTSS, FPS limiting, TDP, fan control, and per-game profiles are **future work**, not Step 1 acceptance criteria.

## Design and architecture

Use a small pnpm workspace, with Tauri and the React app co-located to minimize friction. A reasonable starting shape:

```text
apps/desktop/
  src/                  # React + TypeScript UI
  src-tauri/            # Tauri v2 shell and Rust commands
crates/deck-core/       # domain types and read-only provider traits
crates/deck-hardware/   # mock provider now; Windows adapters later
packages/               # add only when demonstrated reuse requires it
 docs/                  # architecture, hardware safety, development
.github/workflows/      # CI
```

Adjust this shape if Tauri scaffolding requires it; document why. Avoid empty crates/packages and avoid creating a separate service in Step 1. If introducing multiple Rust crates complicates development, use internal Rust modules first and extract crates after tests justify the separation.

Initial domain model should support: platform/device identification, battery percentage and charge state, CPU/GPU temperatures, fan RPM, data source (`mock`, `windows`, or `unsupported`) and capability flags. Use defensively typed units and timestamped snapshots. Do not invent telemetry from a live system.

For the UI, create a restrained, controller/touch-friendly dashboard with a clear source indicator, responsive layout, simple navigation, and a future Quick Access Menu entry point. A production game overlay is **not** required now. Prepare navigation and design tokens without implementing OS-level overlay management.

## Development workflow

- Prefer a `feat/foundation` branch and a focused pull request to `main`; do not force-push or rewrite unrelated history.
- Before coding, inspect the repository and current upstream documentation for Tauri v2 and installed toolchain versions. Do not assume an existing project or fabricate passing commands.
- Implement in small checkpoints. Keep formatting, lint, type checks, Rust checks and unit tests executable from documented root scripts.
- Test mock provider behavior and UI rendering; ensure unsupported values are distinguishable from actual zero readings.
- Ensure macOS build/dev commands are documented separately from Windows compilation/test instructions.
- Use GitHub Actions on Windows (`windows-latest`) to validate the target; avoid assuming cross-compilation from macOS produces a supported Windows bundle.
- Keep build outputs, secrets, installer artifacts and machine-specific state out of Git.
- If you lack a Windows Steam Deck, mark hardware verification as pending; never imply CI proves hardware correctness.

## Agent reporting contract

At the end of each milestone, summarize:

1. Files/components added or changed and the reasoning.
2. Exact commands run and whether they passed; separately list commands not run.
3. CI status and the Windows artifact location, if available.
4. Actual versus mocked functionality.
5. Known limitations, dependencies/licenses to review, and next hardware-specific tests.
6. The commit hash and branch, if committed.

Do not silently expand scope. Ask before introducing native kernel access, admin privileges, game injection, or external copyrighted source reuse. Avoid committing/pushing unless the user explicitly requests it in the coding session.

## Planned future phases (not part of Step 1)

- Quick Access Menu: normally hidden controller-friendly window; Win32 focus/fullscreen behavior tested on Windows.
- Windows telemetry: documented Windows APIs and read-only sensors, with LCD/OLED detection.
- Input: Neptune HID observation; Steam/⋯, rear buttons, trackpads; investigate firmware Lizard Mode for UAC cursor fallback.
- Power: refresh rate, FPS limiter, validated TDP/GPU clock and fan controls only after hardware research and safe recovery design.
- Overlay: Tauri Quick Access Menu and potentially RTSS for noninteractive performance HUD.
- Profiles: per-game capability-aware settings and safe restoration.

## Background references

- Tauri v2: https://v2.tauri.app/
- Steam Deck Windows driver support: https://help.steampowered.com/en/faqs/view/6121-ECCD-D643-BAA8/
- Existing project studied for functionality only (do not copy): https://github.com/ayufan/steam-deck-tools
