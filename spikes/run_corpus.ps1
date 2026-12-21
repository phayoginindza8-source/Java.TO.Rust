$ErrorActionPreference = 'Continue'
$cli = 'target\debug\cli.exe'
$mode = if ($args.Count -gt 0) { $args[0] } else { 'translate' }
$ok = 0; $fail = 0; $failed = @()
foreach ($tier in @('basic','classes','collections')) {
  Get-ChildItem "tests\$tier\*.java" | Sort-Object Name | ForEach-Object {
    $stem = $_.BaseName
    $out = "spikes\corpus-out\$stem"
    $log = & $cli $_.FullName -o $out --force 2>&1
    if ($LASTEXITCODE -eq 0) { $ok++ } else { $fail++; $failed += "$stem(exit=$LASTEXITCODE)"; Write-Output "TRANSLATE-FAIL $stem : $($log -join ' | ')" }
  }
}
Write-Output "translate: ok=$ok fail=$fail"
if ($fail -gt 0) { Write-Output ("failed: " + ($failed -join ', ')) }
