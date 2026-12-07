# Physical resource measurement contract v1

Schema: `nepteer.system-snapshot-resource-harness.v1`. This is independent of the
historical `nepteer.w31a-fixture-investigation.v1` research schema.

Metadata: `revision` is build-injected source SHA (local builds explicitly unverified),
`target` x86_64-pc-windows-msvc, `mode` fixed_w2_one_shot, `method`
win32_retained_process_handle.v1, `contract_version` 1 and `policy`
nepteer.standalone-resource-screening.v0.3. Artifact identity separately records tree.

`identity` records expected/actual size as decimal bytes and SHA-256, verified state,
actual PE machine, or a failure. Verification failure leaves `observation` null and
never launches. Absolute explicitly selected fixed local-drive paths only. Reject UNC, device,
relative, alternate-stream and parent-traversal forms before filesystem traversal.
GetDriveTypeW must identify a fixed local drive. Walk components root-first with
OPEN_REPARSE_POINT and directory attribute handles; reject reparse/non-directory
components, denying write/delete sharing. Open the final regular nonreparse file
with read access and FILE_SHARE_READ only. Canonicalize only after these locks,
compare handle-resolved final path, size/hash/PE, hold all locks through observation
and cleanup. Process creation uses that explicit path. No pre-verification UNC
resolution is attempted. Reparse points are refused rather than followed.

This is proportionate path/file pinning, not an atomic native hash-to-execution
transaction or protection against privileged filesystem tampering. Use an
operator-controlled local directory and trusted OS/filesystem/OS DLL loading.
Hard links share the pinned file's restrictions. No operator-supplied hash, PATH,
shell or arbitrary arguments. No executable path is logged in JSON.

`observation` distinguishes launch, normal/exceptional termination and reason,
external exit (small u32 JSON integer), diagnostic envelope/acquisition validity,
raw counters, capture and cleanup. These outcomes never imply one another.

| Value                                 | Source                                       | Unit                 | Required meaning                                                                                              |
| ------------------------------------- | -------------------------------------------- | -------------------- | ------------------------------------------------------------------------------------------------------------- |
| `invocation_latency`                  | Rust Instant/QPC                             | decimal ns           | Immediately before CreateProcessW until first process-termination signal observed; includes observer overhead |
| `counters.cpu.user`                   | GetProcessTimes                              | decimal 100 ns ticks | Native returned user accounting, including qualified zero                                                     |
| `counters.cpu.kernel`                 | GetProcessTimes                              | decimal 100 ns ticks | Native returned kernel accounting, including qualified zero                                                   |
| `counters.cpu.total`                  | checked u64 addition                         | decimal 100 ns ticks | User + kernel, overflow explicit                                                                              |
| `counters.cycles`                     | QueryProcessCycleTime                        | decimal cycles       | Positive u64 execution evidence; no time conversion/ceiling                                                   |
| `counters.memory.peak_working_set`    | K32GetProcessMemoryInfo / PeakWorkingSetSize | decimal bytes        | Positive retained lifetime resident high water, mandatory                                                     |
| `counters.memory.current_working_set` | WorkingSetSize                               | decimal bytes        | Supplementary current resident memory                                                                         |
| `counters.memory.private_commit`      | PrivateUsage                                 | decimal bytes        | Supplementary current private commit                                                                          |
| `counters.memory.peak_commit`         | PeakPagefileUsage                            | decimal bytes        | Supplementary lifetime peak private commit; not resident/pagefile occupancy                                   |

Counters are queried after independently observed termination using the retained
creation handle reduced to QUERY_LIMITED_INFORMATION, SYNCHRONIZE and TERMINATE.
All counter retrievals share the stated phase, not an atomic timestamp. Nominal
100 ns/ns storage does not prove corresponding accuracy. Zero CPU is qualified,
never zero consumption. Post-exit memory availability has been observed with
controlled native children, not universally guaranteed. No sampled memory maxima.

Metric objects retain `state`, exact decimal-string `value`, `unit`. `valid_nonzero`
and `returned_zero_qualified` distinguish results. `native_error` retains immediate
Win32 error and null value; `overflow`, `not_attempted` and invalid/inconsistent
states cannot count as available. Missing JSON never means zero. Unsupported/other
unavailable results must remain unavailable. BCrypt NTSTATUS is retained directly.
Supplementary zero remains a returned zero requiring interpretation of that field.

