$ErrorActionPreference = 'Continue'
$out = 'spikes\javac-out'
New-Item -ItemType Directory -Force -Path $out | Out-Null
$pass = 0; $fail = 0; $failed = @()
foreach ($tier in @('basic','classes','collections')) {
  Get-ChildItem "tests\$tier\*.java" | ForEach-Object {
    $log = & javac -d $out $_.FullName 2>&1
    if ($LASTEXITCODE -eq 0) { $pass++ } else { $fail++; $failed += $_.Name; Write-Output "FAIL $($_.Name): $log" }
  }
}
Write-Output "javac positive tiers: pass=$pass fail=$fail"
if ($fail -gt 0) { Write-Output ("failed: " + ($failed -join ', ')) }
# advanced: count files (diagnostic-expected; compile info only)
$adv = Get-ChildItem -Recurse -File tests\advanced\*.java
Write-Output "advanced files=$($adv.Count)"
