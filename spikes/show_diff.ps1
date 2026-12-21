$lines = Get-Content spikes\diff_corpus.log
$lines | Select-Object -Last 3
Write-Output '--- failed stems ---'
$last = $lines | Select-Object -Last 1
Write-Output $last
