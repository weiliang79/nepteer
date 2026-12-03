# Step 6C.2 — Automatic battery telemetry refresh

## 1. Executive summary and current status

**Implemented Alternative B, with the user’s explicit transport and permission scope amendment recorded in section 6.** Use one native, process-wide, completion-aware automatic scheduler integrated with the existing telemetry session. A five-second fixed delay follows completion, with no automatic backlog. Dashboard and QAM receive the same actual acquisition when both are eligible.

Production implementation and deterministic acceptance are described below. Physical acceptance remains separately authorized. The user explicitly authorizes visible periodic battery refresh in Step 6C.2, superseding the historical Step 6C.1 polling prohibition only for this scope.

## 2. Verified baseline provenance

On 2026-12-03 the initial worktree was clean on `main`. Read root `AGENTS.md`; tracked-file discovery found no nested `AGENTS.md`. `git fetch origin` succeeded. The connected GitHub account confirmed [PR #22](https://github.com/weiliang79/nepteer/pull/22) is closed and merged at **`c94013d919b4fbddbf43091bfebfa15d4c993042`**, on 2026-12-03 at 01:52:19 UTC. Its reviewed head is `9fdcc490df28622225b972f690738200970a853d`.

Local `HEAD` and fetched `origin/main` both equal that squash. `git diff --exit-code 9fdcc490df28622225b972f690738200970a853d origin/main` passed: the reviewed implementation tree is identical. There are no intervening main commits.

Actual **push-triggered main** [Desktop CI 47015112058](https://github.com/weiliang79/nepteer/actions/runs/47015112058) completed successfully on the squash SHA. All three jobs succeeded: Windows validation/NSIS packaging/application manifest verification, macOS Intel validation/application packaging, and the existing blocked HWiNFO synthetic/build/manifest job. Normal diagnostic exclusion and license inventories succeeded. This is separate from predecessor feature-branch run 46924705654.

Only after these checks was `feat/automatic-battery-refresh` created from `origin/main`. Branch creation required filesystem escalation for `.git/index.lock`; it succeeded without resetting or changing existing work. No merge was performed.

## 3. User-reported hardware motivation

The user reports H01–H13 **13 passed, 0 failed, 0 not observed** on Steam Deck LCD / Windows 11, normal v0.5.0-alpha.2 artifact, tested implementation `9fdcc490df28622225b972f690738200970a853d`. The model was Unavailable while other information displayed correctly. Battery percentage did not increment automatically while charging. Both observations conform to Step 6C.1. These are user reports, not agent-executed tests.

Only automatic battery refresh is reopened. Optional model availability remains accepted. [Step 6B.9](step-6b9-steam-deck-tools-gpu-display-reconciliation.md) and its original screenshots remain unchanged: CPU-labelled temperatures, no confirmed GPU temperature, unavailable fan RPM.

## 4. Existing acquisition and transport audit

| Boundary                        | Verified baseline behavior                                                                                                                                                                                                                                                                 | Design implication                                                                                                 |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------ |
| Dashboard `App.tsx`             | Effect keyed by mode/request; startup/manual/provider reads. Refresh clears snapshot/error and sets loading. Provider selector remains usable; manual Refresh disabled while loading. Section changes do not currently acquire.                                                            | Add immediate eligible section entry/restore; keep quiet updates distinct from foreground loading.                 |
| QAM `QuickAccess.tsx`           | Native status/epoch owns genuine opening; opening refreshes and focuses Close once. Provider notification queries native status and refreshes when visible. Sequence/alive guards reject obsolete responses/finalizers. Hide invalidates work. Manual activation uses a synchronous guard. | Automatic completion must avoid `opened`, focus changes, manual guard resets and section changes.                  |
| `telemetry.ts`                  | `get_telemetry` returns one `Snapshot` to one caller; no subscription or acquisition-kind parameter.                                                                                                                                                                                       | It cannot distribute a shared automatic result or convey scheduler interest.                                       |
| `lib.rs`                        | Main-only provider selection; provider notification is payload-free and sent to QAM. Actual session provider generation is private.                                                                                                                                                        | Existing notification has no snapshot, recipient revision or cycle identity.                                       |
| `coordinator.rs`                | Shared `Session`; checked generation; two permits before submission; actual task owns permit; separate one-shot identity; closure rejects admission/publication. No scheduler.                                                                                                             | Reuse actual admission and native ownership; add only scheduler state.                                             |
| `quick_access.rs`               | Native visibility query and epoch; native show/hide/query events; destruction reconciliation; existing navigation/exit barriers.                                                                                                                                                           | Integrate telemetry eligibility without changing navigation, focus or epoch semantics.                             |
| Native main visibility          | Installed Tauri 2.12.7 has `is_visible`, `is_minimized` and window event callbacks. Existing main handlers do not report the selected React section.                                                                                                                                       | Native state can validate visibility/minimize, but cannot infer which content is presented.                        |
| Capabilities/build command list | Both local windows may invoke telemetry and listen/unlisten. Neither has frontend event emission or native window-query permissions.                                                                                                                                                       | A new native command needs explicit allowlisting; no arbitrary emit/window permissions are proposed.               |
| Preferences                     | `nepteer.preferences.v1` carries validated theme/unit revisions, not telemetry.                                                                                                                                                                                                            | Sharing battery/ownership over BroadcastChannel would itself create a new protocol and couple unrelated ownership. |
| CI/scripts                      | Existing root standard suite, license inventories, normal/diagnostic verifiers; `macos-26-intel` preserved.                                                                                                                                                                                | Implementation must add only the exact ordinary branch filter and preserve all other workflow behavior.            |

The audit follows actual native dispatch, provider/admission/identity ownership, renderer effects and stale finalizers, native window visibility/exit, preferences and existing test/diagnostic boundaries. Predecessor contracts remain authoritative except the explicit visible-periodic and transport amendments. In particular C06 still requires distinct concurrent foreground reads: this milestone shares automatic work without changing that existing command behavior.

## 5. Focused architecture alternatives

| Alternative                               | Benefits                                                                                                                                                                  | Rejected trade-offs / decision                                                                                                                                                                                                                                                                |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A — independent renderer timers           | Local cleanup and renderer state are straightforward.                                                                                                                     | Separate webviews have independent module state. Both-visible timers duplicate reads; a per-window pending flag cannot enforce a process-wide automatic limit. Adding shared arbitration recreates B or C. Rejected.                                                                          |
| B — shared native scheduler               | One ownership point survives webview suspension; native session, visibility, provider selection and shutdown are directly available; one result can serve both consumers. | Needs explicit renderer interest and result transport. **Selected; section 6 approval received.** Smallest reliable ownership model after including lifecycle correctness.                                                                                                                    |
| C — one eligible renderer owns scheduling | Could reuse renderer promises and fake timers.                                                                                                                            | QAM-only operation, minimized/suspended Dashboard, destruction and handoff require election, leases and cross-window delivery. Native arbitration is still needed to retain actual automatic ownership after owner disappearance. BroadcastChannel adds an equivalent new protocol. Rejected. |

Reusing `provider-changed` to mean automatic completion would trigger extra reads, not deliver one acquisition. Reusing QAM visibility events for snapshots changes their public meaning and cannot express Dashboard section interest. Extending `get_telemetry` with hidden registration operations also changes its public contract. None avoids the explicit approval requirement.

## 6. Explicitly approved transport and permission amendment

The user explicitly approved the selected native architecture and exactly **one new command, one targeted result event, one command permission granted only to main/QAM and separate typed transport bindings**, with no other public/security/dependency expansion. This supersedes the initial approval-pending draft. The implemented surface is:

- Command `telemetry_refresh_interest`: report a bounded renderer-lifetime token, checked local revision, whether battery content is presented, and whether a foreground request is pending. The caller label determines Dashboard versus QAM; no arbitrary destination/window label is accepted. QAM supplies its observed visibility epoch, which native code validates against current native status. The command uses native caller identity and runs visibility inspection off the native event loop. `open` allocates a bounded-counter, caller-prefixed lease without activating interest; `update` activates/revises interest; `withdraw` tombstones it. Acknowledgement returns the lease and sampled native visibility for Dashboard restoration. An optional `acknowledged_cycle` acknowledges the one pending result; it cannot choose work, a provider or a destination. It never returns cached battery data. Stale QAM epochs may be recorded but are ineligible against native epoch validation at admission/publication.
- Event `telemetry-refresh`: targeted separately to current eligible recipients, carrying that recipient's token/revision, native provider generation, automatic cycle identity, QAM epoch when applicable, and either the unchanged `Snapshot` or a fixed sanitized failure. Generation/cycle counters use a lossless wire encoding rather than lossy JavaScript u64 numbers. No native errors or panic payloads are included.
- One generated command permission, `allow-telemetry-refresh-interest`, added only to existing `main` and `quick-access` capabilities. Keep existing event listen/unlisten permissions; grant no emit, arbitrary window management, HID or hardware permissions.
- Add narrowly scoped transport types in a separate generated binding artifact, with drift tests. Preserve every existing declaration and byte of `src/lib/bindings.ts`, including `Snapshot`, `Status` and existing command return values. Existing `get_telemetry` arguments/return contract stay unchanged.

This is a material IPC/event/permission expansion despite retaining Snapshot, and is covered by the explicit follow-up approval. No dependency, lockfile, manifest, installer, version or diagnostic authorization change is requested. The separate generated file is `apps/desktop/src/lib/automatic-bindings.ts`; its drift check is also included in the existing `pnpm bindings:check` test. Its explicit ignored exporter is separate from the unchanged telemetry exporter. `.prettierignore` adds only that generated path. Additional command/event/permission or material semantic expansion still requires separate approval.

## 7. Scheduler ownership and cadence

One application-managed `Arc<Automatic>` coordinates the existing process-wide `Arc<Session>`. On Windows, one named standard-library scheduler thread waits on a condition variable or its single deadline; it uses the existing Tauri executor solely for the admitted power read. The thread has no positive periodic wake deadline when inactive. Native window changes, interest/ack updates, foreground completions and closure wake reconciliation. A change counter prevents missed condition-variable notifications. Scheduler-thread spawn failure closes automatic interest and reports the fixed unavailable message; manual telemetry continues independently. Private native scheduler state belongs to this application lifecycle. Use one named `AUTOMATIC_REFRESH_INTERVAL` of five seconds, an injected monotonic clock/timer boundary for tests, one future deadline and one actual automatic-operation owner. No per-renderer acquisition timer, polling thread pool or telemetry history.

When the first eligible consumer appears, preserve its immediate existing/lifecycle acquisition. After foreground completion, schedule one opportunity five seconds later if eligibility remains. A new eligible consumer still makes its required immediate foreground read. An existing pending Dashboard read serves re-entry rather than creating a duplicate read. Completed live Auto Dashboard entry or native/document visibility restoration acquires immediately. Explicit Mock entry retains existing deterministic behavior. Distinct Dashboard/QAM foreground calls retain C06’s independent-read semantics; the unchanged command has no acquisition-kind argument, so it does not merge an earlier manual/lifecycle read. An earlier automatic result never satisfies a later foreground trigger. Native foreground guards cancel a near deadline; overlapping eligible automatic opportunities are always one shared operation.

An automatic completion schedules the next opportunity five seconds after actual completion, including failure, if still eligible. A skipped admission schedules the next ordinary opportunity five seconds later, without an immediate retry queue. A foreground request cancels the pending deadline; once foreground interest completes, establish the next deadline. A deadline never submits while foreground requests are pending.

If an automatic read remains blocked, retain its sole process-wide automatic owner and no deadline/backlog. No later tick, new consumer or provider cycle can create another automatic operation until actual completion. Immediate/manual reads may still use the remaining native slot. Last-consumer disappearance removes the deadline and delivery interest, but does not free either automatic ownership or native permits early.

Delayed timers after sleep/resume permit at most one opportunity, never replay elapsed intervals. Native eligibility is rechecked before admission and delivery. The renderer listens to existing native resize/focus events plus document visibility, with native visibility acknowledgement determining restoration; focus is a notification opportunity, not an eligibility requirement. Restoration uses its immediate lifecycle read and resets the deadline; optional identity completion never changes scheduling.

## 8. Visibility and eligibility

Dashboard requires current renderer interest for the Dashboard battery section, a live existing native window, native visible and not minimized, live Windows selection, and open session. Keyboard focus is irrelevant. Native visibility queries fail closed. Renderer document visibility can remove interest but cannot establish native visibility by itself.

QAM requires live renderer interest, native visible status and the same current visibility epoch, live Windows selection and open session. Native hide/destruction removes interest immediately. Dashboard section exit removes Dashboard interest; both inactive means no periodic acquisition. Mock and non-Windows Auto retain immediate/manual semantics without any automatic native read or mock timestamp churn.

Listener installation precedes registration. Renderer unmount unregisters and invalidates its local token/revision; native window destruction/navigation clears registration independently. Remount replaces the single registration for its native webview instance. No accumulating renderer registry. Tests must address delayed registration/removal and window recreation; implementation must not rely solely on an asynchronous unmount command to close native publication.

## 9. Shared acquisition and freshness rules

Capture native selection/generation and the current eligible recipient records at automatic admission. A newly opened/reopened consumer is not eligible for work that predates its opening; it gets its immediate read. Each actual shared acquisition has one assembly timestamp; recipients receive that original timestamp unchanged.

Before publication, revalidate session closure, provider generation, native visibility, QAM epoch and recipient revision. Each renderer also checks alive/token/revision, local foreground sequence and automatic cycle ordering before accepting. Manual/provider/hide actions advance local ordering synchronously, before asynchronous IPC; delayed events cannot overwrite a newer foreground request. Superseded success and failure are both discarded. No wall-clock ordering.

Publication is valid at its native linearization point. As in Step 6C.1, cross-window event delivery is asynchronous; this does not promise instantaneous erasure of a previously accepted result at a provider change. A provider notification invalidates old renderer interest before replacement acquisition. Native generation prevents publication of old work after selection changes.

Only one in-flight automatic result and two recipient records are retained transiently. Do not retain a completed native battery cache/history. Each slot retains at most one unacknowledged cycle number, never its snapshot. That recipient is excluded from subsequent automatic acquisitions until acknowledgement or a legitimate new interest revision. Delivery failure/dropped events therefore cannot accumulate a result backlog or trigger replay/retry; manual/lifecycle action can restore interest. Acknowledgement preserves the original completion deadline when timely; after a stalled period, re-eligibility establishes one future deadline without catch-up. Renderer interest updates have one outstanding update promise and one latest desired state, not a FIFO. Older failure/finalizer responses cannot disable a newer lifecycle. Renderers retain only their currently displayed accepted snapshot.

## 10. Automatic/manual interaction

Quiet automatic work has separate internal state from manual busy. It does not disable or remove Refresh, announce loading, clear the existing snapshot, remount controls or unlock a pending manual request.

Manual activation supersedes automatic delivery to that consumer and starts the existing fresh foreground acquisition immediately, subject to the existing two-slot admission. It never coalesces with an automatic acquisition started before the manual action. This deliberately allows an older automatic read and a newer manual read to occupy both slots; it avoids making manual refresh wait indefinitely behind automatic work. A timer near a manual action is suppressed by foreground interest before admission where already observed; if already admitted, the automatic read keeps ownership and its obsolete delivery is fenced.

No application-level request wait queue is added. Existing per-consumer synchronous duplicate guards remain. Ordinary busy failure remains exactly `Telemetry is busy; try refreshing.` An automatic busy admission is a skipped opportunity, not a completed read failure or fresh timestamp.

## 11. Native admission and WMI isolation

Preserve two submitted/running power tasks, zero admission waiters, one session identity attempt/thread, zero identity wait/queue/replacement, one successful identity entry and 1024 UTF-8 bytes per retained field. Add one actual automatic operation maximum and zero automatic backlog. The automatic owner outlives renderer interest and provider changes until its submitted native operation completes/unwinds. Foreground caller guards track foreground interest, while actual power permits still belong to their submitted jobs if callers disappear.

Use existing `Session` selection/read and coordinator admission. No second Windows provider or new acquisition API. Preserve local two-field WMI query, normalization, terminal empty/failure and nonblocking observation. Identity completion can enrich a later legitimate battery acquisition but cannot schedule or emit a snapshot itself.

## 12. Presentation and failure behavior

While periodic work is pending, retain the existing display and timestamp without repeated loading announcements. On completed acquisition failure, retain prior display only with a concise visible **Previous reading — automatic refresh failed** status; preserve its original source and retrieval time. A later accepted success clears that status.

An accepted Windows snapshot with Unknown, NoBattery or Error replaces the old available percentage using its actual new status and timestamp. Do not substitute an old valid percentage. Windows failures never select Mock. A skipped admission does not become a new snapshot or failure timestamp. Minimal current copy should describe visible automatic refresh rather than manual-only behavior.

## 13. Provider and lifecycle fences

Retain checked private provider generation, same-provider stability, exhaustion fail-closed and existing renderer sequence/cleanup guards. Windows→Mock removes deadlines and delivery interest; actual Windows tasks retain ownership. Mock→Auto preserves immediate acquisition, existing occupied slots and the original identity state. A blocked old automatic task still counts toward the one automatic limit after this round trip.

## 14. Dashboard, QAM and controller compatibility

Keep layout, source/provider options, main-only selection, preferences, navigation order, actual DOM focus, desktop-only/pass-through and press-edge-only behavior. No automatic callback invokes `opened`, focuses a control, collapses a section or modifies manual finalizer ownership. Genuine opening still initializes Close once.

Slow Refresh stays exact-true and manual-only. Its foreground pending interest suppresses automatic scheduling/delivery to the affected consumer until the diagnostic/manual lifecycle completes. Automatic completion cannot clear diagnostic busy state. Normal builds continue excluding both control and delay module; both existing output verifiers remain required, followed by normal rebuild.

## 15. Shutdown and cleanup

Shutdown closes scheduler deadlines, new automatic admission and result publication before existing controller/shortcut cleanup, and closes the existing coordinator. Remove scheduler/listener interest on native destruction and renderer teardown. Cancelled scheduling means no future opportunity; invalidated interest means no delivery; neither means actual native work stopped.

Do not join blocked identity, force thread termination or claim native cancellation/bounded total shutdown. Outstanding power work may still affect runtime shutdown. Shutdown tests must release and drain controlled blocked work.

## 16. State and sequence diagrams

```mermaid
stateDiagram-v2
    [*] --> Inactive
    Inactive --> Foreground: eligible entry / immediate read
    Foreground --> Waiting: foreground complete and eligible
    Waiting --> Automatic: five seconds / admission succeeds
    Waiting --> Waiting: admission busy / next ordinary deadline
    Automatic --> Waiting: actual completion and eligible
    Waiting --> Foreground: manual or lifecycle trigger
    Automatic --> Automatic: interest lost / actual work still owns slot
    Waiting --> Inactive: no eligible consumers
    Foreground --> Inactive: no eligible consumers
    Automatic --> Inactive: actual completion without consumers
    Inactive --> Closed: shutdown
    Waiting --> Closed: shutdown
    Foreground --> Closed: shutdown
    Automatic --> Closed: shutdown; actual work may continue
```

```mermaid
sequenceDiagram
    participant D as Dashboard
    participant S as Native scheduler/session
    participant P as Existing power task
    participant Q as QAM
    D->>S: interest + immediate foreground read
    Q->>S: current epoch interest + immediate read
    Note over S: after foreground completion: one five-second deadline
    S->>P: reserve automatic owner + existing power permit
    D->>S: manual starts; advance recipient revision
    D->>S: fresh foreground read (remaining slot)
    P-->>S: automatic result
    S-->>Q: same acquisition timestamp, valid epoch/revision
    Note over D,S: obsolete Dashboard automatic delivery discarded
    Note over S: release automatic owner only after actual completion
```

## 17. R01 onward deterministic acceptance evidence

Test aliases resolve to these actual files. N is [native scheduler tests](../../apps/desktop/src-tauri/src/telemetry/automatic/tests.rs), A is [automatic renderer transport tests](../../apps/desktop/src/lib/automatic-telemetry.test.ts), D is [Dashboard tests](../../apps/desktop/src/App.test.tsx), Q is [QAM tests](../../apps/desktop/src/components/quick-access/QuickAccess.test.tsx), and C is the unchanged [coordinator regression tests](../../apps/desktop/src-tauri/src/telemetry/coordinator/tests.rs). N uses the production `begin`/`finish`/interest methods with explicitly advanced monotonic instants, actual `Session::read`, real submitted fake-power tasks, channels and release/drain guards. IPC cases use the actual mock-runtime command/ACL and native targeted event transport. D/Q exercise the actual hook and components; A controls transport promises/listeners. None executes real WMI or battery hardware.

Native test-name keys (exact function names):

| Key | Test                                                                                  |
| --- | ------------------------------------------------------------------------------------- |
| N1  | `r01_r07_shared_real_acquisition_cadence_percentage_charge_and_timestamp`             |
| N2  | `r06_r10_native_visibility_epochs_and_inactive_consumers_override_interest`           |
| N3  | `r11_r12_r15_r17_r31_r35_actual_pending_task_retains_ownership_and_no_replacement`    |
| N4  | `r13_r14_r18_manual_priority_fences_automatic_without_unlocking_manual`               |
| N5  | `r16_r19_r29_r31_provider_epoch_destruction_and_close_fence_delivery`                 |
| N6  | `r20_r22_r30_r33_failure_recovery_large_gap_and_bounded_delivery`                     |
| N7  | `r32_mock_and_non_windows_auto_never_schedule_power`                                  |
| N8  | `r36_r37_interest_authority_idempotence_remount_and_delayed_messages`                 |
| N9  | `r36_actual_ipc_rejects_other_remote_cross_window_and_qam_provider_selection`         |
| N10 | `r05_r36_actual_targeted_event_transport_reaches_only_the_named_webview`              |
| N11 | `r23_r24_one_identity_attempt_late_completion_only_enriches_later_actual_acquisition` |
| N12 | `r15_skipped_admission_is_not_a_failure_result_or_immediate_retry`                    |
| N13 | `r29_r31_actual_destroy_and_exit_handlers_close_interest_and_scheduling`              |

D/Q/A test names start with their listed R identifiers; the following table records each scenario’s state, injection and observed outcome. **PASS means synthetic execution**, never physical acceptance. Common bounds in every row: power P≤2, identity attempts/concurrency≤1, automatic owner A≤1, automatic backlog=0, per-recipient unacknowledged events≤1. Native visibility and elapsed instants are injected; actual Windows minimize/sleep behavior remains a physical/platform limitation.

| ID  | Test name/file mapping                                                                                                    | Initial state; injected event/time                             | Expected and actual operations / scheduling / renderer-native state                                                            | Result and specific invariant / limitation                   |
| --- | ------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------ |
| R01 | N1; D initial render                                                                                                      | Visible Windows; startup                                       | One foreground power read; 50%; later deadline only                                                                            | PASS; actual session, fake power                             |
| R02 | N1                                                                                                                        | Complete initial read; advance 4s then 5s                      | Zero then one automatic read; one next completion deadline                                                                     | PASS; no latency SLA                                         |
| R03 | N1; D `R02 R03 R04 R20 R22 R25 R26 R33 Dashboard quiet updates retain controls focus and truthful time`                   | Power 50→51; UI 78→79                                          | One cycle supplies changed percentage                                                                                          | PASS; no physical change claim                               |
| R04 | N1; same D test                                                                                                           | Unknown charge→charging                                        | One cycle updates independent charge state                                                                                     | PASS; conversion unchanged                                   |
| R05 | N1, N10                                                                                                                   | Two eligible recipients at deadline                            | One automatic power read, two equal snapshots/timestamps; targeted transport                                                   | PASS; no duplicate automatic reads                           |
| R06 | N2                                                                                                                        | Main visible, QAM hidden                                       | One result to main only                                                                                                        | PASS; no keyboard-focus requirement                          |
| R07 | N2                                                                                                                        | Main inactive; new QAM epoch eligible                          | One result to QAM only                                                                                                         | PASS; stale epoch excluded                                   |
| R08 | N2; D `R08 R13 R16 R18 Dashboard manual and provider actions synchronously supersede automatic delivery`                  | Both inactive / Dashboard section exit                         | Zero periodic reads; deadline removed                                                                                          | PASS; mounted webview insufficient                           |
| R09 | N2; A `R09 native visibility acknowledgement controls restore; hidden document rejects delivery`                          | Native hidden/minimized→visible; acknowledge                   | No hidden read; restoration callback immediate; one next deadline                                                              | PASS; native state injected, actual Windows minimize pending |
| R10 | N2; Q `R10 R19 R27 QAM hide reopen and newer manual work reject old automatic events`                                     | Hide epoch2/reopen epoch3                                      | Immediate genuine-open read; old interest/event ineligible                                                                     | PASS; existing opening focus retained                        |
| R11 | N3                                                                                                                        | Hold actual admitted power through +100s/+200s                 | A remains1; zero extra automatic submissions/deadlines                                                                         | PASS; held task released/drained                             |
| R12 | N3, N6                                                                                                                    | Delayed completion / explicit large clock advance              | No missed-tick queue; one future opportunity only                                                                              | PASS; no native cancellation                                 |
| R13 | N4; D R08…                                                                                                                | Manual at/near pending automatic cycle                         | Foreground suppresses deadline; old automatic cannot overwrite                                                                 | PASS; immediate calls retain existing contract               |
| R14 | N3, N4; A `R27 R28 manual pending blocks automatic events and completion cannot unlock manual`                            | Automatic pending; manual activation                           | Manual uses remaining slot; manual guard unchanged by automatic completion                                                     | PASS; busy only at real saturation                           |
| R15 | N3, N12                                                                                                                   | Two actual tasks held; third/admission-busy opportunity        | Third rejected; no queued task/result; one later ordinary deadline                                                             | PASS; exact existing busy error, Mock bypass                 |
| R16 | N5, N9; D R08…; A `R16 R18 R19 R33 stale automatic event fences use lease revision epoch cycle and generation`            | Auto outstanding→Mock                                          | Native generation rejects delivery; local revision rejects delayed event                                                       | PASS; Windows never contaminates Mock                        |
| R17 | N3                                                                                                                        | Mock→Auto with old actual work held                            | No replacement auto; two occupied slots still busy                                                                             | PASS; identity not reset                                     |
| R18 | N4; D R08…; A R16…                                                                                                        | New manual result precedes old automatic completion            | Manual native counter and renderer revision discard old event                                                                  | PASS; timestamps do not order requests                       |
| R19 | N5; Q R10…; A R16…                                                                                                        | Hide/reopen before old event                                   | Old epoch/lease/revision rejected                                                                                              | PASS; no re-registration acceptance of old event             |
| R20 | N6; D R02…; Q `R25 R26 R33 QAM quiet completion preserves expanded section voluntary focus and control identity`          | Success then completed failure                                 | Prior value/time retained with previous-reading text; no fresh timestamp                                                       | PASS; skip differs from failure                              |
| R21 | A `R20 R21 R22 explicit unavailable replaces availability; failure retains previous timestamp; recovery`; D/Q quiet tests | Accept Unknown/NoBattery/Error snapshot                        | Null percent/status replaces previous availability with actual snapshot time                                                   | PASS; no stale percent substitution                          |
| R22 | N6; A R20…; D/Q quiet tests                                                                                               | Later eligible success after failure                           | One later read; accepted snapshot replaces prior display/error                                                                 | PASS; no fallback or queued retry                            |
| R23 | N11; C C03/C04/C18                                                                                                        | Identity held across multiple actual cycles                    | Exactly one identity attempt, battery continues                                                                                | PASS; zero identity wait/replacement                         |
| R24 | N11                                                                                                                       | Release existing identity after second cycle                   | No new deadline/event; third legitimate read includes normalized metadata                                                      | PASS; old delivered snapshots immutable                      |
| R25 | D R02…; Q R25…; A `R25 R29 R36 listener readiness precedes native registration; no renderer acquisition timers`           | Quiet periodic completion                                      | Same DOM control identities; no loading replacement; no renderer timers                                                        | PASS; browser DOM evidence                                   |
| R26 | D R02…; Q R25…                                                                                                            | Voluntary Refresh/Light focus during completion                | Focus and expanded Settings retained                                                                                           | PASS; native WebView2 acceptance pending                     |
| R27 | Existing Q manual/controller suites; Q R10…; A R27…                                                                       | Busy manual + keyboard/controller activation                   | Duplicate guard retained; busy stays keyboard-focusable/controller-ineligible                                                  | PASS; all predecessor assertions retained                    |
| R28 | Q `R28 automatic event cannot unlock diagnostic Slow Refresh or activate its delay`; A R27…                               | Exact-true manual delay; old event                             | Automatic cannot unlock busy; manual delay completes on explicit fake advance                                                  | PASS; normal/enabled/normal output separately verified       |
| R29 | N5, N13; A `R29 listener resolves after destruction and is removed without registration`                                  | Native destroy / listener resolves after disposal              | Native tombstone; listener removed; no registration or delivery                                                                | PASS; actual native handler exercised                        |
| R30 | N6; A R25…                                                                                                                | Advance to +1000s / stalled acknowledgement                    | Zero catch-up; no repeated delivery; one new deadline after eligibility                                                        | PASS; simulated sleep gap, not real OS sleep                 |
| R31 | N3, N13; C C19/C29                                                                                                        | Close with scheduled/held actual work                          | Deadline/admissions/publication closed; released tasks drained                                                                 | PASS; actual exit path, no bounded shutdown claim            |
| R32 | N7                                                                                                                        | Explicit Mock / non-Windows Auto                               | Zero automatic power reads; no periodic mock churn                                                                             | PASS; deterministic mock semantics unchanged                 |
| R33 | N1, N6; D R02…; A R16…                                                                                                    | Shared read/failure/backward or old event                      | Original timestamp retained/shared; source never relabelled                                                                    | PASS; retrieval time, not measurement time                   |
| R34 | N1; C C21                                                                                                                 | Actual fake-Windows snapshot                                   | CPU/GPU/fan null, unsupported/control capabilities false                                                                       | PASS; no extra sensors                                       |
| R35 | N3; complete C01–C29 suite                                                                                                | Abandonment/provider/shutdown/admission races                  | Existing generation and actual permit ownership retained                                                                       | PASS; no weakened coordinator assertions                     |
| R36 | N8/N9/N10; A listener/registration-failure cases                                                                          | Unauthorized/remote/cross-window/extra input; target main only | Rejection; no arbitrary target/provider; only intended window event; no retry loop on setup failure                            | PASS; actual IPC/ACL/targeted transport                      |
| R37 | N8; A delayed-open/obsolete-update/rapid-interest tests                                                                   | Remount; delayed activation/withdrawal; 20 rapid updates       | Older leases/revisions rejected; one pending update plus latest desired state; at most one unacknowledged result per recipient | PASS; no FIFO/history/replacement                            |

## 18. Existing C01–C29 regression status

The complete existing coordinator, native IPC, conversion and renderer suites pass. No coordinator assertion was modified. The final parallel suite exposed an existing test-harness completion-channel race in C06/C08: its injected submit adapter reports Mock completion as well as Windows completion, so two final receives could include Mock while one Windows task still held its permit. The harness now consumes the known Mock signal while both Windows jobs are still gated, then drains both actual Windows completions. This strengthens deterministic synchronization without weakening the final zero-permit assertion or changing production ownership. All 29 acceptance mappings in the unchanged Step 6C.1 record remain represented by those tests. Existing concurrent foreground reads stay independent (C06); only automatic acquisition is shared. The existing Dashboard busy/provider test now returns the same busy error on each extra eligible section-entry read, rather than supplying an undefined/default Mock response. Its stale-success/failure/finalizer assertions remain intact. Section entry is the directly superseding Step 6C.2 behavior; pending Dashboard re-entry coalesces with its existing foreground request, and Mock entry keeps its prior behavior.

## 19. Safety and changed-file scope

Production changes are limited to `telemetry/automatic.rs`, managed command/setup/exit integration in `lib.rs`, telemetry exports/drift assertion and private generation/publication accessors, native window lifecycle notifications in `quick_access.rs`, Dashboard/QAM telemetry state and the private `automatic-telemetry.ts` hook/controller. Added native/transport/renderer tests exercise these actual boundaries. New separate transport bindings and one autogenerated command permission accompany the approved capability grants. Existing generated telemetry bindings remain byte-identical.

The sole ordinary CI change adds `feat/automatic-battery-refresh`. `macos-26-intel`, job matrix/concurrency/cancellation/triggers/permissions/validation/packaging and manual diagnostic refs remain unchanged. The generated transport path alone is added to `.prettierignore`.

Battery conversion and entire Windows acquisition file, Mock implementation, dependencies/lockfiles/package scripts, existing DTO declarations, controller/HID/preferences, CSP/application configuration/manifests, installer identity/privileges, version v0.5.0-alpha.2, manual diagnostic workflow and historical research/screenshots remain unchanged. No WMI/hardware execution, monitoring application, service, driver, helper, write, sensor research or physical test.

## 20. Known limitations

Five seconds is a scheduling policy, not a measured native latency or deadline. GetSystemPowerStatus/IPC may remain pending; a blocked automatic read suppresses subsequent automatic acquisition until actual completion. Manual reads still face the two-slot limit. Any outstanding foreground request or diagnostic pending interest suppresses automatic admission across both consumers; a blocked foreground operation can therefore defer periodic acquisition even with a remaining power slot. This preserves foreground priority without queuing automatic work. Display continuity is frontend state, never fresh native cached data. Visibility bounds and cardinality require synthetic evidence; routine physical observations cannot prove them. Synthetic protocol validation is distinct from actual Windows native visibility/sleep and WebView2 behavior, which remain pending physical acceptance.

## 21. Local and native CI validation

Local macOS checks: standard formatting/typecheck/lint/frontend/bindings/Rust check/test/Clippy passed during implementation. Existing bindings and separate transport drift both pass. Both parsed license inventories remain 10 JavaScript license groups / 459 Rust packages. Existing standalone HWiNFO format/check/Clippy and six synthetic CLI tests passed, without mapping/hardware execution. Disabled and exact-true QAM output verifiers passed; normal false output was rebuilt and exclusion verified again.

Final local counts: **179 frontend tests across eight files** (Dashboard 20, QAM 69, automatic transport 11) and **109 Rust application tests passed**, with two intentionally ignored explicit exporters (existing telemetry and new separate transport); binary/doc targets passed. C01–C29 remain covered. Explicit AGENTS formatting, changed Markdown formatting, `git diff --check`, 109 local documentation paths/anchors/images, all three historical screenshot SHA-256 values and the exact 28-file changed/protected-input scope check passed. All other baseline tracked inputs remain byte-identical. No required local check remains failed or blocked. Native branch CI is recorded after push; no physical acceptance is claimed. Final exact commit/CI/artifact evidence belongs in delivery and PR to avoid a self-referential commit field.

Implementation review corrected strict empty-object deserialization, off-event-loop visibility inspection, lost condition-variable wakes, bounded event acknowledgements, serialized interest updates and obsolete-update failure handling. Tests wait on explicit promise/channel boundaries; no arbitrary sleeps or physical acquisition.

## 22. Future physical acceptance checklist

**Pending separate authorization; do not execute or request now.** On a reviewed normal Windows artifact, later check startup/LIVE WINDOWS; visible Dashboard during charging; automatic changed whole percentage when Windows reports one; safe charger connect/disconnect charge-state changes; visible QAM; both windows; no loading flash; usable manual Refresh/provider switching; deterministic explicit Mock; QAM hide/reopen; voluntary focus preserved; theme/unit/controller regression; live unsupported CPU/GPU/fan; absent Slow Refresh; ordinary exit.

Whole percentages may remain unchanged for several cycles. Observe truthful retrieval/status and actual Windows changes rather than a fixed five-second increase requirement. Use synthetic evidence for hidden suspension/duplicate-read cardinality. No monitoring tools, WMI fault injection, service/driver modifications or hardware stress.

## 23. Exactly one recommended next action

**Review the Step 6C.2 implementation and CI evidence before authorizing Windows hardware acceptance.** No automatic merge, hardware execution or new milestone.
