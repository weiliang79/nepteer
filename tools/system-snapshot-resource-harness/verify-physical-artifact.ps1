$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path 'target/x86_64-pc-windows-msvc/release/nepteer-system-snapshot-resource-harness.exe').Path
$stage = 'target/w31a2-artifact'
if (Test-Path $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Path $stage | Out-Null
$bytes = [IO.File]::ReadAllBytes($exe)
if ([BitConverter]::ToUInt16($bytes,0) -ne 0x5a4d) { throw 'Missing MZ header' }
$pe = [BitConverter]::ToInt32($bytes,0x3c)
if ([BitConverter]::ToUInt32($bytes,$pe) -ne 0x4550 -or [BitConverter]::ToUInt16($bytes, $pe+4) -ne 0x8664) { throw 'Expected x64 PE' }
$mt = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/*/x64/mt.exe" | Sort-Object FullName -Descending | Select-Object -First 1
if (-not $mt) { throw 'Manifest extraction tool missing' }
& $mt.FullName "-inputresource:$exe;#1" "-out:$stage/harness.manifest"
if ($LASTEXITCODE -ne 0) { throw 'Manifest extraction failed' }
[xml]$manifest = Get-Content "$stage/harness.manifest" -Raw
$level = @($manifest.SelectNodes("//*[local-name()='requestedExecutionLevel']"))
if ($level.Count -ne 1 -or $level[0].level -ne 'asInvoker' -or $level[0].uiAccess -ne 'false') { throw 'Incorrect privilege manifest' }
$vswhere = "${env:ProgramFiles(x86)}/Microsoft Visual Studio/Installer/vswhere.exe"
$vs = & $vswhere -latest -property installationPath
$dumpbin = Get-ChildItem "$vs/VC/Tools/MSVC/*/bin/Hostx64/x64/dumpbin.exe" | Sort-Object FullName -Descending | Select-Object -First 1
if (-not $dumpbin) { throw 'Import inspection tool missing' }
$imports = & $dumpbin.FullName /imports $exe
if ($LASTEXITCODE -ne 0) { throw 'Import inspection failed' }
# Remove dumpbin's absolute executable path; retain full import evidence.
$imports | Where-Object { $_ -notmatch '^Dump of file ' } | Set-Content "$stage/imports.txt"
$text = $imports -join "`n"
foreach ($api in @('GetProcessTimes','QueryProcessCycleTime','K32GetProcessMemoryInfo','CreateProcessW','UpdateProcThreadAttribute','BCryptHash')) {
  if ($text -notmatch "\b$api\b") { throw "Required import missing: $api" }
}
$dlls = @($imports | ForEach-Object { if ($_ -match '^\s+([A-Za-z0-9_.-]+\.dll)\s*$') { $Matches[1] } } | Sort-Object -Unique)
foreach ($dll in $dlls) {
  if ($dll -notmatch '^(kernel32|psapi|ntdll|advapi32|bcrypt|userenv|ws2_32|dbghelp|ucrtbase|api-ms-win-[\w.-]+)\.dll$') { throw "Unreviewed DLL import: $dll" }
}
Copy-Item $exe "$stage/"
Copy-Item 'README.txt' "$stage/"
$notice = "W3.1A.2 standalone resource harness distribution notices`nThe exact original dependency license texts follow, retained from the historical investigation. serde_json and windows-sys now also support the standalone executable. Windows OS DLLs are not redistributed. Static CRT follows the Rust/MSVC toolchain distribution model; no project-wide backend rights clearance is implied. LICENSE-STATUS.md is the repository ledger; relative links there refer to the source repository.`n`n"
[IO.File]::WriteAllText((Join-Path (Resolve-Path $stage).Path 'THIRD-PARTY-NOTICES.txt'), $notice + [IO.File]::ReadAllText((Resolve-Path 'THIRD-PARTY-NOTICES.txt').Path), [Text.UTF8Encoding]::new($false))
Copy-Item '../../docs/LICENSES.md' "$stage/LICENSE-STATUS.md"
$inventory = cargo metadata --format-version 1 --locked --offline | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Dependency inventory failed' }
$inventory.packages | Where-Object source | Select-Object name,version,license | ConvertTo-Json | Set-Content "$stage/dependency-inventory.json"
Copy-Item 'physical/CONTRACT.md','physical/POLICY-V0.3.md','physical/W31B-PROCEDURE.md','evaluate_resource.py' "$stage/"
python -c "import json,tomllib,pathlib; p=pathlib.Path('Cargo.lock'); d=tomllib.loads(p.read_text()); pathlib.Path('target/w31a2-artifact/dependency-checksums.json').write_text(json.dumps([x for x in d['package'] if 'source' in x],indent=2))"
if ($LASTEXITCODE -ne 0) { throw 'Checksum inventory failed' }
# Release executable has no test environment seam or identity override.
foreach ($switch in @('--help','--version')) {
  & $exe $switch
  if ($LASTEXITCODE -ne 0) { throw 'Nonlaunching CLI failed' }
}
& $exe
if ($LASTEXITCODE -ne 64) { throw 'Empty CLI accepted' }
& $exe measure x --hash anything
if ($LASTEXITCODE -ne 64) { throw 'Identity override accepted' }
$env:NEPTEER_W31A2_MODE = 'valid'
$reject = 'target/release-rejection-' + $env:GITHUB_SHA
if (Test-Path $reject) { Remove-Item -LiteralPath $reject -Recurse -Force }
& $exe measure $exe --evidence-dir $reject
if ($LASTEXITCODE -ne 66) { throw 'Release fixture bypass / identity rejection failed' }
$r = Get-Content "$reject/resource.json" -Raw | ConvertFrom-Json
if ($null -ne $r.observation) { throw 'Identity failure launched target' }
Remove-Item Env:NEPTEER_W31A2_MODE
$ascii = [Text.Encoding]::ASCII.GetString($bytes)
foreach ($seam in @('NEPTEER_W31A2_MODE','injected_after_launch','NEPTEER_W31A2_SENTINEL')) {
  if ($ascii.Contains($seam)) { throw "Test-only seam in release: $seam" }
}
$identity = [ordered]@{
  schema = 'nepteer.w31a2-artifact.v1'; tree = (git rev-parse 'HEAD^{tree}'); revision = $env:GITHUB_SHA; run_id = $env:GITHUB_RUN_ID
  executable = 'nepteer-system-snapshot-resource-harness.exe'; architecture = 'x86_64-pc-windows-msvc'
  size_bytes = (Get-Item $exe).Length; sha256 = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
  execution_level = 'asInvoker'; ui_access = $false; imported_dlls = $dlls
  policy = 'nepteer.standalone-resource-screening.v0.3'; runtime = 'Windows 11 x64 OS DLLs; static CRT; optional evaluator requires Python 3'; live_acquisition_executed = $false; physical_acceptance = 'not_authorized_not_executed'
}
$identity | ConvertTo-Json -Depth 5 | Set-Content "$stage/artifact-identity.json"
Get-Content "$stage/artifact-identity.json"

$expected = @('nepteer-system-snapshot-resource-harness.exe','README.txt','CONTRACT.md','POLICY-V0.3.md','W31B-PROCEDURE.md','evaluate_resource.py','THIRD-PARTY-NOTICES.txt','LICENSE-STATUS.md','harness.manifest','imports.txt','dependency-inventory.json','dependency-checksums.json','artifact-identity.json') | Sort-Object
$actual = @(Get-ChildItem $stage -File | ForEach-Object Name | Sort-Object)
if (Compare-Object $expected $actual) { throw 'Unexpected standalone inventory' }
if (Get-ChildItem $stage -Directory) { throw 'Unexpected nested package' }
if ((Get-Item "$stage/THIRD-PARTY-NOTICES.txt").Length -lt 1000) { throw 'Missing notices' }
Get-ChildItem $stage | Select-Object Name,Length
