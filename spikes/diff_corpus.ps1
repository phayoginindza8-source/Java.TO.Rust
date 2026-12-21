$ErrorActionPreference = 'Continue'
$pass = 0; $fail = 0; $failed = @()
$tmpOut = "spikes\diff_stdout.txt"; $tmpErr = "spikes\diff_stderr.txt"
foreach ($tier in @('basic','classes','collections')) {
  Get-ChildItem "tests\$tier\*.java" | Sort-Object Name | ForEach-Object {
    $stem = $_.BaseName
    $out = "spikes\corpus-out\$stem"
    $blog = & cargo build -q --manifest-path "$out\Cargo.toml" 2>&1
    if ($LASTEXITCODE -ne 0) {
      $fail++; $failed += "$stem(build)"
      $errs = ($blog | Select-String -Pattern 'error(\[|:)' | Select-Object -First 3 | ForEach-Object { $_.Line.Trim() }) -join ' | '
      Write-Output "BUILDFAIL $stem : $errs"
      return
    }
    $exe = "$out\target\debug\$stem.exe"
    if (-not (Test-Path $exe)) { $exe = "$out\target\debug\$stem" }
    Start-Process -FilePath $exe -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow
    $r = (Get-Content $tmpOut -Raw)
    if ($null -eq $r) { $r = "" }
    Start-Process -FilePath "java" -ArgumentList @("`"$($_.FullName)`"") -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow
    $j = (Get-Content $tmpOut -Raw)
    if ($null -eq $j) { $j = "" }
    $rn = ($r -replace "`r`n", "`n") -replace "`r", "`n"
    $jn = ($j -replace "`r`n", "`n") -replace "`r", "`n"
    if ($rn.TrimEnd() -eq $jn.TrimEnd()) { $pass++ } else { $fail++; $failed += $stem; Write-Output "DIFFFAIL $stem java=[$($jn.Trim())] rust=[$($rn.Trim())]" }
  }
}
Write-Output "differential(stdout): pass=$pass fail=$fail"
if ($fail -gt 0) { Write-Output ("failed: " + ($failed -join ', ')) }
