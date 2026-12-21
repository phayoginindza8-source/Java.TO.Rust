$ErrorActionPreference = 'Continue'
$manifestPath = 'tests\corpus-manifest.json'
$raw = [System.IO.File]::ReadAllBytes($manifestPath)
$sha = [System.Security.Cryptography.SHA256]::Create()
$hash = ($sha.ComputeHash($raw) | ForEach-Object { $_.ToString('x2') }) -join ''
Write-Output "manifest sha256: $hash"
$m = Get-Content $manifestPath -Raw | ConvertFrom-Json
$cases = @()
if ($m.cases) { $cases = $m.cases }
elseif ($m.tiers) {
  foreach ($t in $m.tiers) { if ($t.cases) { $cases += $t.cases } }
}
if (-not $cases -or $cases.Count -eq 0) {
  $cases = $m.PSObject.Properties | ForEach-Object { $_.Value } | Where-Object { $_ -is [System.Array] } | ForEach-Object { $_ }
}
Write-Output "cases found: $($cases.Count)"
$ok = 0; $bad = 0
foreach ($c in $cases) {
  $p = $c.path
  $expected = $c.sha256
  if (-not $p -or -not $expected) { continue }
  $full = Join-Path (Get-Location) ($p -replace '/', '\')
  if (-not (Test-Path $full)) { $bad++; Write-Output "MISSING $p"; continue }
  $b = [System.IO.File]::ReadAllBytes($full)
  $h = ($sha.ComputeHash($b) | ForEach-Object { $_.ToString('x2') }) -join ''
  if ($h -eq $expected.ToLower()) { $ok++ } else { $bad++; Write-Output "HASH-MISMATCH $p" }
}
Write-Output "hash check: ok=$ok bad=$bad"
