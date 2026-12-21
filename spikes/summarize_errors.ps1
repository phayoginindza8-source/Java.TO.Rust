$t = Get-Content spikes\diff_corpus.log -Raw
$m = [regex]::Matches($t, 'error\[E\d+\]:[^\|]+')
$m | ForEach-Object { $_.Value.Trim() } | Group-Object | Sort-Object Count -Descending | Select-Object -First 80 | ForEach-Object { '{0,4} {1}' -f $_.Count, $_.Name }
Write-Output '--- cannot find / no method ---'
$n = [regex]::Matches($t, '(cannot find [^\|]+|no method named `[^\|]+|no function[^\|]+|cannot find value[^\|]+)')
$n | ForEach-Object { $_.Value.Trim() } | Group-Object | Sort-Object Count -Descending | Select-Object -First 40 | ForEach-Object { '{0,4} {1}' -f $_.Count, $_.Name }
