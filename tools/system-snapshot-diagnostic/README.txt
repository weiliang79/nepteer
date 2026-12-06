Nepteer W2 system snapshot diagnostic — manual execution only

Target: Windows x64 MSVC. Standalone; never install into Nepteer or its installer.
Production MEM01–MEM05 / CPU03 / SYS01 remain unavailable pending W3 and W4.
W2 authorizes build, fixtures and packaging only. Do not run --snapshot until
separate W3 physical acceptance authorization for the exact reviewed artifact.
No administrator elevation, drivers, services, monitor software or network needed.

Build from repository root:
  cargo test --manifest-path tools/system-snapshot-diagnostic/Cargo.toml --locked
Windows PowerShell standalone release build (scoped to this process):
  $env:RUSTFLAGS = '-C target-feature=+crt-static'
  cargo build --manifest-path tools/system-snapshot-diagnostic/Cargo.toml --locked --release --target x86_64-pc-windows-msvc
The diagnostic job uses the same static CRT flag; no VC runtime DLL/installer is
bundled or required by the verified artifact. Production flags are unchanged.
CI: Desktop CI manual dispatch, build_system_snapshot_diagnostic=true, intended
branch/ref. Existing application job is unchanged. Diagnostic job runs only on
main or feat/native-system-snapshot-diagnostic. It never invokes --snapshot.

Safe non-acquiring invocations:
  .\nepteer-system-snapshot-diagnostic.exe --help
  .\nepteer-system-snapshot-diagnostic.exe --version
Future separately authorized bounded invocation:
  .\nepteer-system-snapshot-diagnostic.exe --snapshot
No arguments / invalid combinations fail without acquisition. No repeat mode.
No automatic files, persistence or data transmission. Redirect stdout only by
explicit choice; PowerShell redirection overwrites the selected file.

Output: one JSON document, schema nepteer.system-snapshot-diagnostic.v1.
Report contains revision (or unverified-local-build), target, request/source,
family status/errors/times, seven measurement views with units, outcome/exit_code,
cleanup and evidence limitations. Exact u64 integers are decimal strings.
Each view includes availability, observation/value/source/request, age_ms and
latest attempt/semantic error; no raw State/history/native buffers are serialized.
Native error numeric code is captured only on documented failed operations.
Acquired family status does not establish semantic validity: consult measurements.
MEM01 total OS-visible physical bytes; MEM02 available (includes reclaimable);
MEM03 same-call used; MEM04 hundredths of percent truncated; MEM05 charge/limit
bytes (not resident RAM); CPU03 group-aware core/package membership; SYS01 uptime
milliseconds (includes sleep; Fast Startup can retain the kernel session).
Core/package IDs are report-local record ordinals, not persistent hardware IDs.
Family times are diagnostic-relative monotonic milliseconds, not system uptime.
Observation is recorded at adapter return, after parsing/normalization; physical
measurement time/age is unknown. Sequential families are not an atomic snapshot.
No diagnostic age cutoff or production cadence is selected.

Exit codes: 0 all seven valid; 2 partial valid; 3 no valid capability;
64 invalid invocation; 65 unsupported platform/compiler/architecture;
70 internal/time/ownership failure; 74 output/serialization failure.
Help/version use 0 without an acquisition report. A partial write may corrupt
stdout: exit 74 plus stderr means discard incomplete JSON. A successful process
launch alone is not acquisition success. Synchronous native calls have no hard
execution timeout or unsafe cancellation; work/allocations/retries are bounded.

Artifact files: executable, README.txt, THIRD-PARTY-NOTICES.txt, LICENSE-STATUS.md,
diagnostic.manifest (extracted), imports.txt, dependency-inventory.json,
artifact-identity.json (commit/run/size/SHA256/architecture/privileges).
Verify SHA256 against the reviewed delivery and artifact-identity.json before
future execution. Notices cover pinned runtime and build dependencies; no overall
project license or unrelated monitoring-library clearance is asserted.
See docs/decisions/w2-native-system-snapshot-diagnostic.md for acceptance and the
proposed W3 procedure. Compilation/fixtures/packaging are not physical acceptance.
