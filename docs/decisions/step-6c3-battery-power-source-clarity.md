# Step 6C.3 — Battery power source and charge-state clarity

## 1. Executive summary

Implement authorized Alternative B: expose existing Windows external power information independently of battery charge state. A 95% reading can now say **Plugged in · Charging state unknown**. No charging policy, new acquisition, control or sensor is inferred. Dashboard and QAM use the same small formatter. Existing manual and automatic paths deliver the expanded Snapshot as one unit.

## 2. Verified baseline provenance

On 2026-12-03, inspected a clean `feat/automatic-battery-refresh` worktree at reviewed commit `63772b0d233a6709ddac87033555e9e7d40aeb32`. Read root AGENTS.md; repository discovery found no nested instructions. Fetched origin. The connected GitHub API confirmed [PR #23](https://github.com/weiliang79/nepteer/pull/23) closed and merged at **`feb99f43560a4047d729344f999e442a5d59a33f`**, exactly `origin/main`. There were no intervening main commits.

`git diff 63772b0d233a6709ddac87033555e9e7d40aeb32 feb99f43560a4047d729344f999e442a5d59a33f` was empty. Both trees are `fbe76745b0fa8b25f5828c285a6206e823196ecf`. Actual main **push** [Desktop CI 47086266309](https://github.com/weiliang79/nepteer/actions/runs/47086266309) completed successfully. Verified all three jobs: Windows validation/NSIS packaging/application manifest; macOS Intel validation/app bundle; blocked HWiNFO synthetic/build/manifest. Normal diagnostic exclusion and both license inventories succeeded.

Only then created `feat/battery-power-source` from verified `origin/main`. Branch creation needed filesystem escalation for `.git/index.lock`; no reset or unrelated overwrite. Feature CI is separate from this baseline evidence. Final SHA, exact final branch CI and Windows artifact belong in delivery evidence to avoid a self-referential commit hash. No PR creation, automatic merge or physical execution.

## 3. User-reported Step 6C.2 hardware motivation

The user reports Steam Deck LCD / Windows 11 acceptance at **`63772b0d233a6709ddac87033555e9e7d40aeb32`**: W01–W14 **14 passed, 0 failed, 0 not observed**, using the [normal Windows artifact](https://github.com/weiliang79/nepteer/actions/runs/47067204744/artifacts/15703909906). These are user observations, not agent-executed testing. The PR records them; the merged repository summaries still described pending acceptance, so current summaries now supersede that language without rewriting historical decisions or matrices.

The user observed 95% with Unknown charge state while connected to a charger. This conforms to conservative conversion and does not establish an automatic refresh failure. Actual ACLineStatus and BatteryFlag bytes were not captured. No charging threshold, firmware behavior or protection policy is verified.

Final feature [CI 47067204744](https://github.com/weiliang79/nepteer/actions/runs/47067204744), **attempt 2**, passed on that same reviewed commit following a hosted Windows runner communication interruption during packaging. No source or CI policy change was required for the rerun; its precise infrastructure/resource root cause remains unverified. This predecessor feature evidence is not post-merge main evidence or Step 6C.3 evidence.

## 4. Existing acquisition audit

Reviewed README, architecture, development, handoff, safety, Windows testing and licenses; complete Step 6C/6C.1/6C.2 decisions including the focused correction and R39–R45 mapping; telemetry DTO/provider/conversion/coordinator/scheduler, actual IPC setup, both bindings, frontend transport and renderer consumers/tests, package scripts, ordinary CI and output verifier.

[windows.rs](../../apps/desktop/src-tauri/src/telemetry/windows.rs) already has `PowerReading { ac: u8, flags: u8, percent: u8 }`. Its existing successful `GetSystemPowerStatus` read captures `status.ACLineStatus`, `status.BatteryFlag`, `status.BatteryLifePercent`. Failure captures the numeric `GetLastError` immediately. There is exactly one native power call per actual Windows Snapshot acquisition, unchanged. No second read or notification registration.

The only production Snapshot constructors are Windows `snapshot_with_identity` and `MockProvider::snapshot`; both set the required field. Coordinator/scheduler tests construct snapshots through those providers. Typed frontend root fixtures occur in Dashboard, QAM, automatic-consumer and IPC-wrapper tests. Derived fixtures spread a complete Snapshot. No optional field, missing-field default, unsafe cast or `any` masks schema drift.

## 5. Official Microsoft API semantics

Reviewed on 2026-12-03:

- [SYSTEM_POWER_STATUS](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-system_power_status): ACLineStatus 0 means offline, 1 online, 255 unknown. Other byte values are undocumented and map conservatively to Unknown. The charging flag is a separate BatteryFlag bit, and battery percentage has its own validation/sentinel contract.
- [GetSystemPowerStatus](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getsystempowerstatus): nonzero return means success; zero means failure, with extended error available from GetLastError. Output is used only after success. The documentation supplies no native response deadline or physical measurement timestamp.

External power online establishes neither active battery charging nor a charge-management explanation. Unknown external power does not establish whether a charger is physically connected.

## 6. Focused alternatives

| Alternative                                      | Assessment                                                                                                                                  | Decision                      |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------- |
| A: extend ChargeState with PluggedIn/NotCharging | Conflates connection and battery operation, loses independent observations, changes existing enum consumers and risks unsupported inference | Reject                        |
| B: independent PowerSource                       | Minimal additive Snapshot expansion; reuses acquired evidence; preserves charge meanings; both existing transports naturally carry it       | Select, explicitly authorized |
| C: frontend-only relabeling                      | Cannot distinguish known online from unknown power without native evidence; could imply a charger was detected                              | Reject                        |

## 7. Independent architecture

One pure `power_source(u8)` mapping is used by existing Windows Snapshot assembly before unchanged battery conversion. It reads the existing result by reference. Power failure supplies Unknown; identity cannot change it. No power value is inferred from charge, percentage, status or identity. Renderers accept the complete Snapshot through existing request/event fences.

## 8. Explicit additive public contract

The user authorized exactly `PowerSource { Offline, Online, Unknown }`, derived `Debug, Clone, Copy, Serialize, TS, PartialEq`, with snake_case enum serialization, plus required `Snapshot.power_source: PowerSource`. Existing camelCase Snapshot serialization yields **`powerSource`**. Raw bytes never cross IPC. All prior fields, names, types, nullability and meanings remain intact.

No ChargeState variant, command, event, permission, capability, dependency or raw diagnostic field is added. `get_telemetry` arguments/invocation behavior remain unchanged. This required field changes the complete schema: strict external consumers and exact older fixtures may require updates. Packaged backend/frontend must ship together. Universal backward compatibility is not claimed.

## 9. Complete external power mapping

| Existing ACLineStatus byte           | PowerSource / wire  |
| ------------------------------------ | ------------------- |
| 0                                    | Offline / `offline` |
| 1                                    | Online / `online`   |
| 2–254                                | Unknown / `unknown` |
| 255                                  | Unknown / `unknown` |
| Acquisition failure (no usable byte) | Unknown / `unknown` |

Unknown/reserved AC values introduce no new issue message. Existing sanitized issue precedence remains unchanged. No separate raw-value state machine or diagnostic storage.

## 10. Existing battery conversion preserved

`convert_power` is byte-identical to the baseline. Failure still yields Windows/Error/null percentage/Unknown charge and the existing sanitized numeric message. Non-255 no-battery flags retain precedence: NoBattery/null/Unknown charge, while independently known external power survives. Flag 255 remains a sentinel, not a no-battery bitmask. Unknown/unsupported flags preserve existing charge/issue behavior without erasing power source.

Percentage zero is valid; 255 unknown; 101–254 unavailable with the existing issue. Valid charging flags retain Charging even with unknown or offline external power. Otherwise applicable offline power retains Discharging; applicable online 100% retains the existing Full inference; online below 100% remains Unknown. Charging retains precedence over Full at 100%. BatteryStatus Available keeps its original meaning. No NotCharging, threshold, battery protection or manufacturer policy is invented.

Tests cover all flag and percentage bytes against a compact frozen predecessor contract for AC 0/1/2/254/255 (327,680 assemblies), plus all 256 AC bytes with independent valid Charging. All existing percent/status/charge/issues/source/unsupported sensor outputs are checked; the original conversion tests remain.

## 11. Mock semantics

Mock adds simulated Offline only. Existing fixed 78%, Discharging, 54°C CPU, unavailable GPU, 2800 RPM fan, false hardware controls and simulated metadata remain unchanged. It does not consult host power. Explicit Mock and non-Windows Auto still select Mock before Windows admission; there are no periodic Mock reads or new timestamp churn.

## 12. Dashboard and QAM presentation

The small [battery-presentation.ts](../../apps/desktop/src/lib/battery-presentation.ts) helper maps normal power labels to Plugged in / On battery / Power source unknown and charge labels to Charging / Discharging / Full / Charging state unknown. Both consumers append their existing source/read-only/percentage-unknown context. Existing source pills, percentage availability, capabilities, retrieval time and error/previous-reading UI remain.

Examples: 95% online/Unknown → **Plugged in · Charging state unknown**; unknown power/Charging → **Power source unknown · Charging**. Contradictory offline/Charging remains two independent observations, **External power disconnected · Charging**, rather than silently rewriting either value or asserting a causal unified charging mode.

NoBattery suppresses any charge label and says **No system battery · Plugged in**, **No system battery · External power disconnected**, or **No system battery · Power source unknown**. Other unavailable/error percentage states also use literal **External power disconnected** instead of On battery. Native Error says **Read failed · Power source unknown**. Unavailable percentage stays Unavailable, never false zero. Text conveys meaning without relying on color/icons. No layout, stylesheet, control or focus target is added.

## 13. Manual and automatic transport

Manual `get_telemetry` returns the expanded Snapshot through unchanged command dispatch and selection rules. The targeted `telemetry-refresh` event imports the same Snapshot type; its envelope stays `{ lease, revision, generation, cycle, epoch, snapshot, error }`. Existing lossless string counters, routing, null/error meanings and ordering remain intact. Actual mock-runtime IPC and native targeted-event serialization tests assert the new field.

There is no production change to `lib.rs`, coordinator, scheduler or automatic frontend transport. Their test files add propagation assertions and update the exact Snapshot key count from 11 to 12. This is a schema assertion change, not weakened predecessor behavior. Existing exporter/drift tests remain.

## 14. Freshness and stale results

Power source is accepted/replaced with battery and timestamp from the same Snapshot. Pending automatic work leaves the old display and retrieval time intact. Completed automatic failure retains the whole prior Snapshot only under **Previous reading — automatic refresh failed**, never as newly verified power. A later Unknown replaces previous online/offline honestly. No per-field merge or sticky power value.

Manual supersession, provider generations, renderer lease/revision/cycle, QAM epoch and cleanup fences continue rejecting obsolete success/failure. Old Windows online power cannot overwrite newer manual unknown power or simulated offline Mock. Controls, voluntary focus and expanded sections survive quiet updates; automatic callbacks never invoke the diagnostic delay.

## 15. Generated bindings and compatibility

Ran the actual `pnpm bindings` exporter; no handwritten generated declarations. Precise generated diff, excluding unchanged context:

```diff
 export type ChargeState = "charging" | "discharging" | "full" | "unknown";
+export type PowerSource = "offline" | "online" | "unknown";
```

Within the existing single-line Snapshot declaration:

```diff
-chargeState: ChargeState, batteryStatus: BatteryStatus,
+chargeState: ChargeState, powerSource: PowerSource, batteryStatus: BatteryStatus,
```

The remainder of `bindings.ts` is byte-identical after removing these two additions. `automatic-bindings.ts` is byte-identical in full: its existing Snapshot import carries the field. Its historical generated banner is preserved. Both intentionally ignored explicit exporters and binding drift tests remain. Existing command signatures and all other declarations are preserved. Required-field compatibility limits are stated in section 8.

## 16. Resources and lifecycle preservation

| Resource/policy                                         | Unchanged bound            |
| ------------------------------------------------------- | -------------------------- |
| Submitted/running Windows power tasks                   | 2                          |
| Power admission waiters                                 | 0                          |
| Session identity attempts/concurrent operations         | 1 / 1                      |
| Intentional identity wait / queue / replacement workers | 0 / 0 / 0                  |
| Successful identity cache entries                       | 1                          |
| Normalized retained identity field                      | 1024 UTF-8 bytes           |
| Native automatic schedulers                             | 1                          |
| Delay                                                   | 5 seconds after completion |
| Outstanding automatic operations / automatic backlog    | 1 / 0                      |
| Unacknowledged event per consumer                       | 1                          |

Identity query remains local Manufacturer/Model only; accepted optional model unavailability stays closed. No WMI retry or additional native call. Job-owned permits, checked generation, closure, native visibility/QAM epochs, foreground priority, handoff visibility revalidation and eligibility-aware pending priority are unchanged. R39–R45 retain the two reviewed corrections. Scheduling cancellation stops future scheduling/delivery interest; it neither cancels admitted native work nor bounds shutdown.

## 17. P01 onward acceptance evidence

**All rows below passed synthetic validation.** Tests exercise actual assembly, dispatch, event serialization or renderer components. Common boundary: no real battery/WMI/Steam Deck execution; native visibility and inputs are injected, React is jsdom rather than native WebView2. No row establishes a physical flag, latency deadline, cancellation or charging policy. Static scope/binding checks are identified separately. One test can cover several IDs.

Test keys resolve to exact names/files:

| Key   | File and test                                                                                                                                                                                                                                       |
| ----- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| W1    | [windows.rs](../../apps/desktop/src-tauri/src/telemetry/windows.rs) `power_source_tests::p01_p04_all_ac_bytes_map_in_actual_snapshot_assembly`                                                                                                      |
| W2    | Same file `power_source_tests::p05_p16_assembly_preserves_predecessor_battery_contract`                                                                                                                                                             |
| T1    | [telemetry.rs](../../apps/desktop/src-tauri/src/telemetry.rs) `mock_is_stable_explicit_and_capability_aware`, `p19_snapshot_serialization_is_required_and_additive`, `bindings_are_current`                                                         |
| C1    | [coordinator/tests.rs](../../apps/desktop/src-tauri/src/telemetry/coordinator/tests.rs) `c01_c06_c08_c11_c20_c27_mock_runtime_ipc_uses_real_dispatch_and_admission`                                                                                 |
| N1    | [automatic/tests.rs](../../apps/desktop/src-tauri/src/telemetry/automatic/tests.rs) `p22_p26_p32_expanded_snapshot_is_shared_with_unchanged_event_envelope`                                                                                         |
| N2    | Same file `r05_r36_actual_targeted_event_transport_reaches_only_the_named_webview`, `r32_mock_and_non_windows_auto_never_schedule_power`                                                                                                            |
| H1    | [battery-presentation.test.ts](../../apps/desktop/src/lib/battery-presentation.test.ts) `P23 P24 shared labels preserve independent power and charge observations`, `P25 absent battery and unavailable readings use literal external power labels` |
| D1    | [App.test.tsx](../../apps/desktop/src/App.test.tsx) `P23 P26 P27 P28 P29 Dashboard power source follows whole automatic snapshots and original time`                                                                                                |
| D2    | Same file `P30 P31 newer manual and Mock power source reject obsolete automatic data`                                                                                                                                                               |
| D3/Q3 | Dashboard / [QuickAccess.test.tsx](../../apps/desktop/src/components/quick-access/QuickAccess.test.tsx) table tests `P23 P24 P25 presentation %s / %s / %s`                                                                                         |
| Q1    | QAM test file `P24 P26 P28 P29 P33 QAM keeps independent power source with previous readings and focus`                                                                                                                                             |
| Q2    | Same file `P30 QAM newer manual power source rejects obsolete online automatic snapshot`                                                                                                                                                            |
| A1    | [automatic-telemetry.test.ts](../../apps/desktop/src/lib/automatic-telemetry.test.ts) existing R16/R18/R19/R33 stale fences, R20/R21/R22 unavailable/failure/recovery, R25/R29/R36 listener/no-timer tests                                          |

For every row, the unchanged predecessor behavior column is also part of the expected result. Actual PASS means the listed assertions/checks completed, subject to the common evidence boundary above.

| ID  | Test/check                                                                | Injected input/event                                                 | Expected result and unchanged predecessor behavior                                                  | Actual / specific limitation                   |
| --- | ------------------------------------------------------------------------- | -------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| P01 | W1                                                                        | AC 0, valid charging flag                                            | Offline; independently valid Charging survives                                                      | PASS; synthetic byte                           |
| P02 | W1                                                                        | AC 1                                                                 | Online; percent/charge unaffected                                                                   | PASS                                           |
| P03 | W1                                                                        | AC 255                                                               | Unknown; Charging survives                                                                          | PASS                                           |
| P04 | W1                                                                        | Every byte 2–254                                                     | Unknown, no new issue                                                                               | PASS; all 253 reserved bytes                   |
| P05 | W2; D3/Q3                                                                 | AC1/flags0/95                                                        | Online, Available95, Unknown charge; truthful labels                                                | PASS; no raw prior observation reproduced      |
| P06 | W2                                                                        | AC1/flags8/45                                                        | Online, Charging                                                                                    | PASS                                           |
| P07 | W2                                                                        | AC1/flags1/100                                                       | Online, existing Full                                                                               | PASS; inference, not hardware guarantee        |
| P08 | W2                                                                        | AC1/flags8/100                                                       | Charging retains precedence over Full                                                               | PASS                                           |
| P09 | W2                                                                        | AC0/valid noncharging flags                                          | Offline, existing Discharging                                                                       | PASS                                           |
| P10 | W1/W2                                                                     | AC255/flags8/70                                                      | Unknown power, Charging                                                                             | PASS; independent values                       |
| P11 | W2                                                                        | AC1/flags255 or16                                                    | Online; conservative charge and original issues retained                                            | PASS                                           |
| P12 | W2; H1; D3/Q3                                                             | AC1/flags128 or136; sentinel255 separately                           | NoBattery/null/Unknown charge with Online; 255 not no-battery                                       | PASS; no installed-battery implication         |
| P13 | W2; D3/Q3                                                                 | AC1/flags8/percent255                                                | Online, null percent/Unknown status, Charging                                                       | PASS; no false zero                            |
| P14 | W2                                                                        | AC1/percent101–254                                                   | Known power; null percent and exact invalid-percent issue                                           | PASS; all invalid percent bytes                |
| P15 | W2; existing zero renderer tests                                          | Percent0                                                             | Available0; no unavailable substitution                                                             | PASS                                           |
| P16 | W2                                                                        | Native Err5                                                          | Unknown power, Windows/Error/null/Unknown charge, original sanitized issue                          | PASS; fake error, no hardware fault            |
| P17 | T1; C1; N2                                                                | Explicit Mock, also saturated Windows                                | Simulated Offline; fixed original samples/source, no host read                                      | PASS                                           |
| P18 | N2; selection tests                                                       | Non-Windows Auto                                                     | Mock Offline; zero periodic reads                                                                   | PASS; injected host selection                  |
| P19 | T1                                                                        | All three enum values in actual Mock Snapshot serialization          | Required powerSource with exact wire value; exact other 11 keys/types retained                      | PASS                                           |
| P20 | T1; generator/diff check                                                  | pnpm bindings and drift checks                                       | Only enum and Snapshot field differ; separate transport identical                                   | PASS; static/generated contract                |
| P21 | C1; telemetry.test.ts wrapper test                                        | Real mock-runtime get_telemetry; Mock/Auto switch                    | Offline propagated, original command args/permissions and busy/generation behavior                  | PASS; synthetic native adapters                |
| P22 | N1/N2                                                                     | Actual acquisition/finish plus targeted emit_to                      | Online delivered in original envelope with time1234                                                 | PASS; mock runtime, no Windows webview         |
| P23 | D1/D3; H1                                                                 | Online95/Unknown charge                                              | Plugged in · Charging state unknown; percentage/source retained                                     | PASS                                           |
| P24 | Q1/Q3; H1                                                                 | Same inputs                                                          | Equivalent compact QAM text, no new controls                                                        | PASS                                           |
| P25 | H1; D3/Q3                                                                 | NoBattery, null percent, Error                                       | Literal external power/No system battery/Read failed; no false zero or charging nonexistent battery | PASS                                           |
| P26 | D1/Q1; N1                                                                 | New targeted accepted Snapshot                                       | Power changes with battery; no foreground read needed                                               | PASS; controlled event completion              |
| P27 | D1; existing R25 suites                                                   | Before completion, then quiet result                                 | Prior display/time/control identity retained; no loading flash                                      | PASS; renderer sees no pending event by design |
| P28 | D1/Q1; A1                                                                 | Completed automatic failure after Online                             | Whole prior Snapshot marked previous, original time                                                 | PASS; no newly verified power claim            |
| P29 | D1/Q1                                                                     | Accept Unknown after Online                                          | Unknown replaces known state, previous marker clears                                                | PASS                                           |
| P30 | D2/Q2; A1                                                                 | Manual Unknown completes, then old Online event                      | Manual Snapshot survives; old revision rejected                                                     | PASS                                           |
| P31 | D2; C1; A1                                                                | Windows→Mock then old Online event                                   | Mock Offline/source survive; generation/lease fences retained                                       | PASS                                           |
| P32 | N1; existing R05                                                          | Two eligible consumers                                               | One actual read, equal whole Snapshots and original time                                            | PASS; separate foreground reads unchanged      |
| P33 | Q1; existing QAM R25/R26 and navigation suite                             | Settings expanded/Light focused, then result/failure                 | Same focused control/section; original navigation/order/DOM targeting                               | PASS; jsdom, native touch/controller pending   |
| P34 | Existing QAM R28 and manual/duplicate/diagnostic suites; output verifiers | Manual/Slow Refresh + obsolete event; true/false builds              | Manual guards/delay preserved; ordinary output excludes control/delay                               | PASS; no diagnostic dispatch                   |
| P35 | Existing C01–C29, R01–R45; protected source check                         | Controlled identity/power gates, abandoned callers, visibility races | One identity/two actual permits/zero waiters, same auto ownership/cadence/corrections               | PASS; no native cancellation proof             |
| P36 | W2; T1; protected source check                                            | Every Windows combination and Mock sample                            | Windows sensors null/capabilities false; Mock samples unchanged                                     | PASS; no new sensors/control                   |
| P37 | N1/N2; actual IPC authority tests; protected scope                        | Event serialize, authorized/other/remote caller                      | Original envelope/command/capability/permission boundaries                                          | PASS; static scope plus mock runtime           |
| P38 | W1/W2; H1                                                                 | AC0 with valid charging flag                                         | Offline and Charging both retained/displayed independently                                          | PASS; no causal interpretation                 |

## 18. C01–C29 and R01–R45 regressions

Complete application suites retain all acceptance mappings in the unchanged [6C.1 record](step-6c1-battery-telemetry-resilience-implementation.md#13-c01c29-acceptance-evidence) and [6C.2 record](step-6c2-automatic-battery-telemetry-refresh.md#17-r01-onward-deterministic-acceptance-evidence), including the final correction record. All pass. Original native assertions remain; the exact serialized Snapshot count becomes 12 by explicit authorization. Frontend assertions update only intended capitalization/power/no-battery copy; no lifecycle/focus/busy/order assertions are removed. Test additions do not alter production coordinator/scheduler behavior.

## 19. Safety and scope verification

Production changes are telemetry enum/field/exporter/Mock constructor; Windows power mapping/assembly; Dashboard/QAM battery detail and small shared helper. Related tests/fixtures, this record, seven current summaries and one exact CI branch line complete the scope. No production scheduler, coordinator, IPC setup, frontend automatic protocol or native acquisition implementation change.

Protected comparison checks every baseline tracked file outside the explicit allowlist byte-for-byte. It separately checks unchanged `convert_power`, native read/identity code, Mock implementation after removing its one authorized field, all old generated declarations and automatic transport bytes. Dependencies/lockfiles, permissions/capabilities, CSP/manifests/installer identity/privileges, version v0.5.0-alpha.2, HID/controller, preferences, manual diagnostic authorization and historical decisions/screenshots remain unchanged. Production unsupported CPU/GPU/fan stay null with false capability flags. Step 5D desktop-only/pass-through and Step 5F press-edge-only remain. Step 6B is closed; no new research or physical acquisition.

Only `feat/battery-power-source` is added to ordinary CI. Matrix `macos-26-intel` / `windows-latest`, concurrency/cancel policy, steps, packaging/manifests and manual workflow remain unchanged.

## 20. Known limitations

- Online external power does not establish active battery charging. Unknown charge state can remain valid.
- Unknown external power does not establish physical charger connection. The prior 95% observation remains unexplained at the raw Windows flag level.
- Full is the preserved conservative inference, not a newly demonstrated hardware guarantee.
- Five seconds is completion-aware scheduling, not a native response deadline. Scheduling cancellation is not native cancellation; power/WMI/IPC latency and total shutdown are not bounded.
- Optional model availability remains accepted; no repair or additional WMI query.
- Strict external schema consumers/older fixtures need the new required field; backend/frontend synchronization is required.
- Synthetic conversion/IPC/jsdom/native build evidence does not establish physical Steam Deck acceptance or every Windows/WebView2 behavior.

## 21. Actual validation and native CI

Local macOS validation passed:

- `pnpm format:check`, `pnpm typecheck`, `pnpm lint`, `pnpm test`: **199 frontend tests across nine files** (Dashboard 29, QAM 78, automatic transport 11, shared battery formatter 2); no failures or skips.
- `pnpm bindings` regenerated the authorized field/enum. `pnpm bindings:check`, `pnpm rust:check`, `pnpm rust:test`, `pnpm rust:lint` passed: **121 Rust application tests**, zero failed, **two intentionally ignored explicit binding exporters**; binary/doc targets passed. Both binding artifacts pass drift verification; separate automatic transport remains byte-identical.
- `VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS=false pnpm build:web` plus `node scripts/verify-qam-focus-build.mjs disabled`; exact-true build plus `enabled`; false/normal rebuild plus `disabled` again passed. No manual diagnostic workflow was dispatched; normal output restored.
- `pnpm licenses:js` and `pnpm licenses:rust`: parsed **10 JavaScript license groups / 459 Rust packages**, unchanged locked graph. Inventories stayed temporary.
- Existing standalone blocked HWiNFO `cargo fmt -- --check`, `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`: **six synthetic CLI tests passed**, zero failed/ignored. No mapping/hardware access.
- Explicit `pnpm exec prettier --check --ignore-path /dev/null AGENTS.md`, changed Markdown formatting and `git diff --check` passed. Read-only local validation resolved **123 documentation paths/anchors/images**. All three historical screenshot SHA-256 values match their unchanged ledger.
- Full protected-input verification passed: **22 changed files**, **115 other baseline tracked files byte-identical**; exact authorized generated binding expansion/one CI branch line, original battery conversion/native read/identity and Mock sample preservation checked separately.

**326 passing tests total**, excluding the two intentionally ignored exporters. P01–P38, C01–C29 and R01–R45 are scenario mappings within these suites, not additional test counts. No required local check failed or remains blocked. Native exact-final-SHA CI/packaging/application and blocked-probe manifest/exclusion/artifact evidence is reported in delivery after push; no baseline/feature predecessor CI is counted as new implementation evidence. Physical Step 6C.3 acceptance remains pending separate authorization.

## 22. Future Windows hardware acceptance checklist

**Prepared only; no physical testing is authorized in this implementation session.** Use the reviewed normal artifact after separate approval. Record exact commit/artifact, Windows version, retrieval/failure/previous-reading state and observations. See [Windows testing](../WINDOWS_TESTING.md#step-6c3-future-windows-acceptance) for B01–B14 and safe procedure. Do not require a 95% condition or particular charging flag; B06 is conditional and may be Not observed. No deliberate draining, connection stress, threshold/firmware changes, WMI fault, diagnostic install, driver change or monitoring application.

## 23. Exactly one recommended next action

**Review the Step 6C.3 implementation and CI evidence before authorizing Steam Deck LCD / Windows 11 hardware acceptance.**
