$ErrorActionPreference = 'Continue'
$files = @()
foreach ($tier in @('basic','classes','collections')) { $files += Get-ChildItem "tests\$tier\*.java" | Sort-Object Name }
Write-Output "corpus positive cases: $($files.Count)"
foreach ($f in $files) { & "spikes\od01-treesitter\target\debug\od01-treesitter.exe" $f.FullName 2>$null | Out-Null }
$runs = @()
for ($r = 1; $r -le 5; $r++) {
  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  foreach ($f in $files) { & "spikes\od01-treesitter\target\debug\od01-treesitter.exe" $f.FullName 2>$null | Out-Null }
  $sw.Stop(); $runs += $sw.Elapsed.TotalMilliseconds
  Write-Output ("run{0}: {1:N2} ms" -f $r, $sw.Elapsed.TotalMilliseconds)
}
$s = $runs | Sort-Object
Write-Output ("tree-sitter median={0:N2}ms min={1:N2}ms max={2:N2}ms runs=[{3}]" -f $s[2], $s[0], $s[4], (($runs | ForEach-Object { '{0:N2}' -f $_ }) -join ', '))
# error-recovery probe: malformed inputs
foreach ($name in @('tests\advanced\AdvLambda.java','tests\advanced\AdvThread.java')) {
  $o = & "spikes\od01-treesitter\target\debug\od01-treesitter.exe" $name 2>&1
  Write-Output "$name => $o"
}
