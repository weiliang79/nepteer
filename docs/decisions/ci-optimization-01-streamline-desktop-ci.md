# CI Optimization 01 — Streamline routine Desktop CI

## 1. Executive summary

Routine Desktop CI now runs comprehensive Windows application validation only. Native macOS application validation and the blocked HWiNFO standalone experiment retain independent optional manual workflows. Routine job count falls from three to one (66.7%); elapsed-time or billed-time savings are not guaranteed. Windows compilation and packaging costs are unchanged.

## 2. User authorization

The user authorized this CI/documentation maintenance milestone, local validation, commit and push on `chore/streamline-desktop-ci`. No PR creation/merge, repository settings change, application implementation, dependency change, physical test or Step 6D.1 research is authorized. Earlier routine dual-platform/probe obligations are superseded prospectively, without rewriting historical decisions or evidence.

## 3. Verified merged baseline

Initial worktree: clean `main`. Read root AGENTS.md in full and searched hidden repository paths for nested AGENTS; none found. Fetched origin before edits. [PR #25](https://github.com/weiliang79/nepteer/pull/25) is MERGED, merged at 2026-12-04 02:34:56 UTC, actual squash `a3593794b4fa07b395466040098a5d430d43bd91`. [Actual main push Desktop CI 47252701148](https://github.com/weiliang79/nepteer/actions/runs/47252701148) succeeded on that exact SHA. Reviewed research `9a7bf534744c746828288b2b83d8ffd690e6090f` and squash have identical tree `e1514b32934f6485affc517277c17e51b117f0a2`. Fetched origin/main equals the squash: no intervening changes. Created the maintenance branch directly from verified origin/main. Feature research CI is separate predecessor evidence, not the main baseline substitute.

## 4. Existing workflow audit

Inspected every baseline workflow: `ci.yml` and `qam-focus-diagnostics.yml`. Desktop CI used push with explicit historical branch list, pull_request and workflow_dispatch, contents:read, workflow/ref-based foundation concurrency and cancel-in-progress. `validate` matrix generated `validate (windows-latest)` and `validate (macos-26-intel)`; separate `hwinfo-probe-build-only` displayed `Experimental HWiNFO probe — interface blocked, build and synthetic tests only`. GitHub Actions supplied all three checks. No workflow abstraction was needed.

Node 24/pnpm setup, stable Rust/rustfmt/Clippy, pnpm caching, Swatinem Rust cache, frozen dependencies, full application checks, platform packaging, manifests, diagnostic exclusion, license inventories and artifacts were audited directly. The HWiNFO cache/workspace, locked target commands, manifest/staging/metadata and artifact warnings were also inspected. Scripts contain no mandatory three-job gate. Current README, DEVELOPMENT, HANDOFF, ARCHITECTURE, SAFETY, WINDOWS_TESTING and AGENTS summaries required prospective policy clarification; historical research records remain unchanged.

## 5. Selected ordinary Windows strategy

`.github/workflows/ci.yml` remains **Desktop CI** with job ID `validate`, fail-fast:false, one-entry `os: [windows-latest]` matrix and the existing runner expression. Retain all historical push branches and add only `chore/streamline-desktop-ci`. PR and dispatch triggers are unchanged. No path filters, check skipping, fake checks, required-check renaming or packaging optimization is introduced. Remove only the macOS bundle step and standalone HWiNFO job, alongside narrowing the matrix.

## 6. Optional macOS workflow

`.github/workflows/macos-validation.yml`: **Optional macOS Validation**, job `validate`, direct `runs-on: macos-26-intel`. Only workflow_dispatch; no inputs or automatic triggers. All baseline steps applicable to macOS are retained byte-for-byte, including the macOS runner condition on the bundle step, setup/caches, formatting/typecheck/lint/tests/web build, Rust check/tests/Clippy, `pnpm build --bundles app`, disabled diagnostic verifier, both license inventories and existing dependency-license upload. No application bundle upload, signing, notarization or distribution is added. Native packaging verifies a build, not physical runtime acceptance. macOS remains supported for local development and Mock behavior.

## 7. Optional HWiNFO workflow

`.github/workflows/hwinfo-probe-validation.yml`: **Optional HWiNFO Probe Validation**, job `hwinfo-probe-build-only`, original descriptive job name, windows-latest, original working directory `tools/hwinfo-shared-memory-probe`. The entire old job is relocated byte-for-byte. Retained commands:

```text
cargo fmt -- --check
cargo check --locked --target x86_64-pc-windows-msvc
cargo clippy --all-targets --locked --target x86_64-pc-windows-msvc -- -D warnings
cargo test --locked --target x86_64-pc-windows-msvc
cargo build --release --locked --target x86_64-pc-windows-msvc
```

No app build or runtime input/mode is added. Synthetic CLI tests exercise the existing fail-closed experiment, never actual shared memory or sensors. Dispatch cannot authorize parser/mapping implementation, HWiNFO/driver execution or physical testing. Existing procedure, source, warnings, dependencies and manifest are unchanged.

## 8. Complete preserved Windows validation contract

The actual Windows job retains these steps and settings:

1. actions/checkout@v4; pnpm/action-setup@v4; actions/setup-node@v4 with Node 24 and cache:pnpm.
2. dtolnay/rust-toolchain@stable with rustfmt,clippy; Swatinem/rust-cache@v2 with unchanged configuration.
3. `pnpm install --frozen-lockfile`.
4. `pnpm format:check`, `pnpm typecheck`, `pnpm lint`, `pnpm test`, `pnpm build:web`.
5. `pnpm rust:check`, `pnpm rust:test`, `pnpm rust:lint`.
6. `pnpm build --target x86_64-pc-windows-msvc --bundles nsis`.
7. Existing PowerShell executable existence/NSIS enumeration checks and Windows SDK manifest extraction, requiring asInvoker/uiAccess=false; logic unchanged.
8. `VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS: "false"` and `node scripts/verify-qam-focus-build.mjs disabled` after packaging.
9. `pnpm licenses:js > javascript-licenses.json` and `pnpm licenses:rust > rust-licenses.json`.
10. Existing installer/executable and license artifact uploads using actions/upload-artifact@v4.

`pnpm bindings:check` remains an additional local requirement; it was not an explicit baseline hosted step. No Windows check is removed, added or weakened.

## 9. Secondary validation preservation

macOS applicable-step equivalence and entire HWiNFO job equivalence were checked programmatically against origin/main. Windows transformation was checked by exact text equality against the authorized matrix/branch/removal edits. No action, toolchain, dependency, cache configuration, compilation flag, feature flag or profile changes. Relocation may create different cache identities/initial misses; no cache redesign compensates for them.

## 10. Triggers and permissions

All three workflows use contents:read, no new secrets, self-hosted runner, privileged runner or write token. Optional files have exactly workflow_dispatch and no inputs. No push/PR/schedule/workflow_run/repository_dispatch/workflow_call event or ordinary-CI invocation is added. Existing QAM diagnostic workflow remains byte-identical, including its event guard and exact ref allowlist.

## 11. Concurrency isolation

All three use `foundation-${{ github.workflow }}-${{ github.ref }}` and cancel-in-progress:true. Distinct workflow names isolate cancellation while retaining same-workflow/ref cancellation. Ordinary concurrency is unchanged. Manual diagnostic concurrency is unchanged.

## 12. Artifacts and packaging

Normal artifact remains `nepteer-windows-x86_64-${{ github.sha }}`, with `if-no-files-found: error` and paths `target/x86_64-pc-windows-msvc/release/bundle/nsis/*-setup.exe` and `target/x86_64-pc-windows-msvc/release/nepteer.exe`. License artifacts remain `dependency-licenses-${{ runner.os }}-${{ github.sha }}` with unchanged paths/default missing-file behavior. No macOS bundle artifact is added.

Experimental artifact remains `EXPERIMENTAL-HWINFO-SHARED-MEMORY-PROBE-MANUAL-RUN-ONLY-windows-x86_64-${{ github.sha }}` with missing-file failure and original wildcard path. Staging preserves `EXPERIMENTAL-HWINFO-SHARED-MEMORY-PROBE-MANUAL-RUN-ONLY.exe`, README.txt, THIRD-PARTY-NOTICES.txt, LICENSE-STATUS.md, PROCEDURE.md, COMMIT.txt and dependency-metadata.json. Original PowerShell requires exactly one execution level, asInvoker and uiAccess=false. Metadata generation and extraction failures still fail the job.

## 13. Required status-check compatibility

Read-only GitHub API inspection on 2026-12-04 with repository admin/maintain visibility: `/branches/main/protection` returned 404 **Branch not protected**; `/rulesets?includes_parents=true` returned []; `/rules/branches/main` returned []. No configured required statuses, applicable/inherited rulesets or required workflows were observed. This is an explicit observed unprotected response with admin access, not an inference from inaccessible metadata. All three historical check names were verified through commit check-runs, app `github-actions`. Windows identity is preserved structurally and must be confirmed by final feature CI. No removed check is currently required; no migration is indicated. No settings were changed. Recheck settings at merge in case configuration changes.

If owner configuration later requires either removed check, remove only that requirement with separate owner authorization, retain any Windows and unrelated rules, and do not merge until compatibility is resolved. To verify manually: Settings → Branches and Rules → Rulesets (including inherited rules), inspect main's required statuses/workflows and compare exact names and app sources with the feature run.

## 14. Manual registration and invocation

[GitHub's manual-run documentation](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/manually-run-a-workflow) requires default-branch workflow registration. Before merge, validate configuration statically; do not temporarily add automatic triggers or alter main to obtain execution. New optional hosted execution is **Deferred** until registration and separate authorization. Prior successful matrix/probe jobs do not establish relocated runtime success.

After registration, Actions → **Optional macOS Validation** or **Optional HWiNFO Probe Validation** → Run workflow → select intended branch/ref. CLI alternatives: `gh workflow run macos-validation.yml --ref <code-ref>` and `gh workflow run hwinfo-probe-validation.yml --ref <code-ref>`. Selecting a code ref authorizes validation of that code only; hardware execution remains distinct. No optional dispatch is performed in this milestone.

## 15. Job-count reduction

Three routine jobs become one: two fewer, **66.7% routine job-count reduction**. Full Windows validation remains unchanged. Neither elapsed-time nor billable-time percentage is established.

## 16. Timing observations

All timestamps below are UTC, from read-only Actions run/job API metadata. Workflow elapsed uses created_at to updated_at, an observable completion proxy. Job duration uses started_at to completed_at. Start offset uses workflow created_at to job started_at; it combines queue/provisioning and scheduling overhead, not an isolated provisioning measurement. Actual runner execution cannot be fully separated from provisioning from this metadata.

| Run                  | Created / updated         | Workflow elapsed | Windows duration / start offset | macOS duration / start offset | Probe duration / start offset | Jobs |
| -------------------- | ------------------------- | ---------------- | ------------------------------- | ----------------------------- | ----------------------------- | ---- |
| Research 47161963408 | Dec 3 17:24:13 / 17:32:38 | 505s             | 271s / 5s                       | 495s / 9s                     | 35s / 5s                      | 3    |
| Main 47252701148     | Dec 4 02:34:59 / 02:39:05 | 246s             | 233s / 3s                       | 242s / 4s                     | 46s / 3s                      | 3    |

Feature timing is recorded in final delivery with its exact SHA/run, after push. Runs are descriptive, not a controlled benchmark: caches, runner provisioning/load and concurrency differ. Secondary jobs previously ran concurrently, so count reduction does not imply equal workflow-duration reduction. Optional workflows may start with cold caches.

## 17. Protected production behavior

All application source/tests, DTOs/bindings, IPC/events/permissions, dependencies/lockfiles, manifests/CSP/installer privileges, version v0.5.0-alpha.2 and standalone source remain byte-identical. Battery acquisition/conversion, independent power source/conservative charge state, visibility-aware refresh and both lifecycle corrections, actual permits/one-shot identity/generation and renderer fences, manual telemetry/Mock, controller/HID/QAM/preferences all remain unchanged. Step 5D desktop-only/pass-through, Step 5F press-edge-only and exact-true/manual-only Slow Refresh remain.

Step 6D Decision C remains unchanged. CPU/GPU temperatures and measured fan RPM remain unavailable, capabilities false. Modern LHM/PawnIO/helpers and administrator proposals belong only to future separately authorized Step 6D.1. No monitoring/library/driver adoption, hardware control, physical execution or production privilege change occurred. Historical decisions/screenshots remain unchanged.

## 18. Acceptance matrix

Evidence codes: **B** baseline Git/PR/main CI verification; **S** exact workflow comparisons and actionlint 1.7.12; **P** read-only protection/check metadata; **L** local checks; **G** Git protected-input/hash/scope comparison; **D** documentation review; **F** exact final feature run and artifacts in delivery report. Passed static configuration never implies optional hosted execution. CI31–CI32 remain pending until F is observed and are reported definitively in final delivery.

| ID   | Expected result                                    | Evidence / method | Actual result                       | Remaining limitation                                   |
| ---- | -------------------------------------------------- | ----------------- | ----------------------------------- | ------------------------------------------------------ |
| CI01 | Merged baseline and exact main success             | B                 | Passed                              | None                                                   |
| CI02 | Branch from verified main                          | B/G               | Passed                              | None                                                   |
| CI03 | Desktop CI name/path retained                      | S                 | Passed                              | None                                                   |
| CI04 | Existing triggers retained                         | S                 | Passed                              | None                                                   |
| CI05 | Only exact branch added                            | S                 | Passed                              | None                                                   |
| CI06 | Exactly one Windows routine job                    | S/F               | Passed statically                   | Runtime in F                                           |
| CI07 | Windows check identity retained                    | P/S/F             | Passed structurally                 | Runtime in F                                           |
| CI08 | Runner/toolchains unchanged                        | S                 | Passed                              | None                                                   |
| CI09 | Frozen install and application checks preserved    | S/L               | Passed                              | Windows execution in F                                 |
| CI10 | NSIS packaging preserved                           | S/F               | Passed statically                   | Native Windows in F                                    |
| CI11 | Executable/installer checks preserved              | S/F               | Passed statically                   | Native Windows in F                                    |
| CI12 | asInvoker/uiAccess=false check preserved           | S/F               | Passed statically                   | Native Windows in F                                    |
| CI13 | Normal diagnostics excluded                        | S/L/F             | Passed locally                      | Windows in F                                           |
| CI14 | Both license inventories retained                  | S/L/F             | Passed locally                      | Windows in F                                           |
| CI15 | Windows artifact contract retained                 | S/F               | Passed statically                   | Availability in F                                      |
| CI16 | No routine macOS                                   | S                 | Passed                              | None                                                   |
| CI17 | No routine probe                                   | S                 | Passed                              | None                                                   |
| CI18 | macOS dispatch only                                | S                 | Passed                              | Hosted runtime deferred                                |
| CI19 | macOS Intel substantive steps retained             | S/L               | Passed statically                   | Hosted runtime deferred                                |
| CI20 | Probe dispatch only                                | S                 | Passed                              | Hosted runtime deferred                                |
| CI21 | Probe locked builds/synthetic tests retained       | S/L               | Passed statically; six local tests  | Windows hosted runtime deferred                        |
| CI22 | Probe manifests/warnings preserved                 | S/G               | Passed statically                   | Windows extraction deferred                            |
| CI23 | No hardware execution path added                   | S/G               | Passed                              | No physical tests                                      |
| CI24 | Read-only permissions                              | S                 | Passed                              | None                                                   |
| CI25 | Ordinary concurrency unchanged                     | S                 | Passed                              | None                                                   |
| CI26 | Distinct optional concurrency                      | S                 | Passed                              | No hosted cancellation exercise                        |
| CI27 | Manual QAM workflow byte-identical                 | G                 | Passed                              | None                                                   |
| CI28 | Protection compatibility inspected                 | P                 | Passed                              | Recheck at merge                                       |
| CI29 | Registration limitation documented                 | D                 | Passed; optional execution Deferred | Default-branch registration                            |
| CI30 | YAML semantics and step equivalence                | S                 | Passed                              | Optional runtime deferred                              |
| CI31 | Final one-job feature CI success                   | F                 | Pending push                        | Report exact final run                                 |
| CI32 | Final SHA Windows artifact                         | F                 | Pending push                        | Report exact artifact                                  |
| CI33 | Production/test/dependency/binding bytes unchanged | G                 | Passed                              | None                                                   |
| CI34 | Historical research/screenshots unchanged          | G                 | Passed                              | None                                                   |
| CI35 | Current guidance distinguishes optional suites     | D                 | Passed                              | None                                                   |
| CI36 | No settings/privilege changes                      | P/G               | Passed                              | None                                                   |
| CI37 | Job reduction and timing limits reported           | S/D/F             | Passed                              | Feature timing in delivery                             |
| CI38 | Relocated macOS hosted execution                   | S                 | Deferred                            | Default-branch registration and separate authorization |
| CI39 | Relocated probe hosted execution                   | S                 | Deferred                            | Default-branch registration and separate authorization |

## 19. Actual local and static validation evidence

Executed on local macOS ARM without launching the application or acquiring hardware:

| Command / check                                                                                                                        | Actual result                                                                                                                                   |
| -------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `pnpm typecheck`, `pnpm lint`, `pnpm test`                                                                                             | Passed; 199 frontend tests, nine files                                                                                                          |
| `pnpm bindings:check`, `pnpm rust:check`, `pnpm rust:test`, `pnpm rust:lint`                                                           | Passed; 121 Rust application tests, two intentionally ignored exporters; one explicit bindings drift check passed; Clippy warnings denied       |
| Standalone `cargo fmt -- --check`, `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` | Passed on local host; six synthetic CLI tests, zero hardware access; Windows target execution deferred to optional hosted validation            |
| `pnpm build:web`; disabled output verifier                                                                                             | Passed                                                                                                                                          |
| Exact-true web build; enabled verifier; false native macOS bundle build and disabled verifier                                          | Passed: enabled verifier; normal local macOS ARM bundle built without launch; disabled verifier passed, normal output restored                  |
| `pnpm licenses:js`, `pnpm licenses:rust`                                                                                               | Passed, temporary JSON parsed; 10 JS license groups and 459 Rust package entries; no licensing clearance change                                 |
| `actionlint` 1.7.12 (Homebrew, darwin/arm64)                                                                                           | All three affected workflows passed GitHub Actions semantic lint                                                                                |
| Inline Python workflow comparisons                                                                                                     | Exact Windows allowed transformation, macOS applicable-step byte equivalence, entire HWiNFO job byte equivalence, dispatch-only triggers passed |

Final formatting (`pnpm format:check`, explicit AGENTS Prettier, changed Markdown) and `git diff --check` passed. Inline Python checked 238 repository-wide local Markdown path/anchor references, zero errors, and compared all 130 protected tracked files byte-for-byte against the verified baseline, including manual diagnostics, standalone source, historical decisions and screenshots. SHA-256 values for the three historical screenshots match the baseline; changed-file scope is exactly the 11 authorized CI/documentation files. All 326 tests above were newly executed, with application total 320 and optional standalone total six. No new test/dependency is introduced. Local native macOS build is not hosted macOS execution. Windows packaging/manifest/artifact results must come from final F, not local cross-compilation. Final commit, CI and artifact URLs belong in delivery to avoid a self-referential commit field.

## 20. Limitations, proposed PR and post-merge verification

Optional hosted runs are deferred until default-branch registration and separate authorization; none is automatically dispatched. Reduced macOS/probe regression frequency is intentional. Applicable local checks remain required. No specific performance improvement is promised; Windows costs remain. No hardware acceptance is required for this unchanged production tree. Repository protection can change after inspection and must be rechecked. No metadata access blocker was observed.

Proposed PR title: **ci: streamline routine validation for Windows deployment**.

Proposed description: Routine Desktop CI previously started Windows, macOS Intel and blocked HWiNFO jobs for unrelated changes. Keep the complete Windows job and its check identity; preserve secondary validation in separate dispatch-only workflows. This reduces routine job count from three to one without reducing Windows checks or changing production inputs. Local application/probe suites and workflow equivalence/lint pass; exact final Windows CI/artifact evidence accompanies delivery. New optional hosted runs remain deferred until registration. No settings migration is currently indicated; no settings were changed. Historical sensor and diagnostic restrictions remain.

After user merge:

1. Verify actual squash SHA and successful main push Desktop CI on that exact SHA; compare reviewed/squash trees and account for intervening changes.
2. Confirm exactly one Windows job and all validation, NSIS, manifest, diagnostic, inventory and artifact steps passed; confirm normal artifact availability.
3. Confirm both optional workflows registered/visible and manual-only; recheck protection and exact Windows check source/name.
4. Identify whether one-time optional execution is needed and obtain separate authorization before dispatch. Do not treat registration as execution or begin physical testing.

## 21. Exactly one next action

After successful exact final Windows CI and required validation with no unresolved merge prerequisite: **Review and merge the CI Optimization 01 maintenance PR, then verify actual post-merge Windows-only Desktop CI before authorizing Step 6D.1.** No PR is opened or merged automatically. If final validation fails, correct the specific failure before requesting merge review.
