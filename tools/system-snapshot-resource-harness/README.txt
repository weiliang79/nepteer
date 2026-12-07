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
  cargo test --release --locked --target x86_64-pc-windows-msvc -- --nocapture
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

10 s termination observation; exceptional drop attempts only owned-child kill
then observes up to 5 s. The synchronized fixture has blocking line handshakes;
there is no hard total native/IPC timeout. Fixed fixture output is <1 KiB per
stream and capture is limited to 4096 bytes (4097th byte rejects). This is not
an output-capture design validated against untrusted or arbitrary executables.
CI job has an independent 10 minute infrastructure limit. No permanent worker.

Opt-in Desktop CI input validate_resource_method=true defaults false, guarded
to main or feat/w31a-resource-measurement-harness. W2 input must remain false.
Only JSON evidence is uploaded; no fixture or physical executable is packaged.
No --help/--version/empty/invalid physical CLI exists because no launcher exists.

The current next step is review of the precise CPU evidence blocker and proposed
budgets. W3.1B must await a suitable approved CPU measurement definition, completed
and validated physical harness, reviewed artifact and separately approved plan.
P08, full W3 physical acceptance and W4 remain gated.
