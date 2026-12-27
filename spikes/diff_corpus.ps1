$ErrorActionPreference = 'Continue'
$pass = 0; $fail = 0; $failed = @()
$tmpOut = "spikes\diff_stdout.txt"; $tmpErr = "spikes\diff_stderr.txt"
foreach ($tier in @('basic','classes','collections')) {
  Get-ChildItem "tests\$tier\*.java" | Sort-Object Name | ForEach-Object {
    $stem = $_.BaseName
    $out = "spikes\corpus-out\$stem"
    $blog = & cargo build -q --manifest-path "$out\Cargo.toml" 2>&1
    if ($LASTEXITCODE -ne 0) {
      # build failure is a FAIL
      $fail++; $failed += "$stem(build)"
      $errs = ($blog | Select-String -Pattern 'error(\[|:)' | Select-Object -First 3 | ForEach-Object { $_.Line.Trim() }) -join ' | '
      Write-Output "BUILDFAIL $stem : $errs"
    } else {
      $exe = "$out\target\debug\$stem.exe"
      if (-not (Test-Path $exe)) { $exe = "$out\target\debug\$stem" }
      $rc = $null; $r = ""; $startOk = $true
      try {
        $rp = Start-Process -FilePath $exe -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow -PassThru -ErrorAction Stop
        $rc = $rp.ExitCode
        $r = (Get-Content $tmpOut -Raw); if ($null -eq $r) { $r = "" }
      } catch { $startOk = $false; Write-Output "STARTFAIL $stem rust-start: $($_.Exception.Message)" }
      $jc = $null; $j = ""
      if ($startOk) {
        try {
          $jp = Start-Process -FilePath "java" -ArgumentList @([char]34 + $($_.FullName) + [char]34) -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr -Wait -NoNewWindow -PassThru -ErrorAction Stop
          $jc = $jp.ExitCode
          $j = (Get-Content $tmpOut -Raw); if ($null -eq $j) { $j = "" }
        } catch { $startOk = $false; Write-Output "STARTFAIL $stem java-start: $($_.Exception.Message)" }
      }
      if (-not $startOk) {
        # start failure is a FAIL
        $fail++; $failed += "$stem(start)"
      } else {
        $rn = ($r -replace "`r`n", "`n") -replace "`r", "`n"
        $jn = ($j -replace "`r`n", "`n") -replace "`r", "`n"
        if ($rn.TrimEnd() -eq $jn.TrimEnd() -and $rc -eq $jc) { $pass++ }
        else {
          $fail++; $failed += $stem
          if ($rn.TrimEnd() -ne $jn.TrimEnd()) { Write-Output "DIFFFAIL $stem java=[$($jn.Trim())] rust=[$($rn.Trim())]" }
          if ($rc -ne $jc) { Write-Output "EXITFAIL $stem java-exit=$jc rust-exit=$rc" }
        }
      }
    }
  }
}
Write-Output "differential(stdout): pass=$pass fail=$fail"
if ($fail -gt 0) { Write-Output ("failed: " + ($failed -join ', ')) }
