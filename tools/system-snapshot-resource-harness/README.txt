W3.1A.2 — Fixed W2 resource observer; physical execution separately gated

CLI: --help | --version | measure <absolute-W2-exe-path> --evidence-dir <new-directory>
Only explicit measure can launch, and only exact approved W2 with fixed --snapshot.
Do not execute during W3.1A.2. After review/merge, W3.1B needs owner authorization.

Read CONTRACT.md, POLICY-V0.3.md and W31B-PROCEDURE.md in the artifact (physical/
in source). Exit 0 means complete raw evidence, not numerical acceptance/P08 closure.
Exits: 64 invalid CLI; 65 unsupported; 66 identity rejected/no launch; 70 incomplete
launch/observation/required evidence; 74 evidence write failure. Help/version 0.
New directory contains resource.json and original w2-stdout.bin/w2-stderr.bin.
Windows 11 x64, ordinary user, asInvoker/uiAccess=false; static CRT in CI package.
No installation, services, drivers, network, reference executable or calibration.
Original W2 is supplied separately; expected size 439296 bytes, SHA-256
 d78c805a2073cfcdb7fab5da644ae0a902a838e217bcf256cfdb2ee8d3ad94a4

Optional evaluate_resource.py (Python 3) reads exactly five explicit resource JSON
paths; never executes W2 or declares physical acceptance. Compare exact integers,
not floating point. Native CPU effective precision remains unestablished.

New controlled fixture suite: compile tests/fixtures/physical-fixture.rs with rustc
on Windows into target/physical-fixture.exe, then cargo test --release --locked
--target x86_64-pc-windows-msvc -- --nocapture --test-threads=1. CI performs this.
Fixture identities/args/failure injection are internal tests only. Release has no
identity/argument/environment bypass. Physical test evidence is a separate schema.
Standalone dependencies now include serde_json/windows-sys for the binary. Exact
external package versions/checksums and existing notices remain unchanged.

Historical investigation material below retains its original scope; current Version
0.3 supersedes only its unapproved CPU/reference-budget prerequisite. The original
research assessment/schema remain historical, not a current harness-readiness claim.
To run historical tests alone use cargo test --release --locked --test native --
--nocapture --test-threads=1. The old resource-method CI job retains all original tests and skips only the new
physical-shaped native test, so it does not depend on the controlled fixture binary.

W3.1A.1 update — PARTIAL CPU METHOD, NO PHYSICAL HARNESS

CPU characterization records exact min/median/max, spread, sums/rational means
and overlap from every reviewed observation. It derives no acceptance threshold.
The reference workload allowance and variability criterion remain unjustified;
no physical reference identity, command or artifact is admitted.
See docs/decisions/w31a1-p08-cpu-budget-and-harness-completion.md from repo root.

Additional portable checks (workspace directory):
  python3 -m unittest test_characterize_cpu.py
  python3 characterize_cpu.py path/to/fixture-evidence.json output.json
Windows CI uses python rather than python3. No child is launched by analysis.
Original W3.1A schema/results remain historical evidence, byte-preserved.
New summary schema: nepteer.w31a1-cpu-characterization.v1.
Native suite must use --test-threads=1: original 19 measured children plus one
separate finite stalled-child cleanup test. The latter supplies no CPU budget.
Both controlled pipes are pumped while waiting, capped at 4096 bytes per stream.
A shared 10-second observation/handshake deadline replaces blocking line reads;
exceptional owned-child cleanup observes up to 5 seconds. Synchronous native calls
can still block; no hard total native/IPC/cleanup deadline is established.
This is not physical-grade arbitrary-output/identity/exceptional-ownership proof.
The original investigation workflow input also permits this exact follow-up branch.
Only four JSON evidence files are uploaded; no executable is distributed.

Historical W3.1A workspace description (updated execution details below):

W3.1A resource-accounting method investigation — NOT A PHYSICAL HARNESS

Status: partial method established; proposed 5/10 ms CPU-time budget cannot be
reliably assessed. No binary target, physical command or W3.1B distribution exists.
Do not use the integration-test executable to measure W2 or other executables.
No W2 acquisition, hardware access, privileges, services, drivers or installation.

Separate workspace and lockfile. All external crates are dev-dependencies.
Official windows-sys 0.61.2, serde_json 1.0.154; remaining locked packages reuse
the W2 versions. See THIRD-PARTY-NOTICES.txt and ../../docs/LICENSES.md.
No crate licensing clearance for other monitoring backends is implied.

Portable deterministic test/check:
  cargo test --locked
  cargo fmt -- --check
  cargo clippy --all-targets --locked -- -D warnings
Native Windows x64 MSVC bounded experiment (authorized fixtures only):
  cargo test --release --locked --target x86_64-pc-windows-msvc -- --nocapture --test-threads=1
  ./assess-evidence.ps1

The native integration test creates only its own current test executable, using
fixed Rust test-runner arguments. It runs exactly 19 sequential child fixtures:
five minimal, three each CPU-short/CPU/CPU-long/memory-short, one synchronized
touched-and-released-memory, one exit-7. CPU levels: 1M/20M/100M wrapping integer
operations with black_box; memory: one 16 MiB allocation, volatile byte touch
every 4096 bytes, then VirtualFree. No repeated physical acquisition or stress.
This test-only mechanism accepts no arbitrary target executable or arguments.

target/fixture-evidence.json preserves native observations and stdout/stderr.
target/method-assessment.json states the partial method disposition explicitly.
target/dependency-inventory.json lists all resolved external names/versions/licenses.
Successful test/job exit means experiments and stated qualitative checks ran;
it never means 5/10 ms CPU measurement suitability or physical acceptance.
The fixture JSON schema is nepteer.w31a-fixture-investigation.v1, not the proposed
physical measurement schema. Exact counters/byte sizes/ns durations are decimal
strings. Returned zeros remain explicit; failed BOOLs preserve immediate errors
and null values. See the decision record for contract and limitations.

Controlled fixture timing/capture now uses the W3.1A.1 pumping contract above.
Individual Win32 calls and exceptional cleanup retain explicit limitations.
CI has an independent 10 minute infrastructure limit; no permanent worker.

Opt-in Desktop CI input validate_resource_method=true defaults false, guarded
to main, feat/w31a-resource-measurement-harness, or
feat/w31a1-cpu-budget-harness-completion. W2 input must remain false.
Only JSON evidence is uploaded; no fixture or physical executable is packaged.
No --help/--version/empty/invalid physical CLI exists because no launcher exists.

The current next step is review of the precise CPU evidence blocker and proposed
budgets. W3.1B must await a suitable approved CPU measurement definition, completed
and validated physical harness, reviewed artifact and separately approved plan.
P08, full W3 physical acceptance and W4 remain gated.
