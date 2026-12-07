# Proposed W3.1B procedure — NOT AUTHORIZED OR EXECUTED

Review the exact harness artifact, implementation and this plan after W3.1A.2 merge.
Obtain separate owner authorization before any measurement command below. No CPU
reference calibration is required. W3.1C independently assesses P08 afterwards.

Final reviewed harness source/run/artifact/ZIP/executable identities are supplied in
the W3.1A.2 delivery report and artifact-identity.json. Do not substitute a later build.
Verify the downloaded ZIP against the independently reviewed delivery SHA-256 before
extracting. The embedded record alone is not independent trust. Download the original
W2 artifact from run 47667704344 / artifact 15995002687, named
W2-system-snapshot-diagnostic-windows-x86_64-b41e1287a859bfdcb946138bba420d9232be05ca.
Its ZIP is 228681 bytes, SHA-256
a5889bd6535a7bbef95cdabdefa5c5699dcb9291415f3b8396df6ec71fc27447.
The operator supplies W2 separately; it is excluded from the harness artifact.

Use ordinary non-elevated Windows PowerShell 5.1 on Steam Deck LCD / Windows 11 x64.
Use trusted private local directories (no network share, untrusted writers or reparse
links), with enough space. Do not alter power plans/security/services or elevate.
Do not run W2 --help/--version/--snapshot as extra acquisition/measurement preparation.
Hashing and read-only inspection below do not execute it.

Set paths appropriate to your downloaded/extracted files (single-line commands):

```powershell
$HarnessZip = 'C:\Users\OWNER\Downloads\reviewed-harness.zip'
(Get-Item -LiteralPath $HarnessZip).Length
Get-FileHash -LiteralPath $HarnessZip -Algorithm SHA256
$W2Zip = 'C:\Users\OWNER\Downloads\original-W2.zip'
(Get-Item -LiteralPath $W2Zip).Length
Get-FileHash -LiteralPath $W2Zip -Algorithm SHA256
$Harness = 'C:\Private\Harness\nepteer-system-snapshot-resource-harness.exe'
$W2 = 'C:\Private\W2\nepteer-system-snapshot-diagnostic.exe'
(Get-Item -LiteralPath $Harness).Length
Get-FileHash -LiteralPath $Harness -Algorithm SHA256
(Get-Item -LiteralPath $W2).Length
Get-FileHash -LiteralPath $W2 -Algorithm SHA256
```

Compare harness ZIP/executable size/hash to delivery, and source/tree/run to the
reviewed artifact record. W2 must be 439296 bytes, executable SHA-256
d78c805a2073cfcdb7fab5da644ae0a902a838e217bcf256cfdb2ee8d3ad94a4,
reviewed source b41e1287a859bfdcb946138bba420d9232be05ca, target
x86_64-pc-windows-msvc. Stop on any mismatch. The harness also enforces identity.
Do not rebuild W2. No preliminary/superseded W2 or substitute is acceptable.

Prepare a NEW private evidence directory, retaining every independent observation:

```powershell
$Evidence = 'C:\Private\W31B-20261207-session01'
New-Item -ItemType Directory -Path $Evidence -ErrorAction Stop
$Admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$OS = Get-CimInstance Win32_OperatingSystem
[ordered]@{Device='Steam Deck LCD (owner attested)';Windows=$OS.Caption;Version=$OS.Version;Build=$OS.BuildNumber;Architecture=$OS.OSArchitecture;PowerShell=$PSVersionTable.PSVersion.ToString();Elevated=$Admin;Recorded=(Get-Date).ToString('o')} | ConvertTo-Json | Set-Content -LiteralPath "$Evidence\environment.json" -Encoding UTF8
```

If Elevated is true or environment is wrong, stop. In environment-notes.txt manually
record power source, desktop conditions, Nepteer running/not running, other active
monitoring tools, security prompts and material deviations from W3 (original W3:
plugged in, Nepteer not running, ordinary desktop responsive). No machine serials,
account names, full inventories, game titles or screenshots are needed. Copy the
reviewed harness artifact identity/policy and record ZIP/executable hashes privately.

Exactly five independent one-shot observations follow. Enter each command explicitly,
inspect its evidence and responsiveness, then wait approximately ten seconds at a
normal idle desktop before entering the next. Record actual timing/separation; no
cold-start requirement, cache manipulation, pressure, game, battery drain, polling,
sleep/resume, automatic loop or retry. Do not paste all five as an unattended script.

```powershell
$Start = (Get-Date).ToString('o'); & $Harness measure $W2 --evidence-dir "$Evidence\sample-01"; $Code = $LASTEXITCODE; [ordered]@{Id='sample-01';Command='fixed harness measure approved W2 --evidence-dir sample-01';Start=$Start;End=(Get-Date).ToString('o');HarnessExit=$Code} | ConvertTo-Json | Set-Content "$Evidence\sample-01-context.json" -Encoding UTF8
```

Inspect resource.json plus original w2-stdout.bin/w2-stderr.bin (UTF-8 text when
valid). Record responsiveness and any unusual pause/prompt in manual-observations.txt.
Apply the stop conditions below before continuing. Then explicitly enter, one at a
time with review/separation between commands:

```powershell
$Start = (Get-Date).ToString('o'); & $Harness measure $W2 --evidence-dir "$Evidence\sample-02"; $Code = $LASTEXITCODE; [ordered]@{Id='sample-02';Command='fixed harness measure approved W2 --evidence-dir sample-02';Start=$Start;End=(Get-Date).ToString('o');HarnessExit=$Code} | ConvertTo-Json | Set-Content "$Evidence\sample-02-context.json" -Encoding UTF8
```

