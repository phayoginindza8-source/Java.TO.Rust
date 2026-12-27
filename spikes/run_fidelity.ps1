$ErrorActionPreference = 'Continue'
$pass = 0; $fail = 0
$tmpOut = "spikes\diff_stdout.txt"; $tmpErr = "spikes\diff_stderr.txt"
foreach ($f in (Get-ChildItem "tests\fidelity\*.java" | Sort-Object Name)) {
  $stem = $f.BaseName
  $out = "spikes\fidelity-out\$stem"
  $log = & target\debug\cli.exe $f.FullName -o $out --force 2>&1
  if ($LASTEXITCODE -ne 0) {
    $fail++; Write-Output "FID-TRANSLATE-FAIL $stem : $(($log | Select-Object -First 3) -join ' | ')"
  } else {
    $blog = & cargo build -q --manifest-path "$out\Cargo.toml" 2>&1
    if ($LASTEXITCODE -ne 0) {
      # build failure is a FAIL
      $fail++; $errs = ($blog | Select-String -Pattern 'error(\[|:)' | Select-Object -First 2 | ForEach-Object { $_.Line.Trim() }) -join ' | '
      Write-Output "FID-BUILDFAIL $stem : $errs"
    } else {
      $exe = "$out\target\debug\$stem.exe"
      if (-not (Test-Path $exe)) { $exe = "$out\target\debug\$stem" }
      $rc = $null; $r = ""; $rerr = ""; $startOk = $true
      try {
        $rp = Start-Process -FilePath $exe -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow -PassThru -ErrorAction Stop
        $rc = $rp.ExitCode
        $r = (Get-Content $tmpOut -Raw); if ($null -eq $r) { $r = "" }
        $rerr = (Get-Content $tmpErr -Raw); if ($null -eq $rerr) { $rerr = "" }
      } catch { $startOk = $false; Write-Output "FID-STARTFAIL $stem rust-start: $($_.Exception.Message)" }
      $jc = $null; $j = ""
      if ($startOk) {
        try {
          $jp = Start-Process -FilePath "java" -ArgumentList @([char]34 + $($f.FullName) + [char]34) -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow -PassThru -ErrorAction Stop
          $jc = $jp.ExitCode
          $j = (Get-Content $tmpOut -Raw); if ($null -eq $j) { $j = "" }
        } catch { $startOk = $false; Write-Output "FID-STARTFAIL $stem java-start: $($_.Exception.Message)" }
      }
      if (-not $startOk) {
        # start failure is a FAIL
        $fail++
      } else {
        $rn = (($r -replace "`r`n", "`n") -replace "`r", "`n").TrimEnd()
        $jn = (($j -replace "`r`n", "`n") -replace "`r", "`n").TrimEnd()
        if ($rn -eq $jn -and $rc -eq $jc) { $pass++; Write-Output "FID-PASS $stem" }
        else {
          $fail++
          if ($rn -ne $jn) { Write-Output "FID-DIFFFAIL $stem`n  java=[$jn]`n  rust=[$rn]`n  rust-stderr=[$($rerr.Trim())]" }
          if ($rc -ne $jc) { Write-Output "FID-EXITFAIL $stem java-exit=$jc rust-exit=$rc" }
        }
      }
    }
  }
}
Write-Output "fidelity: pass=$pass fail=$fail"
