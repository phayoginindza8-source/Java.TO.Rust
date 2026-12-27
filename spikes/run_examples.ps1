$ErrorActionPreference = 'Continue'
$pass = 0; $fail = 0
$tmpOut = "spikes\diff_stdout.txt"; $tmpErr = "spikes\diff_stderr.txt"
foreach ($f in (Get-ChildItem "examples\java\*.java" | Sort-Object Name)) {
  $stem = $f.BaseName
  $out = "spikes\examples-out\$stem"
  $log = & target\debug\cli.exe $f.FullName -o $out --force 2>&1
  if ($LASTEXITCODE -ne 0) {
    $fail++; Write-Output "EX-TRANSLATE-FAIL $stem : $(($log | Select-Object -First 3) -join ' | ')"
  } else {
    $blog = & cargo build -q --manifest-path "$out\Cargo.toml" 2>&1
    if ($LASTEXITCODE -ne 0) {
      # build failure is a FAIL
      $fail++; Write-Output "EX-BUILDFAIL $stem"
    } else {
      $exe = "$out\target\debug\$stem.exe"
      if (-not (Test-Path $exe)) { $exe = "$out\target\debug\$stem" }
      $rc = $null; $r = ""; $startOk = $true
      try {
        $rp = Start-Process -FilePath $exe -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow -PassThru -ErrorAction Stop
        $rc = $rp.ExitCode
        $r = (Get-Content $tmpOut -Raw); if ($null -eq $r) { $r = "" }
      } catch { $startOk = $false; Write-Output "EX-STARTFAIL $stem rust-start: $($_.Exception.Message)" }
      $jc = $null; $j = ""
      if ($startOk) {
        try {
          $jp = Start-Process -FilePath "java" -ArgumentList @([char]34 + $($f.FullName) + [char]34) -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow -PassThru -ErrorAction Stop
          $jc = $jp.ExitCode
          $j = (Get-Content $tmpOut -Raw); if ($null -eq $j) { $j = "" }
        } catch { $startOk = $false; Write-Output "EX-STARTFAIL $stem java-start: $($_.Exception.Message)" }
      }
      if (-not $startOk) {
        # start failure is a FAIL
        $fail++
      } else {
        $rn = ($r -replace "`r`n", "`n") -replace "`r", "`n"
        $jn = ($j -replace "`r`n", "`n") -replace "`r", "`n"
        if ($rn.TrimEnd() -eq $jn.TrimEnd() -and $rc -eq $jc) { $pass++; Write-Output "EXAMPLE-PASS $stem" }
        else {
          $fail++
          if ($rn.TrimEnd() -ne $jn.TrimEnd()) { Write-Output "EXAMPLE-DIFFFAIL $stem java=[$($jn.Trim())] rust=[$($rn.Trim())]" }
          if ($rc -ne $jc) { Write-Output "EXAMPLE-EXITFAIL $stem java-exit=$jc rust-exit=$rc" }
        }
      }
    }
  }
}
Write-Output "examples: pass=$pass fail=$fail"