```powershell
$Start = (Get-Date).ToString('o'); & $Harness measure $W2 --evidence-dir "$Evidence\sample-03"; $Code = $LASTEXITCODE; [ordered]@{Id='sample-03';Command='fixed harness measure approved W2 --evidence-dir sample-03';Start=$Start;End=(Get-Date).ToString('o');HarnessExit=$Code} | ConvertTo-Json | Set-Content "$Evidence\sample-03-context.json" -Encoding UTF8
```

```powershell
$Start = (Get-Date).ToString('o'); & $Harness measure $W2 --evidence-dir "$Evidence\sample-04"; $Code = $LASTEXITCODE; [ordered]@{Id='sample-04';Command='fixed harness measure approved W2 --evidence-dir sample-04';Start=$Start;End=(Get-Date).ToString('o');HarnessExit=$Code} | ConvertTo-Json | Set-Content "$Evidence\sample-04-context.json" -Encoding UTF8
```

```powershell
$Start = (Get-Date).ToString('o'); & $Harness measure $W2 --evidence-dir "$Evidence\sample-05"; $Code = $LASTEXITCODE; [ordered]@{Id='sample-05';Command='fixed harness measure approved W2 --evidence-dir sample-05';Start=$Start;End=(Get-Date).ToString('o');HarnessExit=$Code} | ConvertTo-Json | Set-Content "$Evidence\sample-05-context.json" -Encoding UTF8
```

Each sample must independently retain complete valid metrics and meet Version 0.3:
latency <=100000000 ns; user+kernel checked total <=500000 native 100 ns ticks;
cycles positive valid u64, no numerical ceiling; positive lifetime peak working set
<=16777216 bytes. Targets 50000000 ns / 250000 CPU ticks / 8388608 memory bytes are
desirable, not additional acceptance ceilings. Inclusive equality passes that check.
Never use means to conceal a violation. All five planned samples must be complete.

For an individual recorded sample, PowerShell can display exact integer values:

```powershell
$R = Get-Content -LiteralPath "$Evidence\sample-01\resource.json" -Raw | ConvertFrom-Json
$R.identity; $R.observation.termination; $R.observation.external_exit; $R.observation.diagnostic; $R.observation.capture; $R.observation.cleanup; $R.output_preservation
$R.observation.invocation_latency; $R.observation.counters.cpu; $R.observation.counters.cycles; $R.observation.counters.memory
```

Read metric states before comparing; null/missing/error is never zero. Keep counters
as decimal strings or UInt64, never Double/JavaScript Number. External and reported
W2 exit must agree at zero; report must be complete Success, seven Current
capabilities/four successful families, normal target termination and zero remaining
owned children confirmed. Captures and writes must be complete, untruncated.
Harness exit 0 alone is not a numerical pass. Returned-zero CPU with positive cycles
may satisfy coarse accounting screening with precision qualification; it never proves
zero consumption or actual CPU duration below 50 ms. Supplementary peak commit above
16 MiB or unavailable stays visible for owner review; it is not automatically a
mandatory failure. Current WS/private commit and all native errors remain evidence.

Stop further planned invocations for identity mismatch; wrong/elevated environment;
UAC/security prompt; launch/acquisition failure; invalid/missing required metric;
truncation/output validation/write failure; timeout/forced termination/unconfirmed
cleanup; mandatory ceiling violation; or desktop responsiveness problem. Preserve
all existing evidence and exact error/exit. Do not retry until a favorable result.
An interrupted plan is incomplete. Recovery or a repeat plan needs separate review.

After the final performed sample, record cleanup using resource.json's retained
owned-process result and a narrow read-only name check; do not kill arbitrary PIDs:

```powershell
Get-Process -Name 'nepteer-system-snapshot-diagnostic','nepteer-system-snapshot-resource-harness' -ErrorAction SilentlyContinue | Select-Object ProcessName,Id | Out-File "$Evidence\final-process-check.txt"
```

An empty name check supports absence at that instant, not attribution/security proof.
Any unexpected remaining process or uncertainty requires owner review; do not
reinterpret a termination request as confirmed cleanup. Record final responsiveness,
actual number of samples, failures/outliers/deviations and any interrupted plan.

Optionally, on a machine already having Python 3, run the packaged read-only evaluator
with the five explicit resource.json paths and save its JSON separately; no install
is needed for the harness and no extra measurement occurs:

```powershell
python 'C:\Private\Harness\evaluate_resource.py' "$Evidence\sample-01\resource.json" "$Evidence\sample-02\resource.json" "$Evidence\sample-03\resource.json" "$Evidence\sample-04\resource.json" "$Evidence\sample-05\resource.json" | Set-Content "$Evidence\derived-policy-screen.json" -Encoding UTF8
```

W3.1C must still inspect all original files and cannot rely on the utility alone.

Package only this private session directory, preserving original bytes. Review for
privacy before sharing privately for W3.1C; never automatically commit raw evidence:

```powershell
$Archive = 'C:\Private\W31B-20261207-session01-evidence.zip'
if (Test-Path -LiteralPath $Archive) { throw 'Choose a new archive name' }
Compress-Archive -LiteralPath $Evidence -DestinationPath $Archive -ErrorAction Stop
Get-FileHash -LiteralPath $Archive -Algorithm SHA256 | Out-File "$Archive.sha256.txt"
```

W3.1C reviews artifact/W2/policy identities and approval chronology, ordinary-user
physical context, every planned/actual observation and raw output/counter/error,
CPU precision, cycles, latency, resident versus committed memory, termination,
cleanup, responsiveness, privacy and deviations. Distinguish coarse standalone
screening from precise CPU duration and persistent production-provider overhead.
Only that independent assessment determines P08. Full W3 and W4 remain gated.
