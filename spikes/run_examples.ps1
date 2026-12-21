$ErrorActionPreference = 'Continue'
$pass = 0; $fail = 0
$tmpOut = "spikes\diff_stdout.txt"; $tmpErr = "spikes\diff_stderr.txt"
foreach ($f in (Get-ChildItem "examples\java\*.java" | Sort-Object Name)) {
  $stem = $f.BaseName
  $out = "spikes\examples-out\$stem"
  $log = & target\debug\cli.exe $f.FullName -o $out --force 2>&1
  if ($LASTEXITCODE -ne 0) { $fail++; Write-Output "EX-TRANSLATE-FAIL $stem : $(($log | Select-Object -First 3) -join ' | ')"; continue }
  $blog = & cargo build -q --manifest-path "$out\Cargo.toml" 2>&1
  if ($LASTEXITCODE -ne 0) { $fail++; Write-Output "EX-BUILDFAIL $stem"; continue }
  $exe = "$out\target\debug\$stem.exe"
  if (-not (Test-Path $exe)) { $exe = "$out\target\debug\$stem" }
  Start-Process -FilePath $exe -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow
  $r = (Get-Content $tmpOut -Raw); if ($null -eq $r) { $r = "" }
  Start-Process -FilePath "java" -ArgumentList @("`"$($f.FullName)`"") -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow
  $j = (Get-Content $tmpOut -Raw); if ($null -eq $j) { $j = "" }
  $rn = ($r -replace "`r`n", "`n") -replace "`r", "`n"
  $jn = ($j -replace "`r`n", "`n") -replace "`r", "`n"
  if ($rn.TrimEnd() -eq $jn.TrimEnd()) { $pass++; Write-Output "EXAMPLE-PASS $stem" }
  else { $fail++; Write-Output "EXAMPLE-DIFFFAIL $stem java=[$($jn.Trim())] rust=[$($rn.Trim())]" }
}
Write-Output "examples: pass=$pass fail=$fail"
