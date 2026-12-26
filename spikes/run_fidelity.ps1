$ErrorActionPreference = 'Continue'
$pass = 0; $fail = 0
$tmpOut = "spikes\diff_stdout.txt"; $tmpErr = "spikes\diff_stderr.txt"
foreach ($f in (Get-ChildItem "tests\fidelity\*.java" | Sort-Object Name)) {
  $stem = $f.BaseName
  $out = "spikes\fidelity-out\$stem"
  $log = & target\debug\cli.exe $f.FullName -o $out --force 2>&1
  if ($LASTEXITCODE -ne 0) { $fail++; Write-Output "FID-TRANSLATE-FAIL $stem : $(($log | Select-Object -First 3) -join ' | ')"; continue }
  $blog = & cargo build -q --manifest-path "$out\Cargo.toml" 2>&1
  if ($LASTEXITCODE -ne 0) { $fail++; $errs = ($blog | Select-String -Pattern 'error(\[|:)' | Select-Object -First 2 | ForEach-Object { $_.Line.Trim() }) -join ' | '; Write-Output "FID-BUILDFAIL $stem : $errs"; continue }
  $exe = "$out\target\debug\$stem.exe"
  if (-not (Test-Path $exe)) { $exe = "$out\target\debug\$stem" }
  Start-Process -FilePath $exe -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow
  $r = (Get-Content $tmpOut -Raw); if ($null -eq $r) { $r = "" }
  $rerr = (Get-Content $tmpErr -Raw); if ($null -eq $rerr) { $rerr = "" }
  Start-Process -FilePath "java" -ArgumentList @("`"$($f.FullName)`"") -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow
  $j = (Get-Content $tmpOut -Raw); if ($null -eq $j) { $j = "" }
  $rn = (($r -replace "`r`n", "`n") -replace "`r", "`n").TrimEnd()
  $jn = (($j -replace "`r`n", "`n") -replace "`r", "`n").TrimEnd()
  if ($rn -eq $jn) { $pass++; Write-Output "FID-PASS $stem" }
  else { $fail++; Write-Output "FID-DIFFFAIL $stem`n  java=[$jn]`n  rust=[$rn]`n  rust-stderr=[$($rerr.Trim())]" }
}
Write-Output "fidelity: pass=$pass fail=$fail"
