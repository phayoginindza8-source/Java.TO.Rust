$ErrorActionPreference = 'Continue'
$cli = 'target\debug\cli.exe'
$diag = 0; $silent = 0; $silentList = @()
$files = @()
$files += Get-ChildItem "tests\advanced\*.java"
$files += Get-Item "tests\advanced\adv_jpms\module-info.java"
foreach ($f in ($files | Sort-Object FullName)) {
  $stem = $f.BaseName
  $out = "spikes\adv-out\$stem"
  $log = & $cli $f.FullName -o $out --force 2>&1
  if ($LASTEXITCODE -ne 0) { $diag++; Write-Output "DIAG $stem exit=$LASTEXITCODE : $(($log | Select-Object -First 2) -join ' | ')" }
  else { $silent++; $silentList += $stem; Write-Output "SILENT-PASS $stem" }
}
Write-Output "advanced: diagnostic=$diag silent-pass=$silent total=$diag+$silent"
if ($silent -gt 0) { Write-Output ("silent: " + ($silentList -join ', ')) }
