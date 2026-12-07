$ErrorActionPreference = 'Stop'
$e = Get-Content target/fixture-evidence.json -Raw | ConvertFrom-Json
# Preregistered method checks, not physical target acceptance or mutable resource budgets.
if ($e.reports.Count -ne 19) { throw 'Expected exactly 19 reviewed fixture children' }
foreach ($r in $e.reports) {
  foreach ($c in @($r.after_exit, $r.limited_after_exit)) {
    if ($null -eq $c.cpu.total.value -or $null -eq $c.cycles.value -or $null -eq $c.memory.peak_working_set.value) {
      throw 'Required counter not retrieved; inspect preserved raw evidence'
    }
    if ([UInt64]$c.memory.peak_working_set.value -eq 0) { throw 'Zero peak WS is insufficient evidence' }
  }
  if ($r.after_exit.memory.peak_working_set.value -ne $r.limited_after_exit.memory.peak_working_set.value) {
    throw 'Full/limited-handle peak differs after termination'
  }
  foreach ($field in @('user','kernel','total')) {
    if ($r.after_exit.cpu.$field.value -ne $r.limited_after_exit.cpu.$field.value) { throw 'CPU changed between retained handles' }
  }
  if ($r.after_exit.cycles.value -ne $r.limited_after_exit.cycles.value) { throw 'Cycles changed after termination' }
  if ($r.fixture -ne 'nonzero' -and $r.stderr -ne "W31A:stderr`n") { throw 'Controlled stderr not preserved' }
  if ($r.fixture -in @('minimal','memory_short') -and $r.stdout -notmatch 'W31A:done') { throw 'Controlled stdout missing' }
  if ($r.fixture -like 'cpu*' -and $r.stdout -notmatch 'W31A:cpu:[0-9]+') { throw 'CPU observable result missing' }
  if ($r.cleanup -ne 'termination_confirmed_owned_handle_released_on_drop') { throw 'Cleanup not confirmed' }
}
$minimal = @($e.reports | Where-Object fixture -eq 'minimal')
$baseline = ($minimal | ForEach-Object { [UInt64]$_.after_exit.memory.peak_working_set.value } | Measure-Object -Maximum).Maximum
foreach ($r in @($e.reports | Where-Object fixture -eq 'memory_short')) {
  if ([UInt64]$r.after_exit.memory.peak_working_set.value -lt $baseline + 8MB) {
    throw 'Released short-lived allocation high-water not convincingly observed'
  }
}
$memory = @($e.reports | Where-Object fixture -eq 'memory')[0]
$touched = $memory.in_flight[0].counters.memory
$released = $memory.in_flight[1].counters.memory
if ([UInt64]$touched.current_working_set.value -lt [UInt64]$released.current_working_set.value + 8MB) {
  throw 'Controlled release did not produce expected qualitative resident decrease'
}
if ([UInt64]$memory.after_exit.memory.peak_working_set.value -lt [UInt64]$touched.peak_working_set.value) {
  throw 'Retained lifetime peak lost'
}
$maxMinimalCycles = ($minimal | ForEach-Object { [UInt64]$_.after_exit.cycles.value } | Measure-Object -Maximum).Maximum
foreach ($r in @($e.reports | Where-Object fixture -eq 'cpu_long')) {
  if ([UInt64]$r.after_exit.cycles.value -le 2 * $maxMinimalCycles) { throw 'Finite CPU work not distinguished by cycles' }
}
foreach ($name in @('cpu','cycles','memory')) {
  if ($e.invalid_handle.$name.state -ne 'native_error' -or $null -ne $e.invalid_handle.$name.value) {
    throw 'Invalid-handle errors conflated with values'
  }
}
$assessment = [ordered]@{
  schema = 'nepteer.w31a-method-assessment.v1'
  revision = $env:GITHUB_SHA
  run_id = $env:GITHUB_RUN_ID
  runner_image = $env:ImageOS
  runner_image_version = $env:ImageVersion
  windows_version = [Environment]::OSVersion.Version.ToString()
  fixture_children = $e.reports.Count
  retained_peak_working_set = 'established_for_tested_runner_and_fixtures_not_universal_guarantee'
  limited_query_handle = 'validated_after_exit'
  cpu_5ms_target_10ms_ceiling = 'blocked_effective_precision_unestablished'
  cycles = 'supplementary_no_time_conversion'
  physical_readiness = 'blocked_no_physical_launcher_or_distribution'
  physical_target_executed = $false
}
$assessment | ConvertTo-Json | Set-Content target/method-assessment.json
$inventory = cargo metadata --format-version 1 --locked --offline | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Dependency inventory failed' }
$inventory.packages | Where-Object source | Select-Object name,version,license | ConvertTo-Json | Set-Content target/dependency-inventory.json
Get-Content target/method-assessment.json