Timing offsets: creation-return, counter-retrieval and output-drain offsets start
at invocation start; identity-verification duration and cleanup-completion/overall
before-serialization offsets start at harness entry. No absolute wall time or
physical source-age claim. The operator supplies start/end wall-time context.

STARTUPINFOEX handle-list permits only read-only NUL stdin and stdout/stderr pipe
write ends. Read ends, verified files, parent locks, evidence files and unrelated
inheritable handles are excluded. Attribute storage has native alignment, negotiated
bounded size and RAII deletion. Process/thread/pipe/file handles have unique owners.
No suspended process, new worker thread, descendants, enumeration or PID kill.
Immutable W2's reviewed source creates no child processes; this is not a process-tree
monitor. Owned child timeout/cleanup never touches an unrelated process.

Stdout cap 8,388,608 bytes; stderr cap 65,536 bytes. Fallible preallocation reserves
8,454,144 payload bytes total; each stream pump uses an 8,192-byte stack buffer, one
bounded available read per iteration. No read worker; PeekNamedPipe precedes sole
reader ReadFile. EOF is required. Additional parsed JSON allocations are bounded by
the stdout cap and serde_json's default recursion limit, not by the payload figure.
W2's native topology input is capped at 1 MiB; its JSON emits group membership plus
bounded scalar observations rather than native bytes. The 8 MiB output allowance is
conservative for the LCD's one-group/eight-logical topology and far exceeds its
observed few-kilobyte report. Very large other-device reports may exceed it and must
fail closed, never count truncated output as complete. This is LCD screening, not
unlimited topology support. Stderr is bounded separately and never silently dropped.
At excess, preserve the exact capped prefix, mark truncation, terminate if still
running; discard further drained bytes within the drain deadline. Reaching exactly
the cap alone is not truncation. Original bytes are saved even for invalid UTF-8,
malformed JSON, nonzero exit or forced termination. Never reconstruct W2 stdout.

Observation deadline 10 seconds, separate from inclusive 100 ms screening ceiling.
Crossing 100 ms does not terminate the child. Timeout/wait/output fault requests
TerminateProcess on the exact owned handle and observes confirmation up to 5 seconds.
Request and confirmation errors are distinct; unconfirmed cleanup records unknown
remaining children and cannot pass. Panic/error Drop makes an owned termination
attempt as fallback. No hard total guarantee for synchronous creation, filesystem,
crypto, pipe/native queries or exceptional cleanup. Drain after termination has a
separate one-second deadline; both EOFs and error-free, untruncated capture are
required. No unbounded drain task. Final counters from forced exit remain qualified
exceptional evidence, never successful physical screening.

New evidence directory is required before launch. `w2-stdout.bin`, `w2-stderr.bin`
and `resource.json` use create_new, refusing overwrite. IO/flush failures yield exit
74; partial files may remain and must be retained as failed evidence. JSON records
raw-output write failures if its own write succeeds; failure writing JSON is reported
on stderr and external exit 74. No absolute crash/durable-storage guarantee.

W2 validation checks actual nested schema/revision/target, fixed request source,
sequence, monotonic envelope/family/observation timing, Success/external/reported
exit 0, four ordered successful families, exact seven capabilities, Current views,
units, non-null observations, matching request/latest values and closed owner.
It relies on immutable W2's W1 semantic validation for measurement arithmetic; it is
not a duplicate provider. Synthetic fixture values are explicitly synthetic.

Harness exits: 0 complete mandatory raw evidence (budgets unevaluated), 64 invalid
CLI, 65 unsupported platform, 66 target verification failed/no launch, 70 launch,
observation, report or mandatory measurement incomplete, 74 evidence IO failure.
Help/version exit 0 without launch; empty/invalid CLI 64 without launch. Explicit
`measure <absolute-path> --evidence-dir <new-dir>` alone can launch fixed `--snapshot`.

Optional read-only `evaluate_resource.py` requires Python 3 and exactly five resource
JSON paths. It performs exact inclusive integer checks, rejects incomplete mandatory
evidence, separates engineering targets and supplementary concerns, preserves each
outlier and raw values. It never mutates input, selects thresholds, launches W2 or
declares P08/physical acceptance. Manual W3.1C review remains mandatory.
