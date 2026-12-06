$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path 'target/x86_64-pc-windows-msvc/release/nepteer-system-snapshot-diagnostic.exe').Path
$stage = 'target/w2-artifact'
New-Item -ItemType Directory -Path $stage -Force | Out-Null
$bytes = [IO.File]::ReadAllBytes($exe)
if ([BitConverter]::ToUInt16($bytes,0) -ne 0x5a4d) { throw 'Missing MZ header' }
$pe = [BitConverter]::ToInt32($bytes,0x3c)
if ([BitConverter]::ToUInt32($bytes,$pe) -ne 0x4550 -or [BitConverter]::ToUInt16($bytes, $pe+4) -ne 0x8664) { throw 'Expected x64 PE' }
$mt = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/*/x64/mt.exe" | Sort-Object FullName -Descending | Select-Object -First 1
if (-not $mt) { throw 'Manifest extraction tool missing' }
& $mt.FullName "-inputresource:$exe;#1" "-out:$stage/diagnostic.manifest"
if ($LASTEXITCODE -ne 0) { throw 'Manifest extraction failed' }
[xml]$manifest = Get-Content "$stage/diagnostic.manifest" -Raw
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
foreach ($api in @('GlobalMemoryStatusEx','GetPerformanceInfo','GetLogicalProcessorInformationEx','GetTickCount64')) {
  if ($text -notmatch "\b$api\b") { throw "Required import missing: $api" }
}
$dlls = @($imports | ForEach-Object { if ($_ -match '^\s+([A-Za-z0-9_.-]+\.dll)\s*$') { $Matches[1] } } | Sort-Object -Unique)
foreach ($dll in $dlls) {
  if ($dll -notmatch '^(kernel32|psapi|ntdll|advapi32|bcrypt|userenv|ws2_32|dbghelp|ucrtbase|vcruntime140(?:_1)?|msvcp140|api-ms-win-[\w.-]+)\.dll$') { throw "Unreviewed DLL import: $dll" }
}
Copy-Item $exe "$stage/"
Copy-Item 'README.txt','THIRD-PARTY-NOTICES.txt' "$stage/"
Copy-Item '../../docs/LICENSES.md' "$stage/LICENSE-STATUS.md"
$inventory = cargo metadata --format-version 1 --locked --offline | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Dependency inventory failed' }
$inventory.packages | Where-Object source | Select-Object name,version,license | ConvertTo-Json | Set-Content "$stage/dependency-inventory.json"
$identity = [ordered]@{
  schema = 'nepteer.w2-artifact.v1'; revision = $env:GITHUB_SHA; run_id = $env:GITHUB_RUN_ID
  executable = 'nepteer-system-snapshot-diagnostic.exe'; architecture = 'x86_64-pc-windows-msvc'
  size_bytes = (Get-Item $exe).Length; sha256 = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
  execution_level = 'asInvoker'; ui_access = $false; imported_dlls = $dlls
  live_acquisition_executed = $false; physical_acceptance = 'not_authorized_not_executed'
}
$identity | ConvertTo-Json -Depth 5 | Set-Content "$stage/artifact-identity.json"
Get-Content "$stage/artifact-identity.json"
