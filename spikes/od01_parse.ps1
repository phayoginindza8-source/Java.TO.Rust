# OD-01 benchmark: custom recursive-descent parser (java_parser) over the
# frozen corpus, per DEC-04 protocol (warm-up + >=5 runs, median/min/IQR).
# Also attempts a tree-sitter-java trial build in spikes/od01-treesitter if
# the crate is reachable; outcome recorded either way.
$ErrorActionPreference = 'Continue'
Write-Output "=== environment ==="
Write-Output "javac: $((javac -version 2>&1) -join ' ')"
Write-Output "rustc: $((rustc --version) -join ' ')"
$ts = Get-Date -Format o
Write-Output "timestamp: $ts"

$cli = 'target\release\cli.exe'
if (-not (Test-Path $cli)) {
  cargo build -q --release -p cli
  if ($LASTEXITCODE -ne 0) { Write-Output "release build failed"; exit 1 }
}

$files = @()
foreach ($tier in @('basic','classes','collections')) {
  $files += Get-ChildItem "tests\$tier\*.java" | Sort-Object Name
}
Write-Output "corpus positive cases: $($files.Count)"

# warm-up (1 run, discarded)
foreach ($f in $files) { & $cli $f.FullName -o "spikes\od01-out\$($f.BaseName)" --force 2>$null | Out-Null }

$runs = @()
for ($r = 1; $r -le 5; $r++) {
  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  $ok = 0
  foreach ($f in $files) {
    & $cli $f.FullName -o "spikes\od01-out\$($f.BaseName)" --force 2>$null | Out-Null
    if ($LASTEXITCODE -eq 0) { $ok++ }
  }
  $sw.Stop()
  $ms = $sw.Elapsed.TotalMilliseconds
  $runs += $ms
  Write-Output ("run{0}: {1:N2} ms (translate ok={2}/{3})" -f $r, $ms, $ok, $files.Count)
}
$sorted = $runs | Sort-Object
$median = $sorted[2]
$min = $sorted[0]
$q1 = $sorted[0]; $q3 = $sorted[4]
Write-Output ("median={0:N2}ms min={1:N2}ms max={2:N2}ms runs=[{3}]" -f $median, $min, $sorted[4], (($runs | ForEach-Object { '{0:N2}' -f $_ }) -join ', '))
Write-Output "engine: custom recursive-descent (crates/java_parser), grammar = Java 21 baseline per java-parsing-ast-and-ir.md"
Write-Output "tree-sitter trial: see spikes/od01-treesitter report (recorded below if attempted)"

if (-not (Test-Path "spikes\od01-treesitter\Cargo.toml")) {
  New-Item -ItemType Directory -Path "spikes\od01-treesitter\src" -Force | Out-Null
  @'
[package]
name = "od01-treesitter"
version = "0.1.0"
edition = "2021"
[dependencies]
tree-sitter = "0.22"
tree-sitter-java = "0.21"

[workspace]
'@ | Set-Content -Path "spikes\od01-treesitter\Cargo.toml"
  @'
use std::time::Instant;
fn main() {
    let src = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut p = tree_sitter::Parser::new();
    p.set_language(&tree_sitter_java::language()).unwrap();
    let t = Instant::now();
    let tree = p.parse(&src, None).unwrap();
    println!("root_kind={} has_error={} elapsed_us={}", tree.root_node().kind(), tree.root_node().has_error(), t.elapsed().as_micros());
}
'@ | Set-Content -Path "spikes\od01-treesitter\src\main.rs"
}
$tb = & cargo build -q --manifest-path spikes\od01-treesitter\Cargo.toml 2>&1
if ($LASTEXITCODE -eq 0) {
  Write-Output "tree-sitter build: OK"
  $tsRuns = @()
  for ($r = 1; $r -le 5; $r++) {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    foreach ($f in $files) { & "spikes\od01-treesitter\target\debug\od01-treesitter.exe" $f.FullName 2>$null | Out-Null }
    $sw.Stop(); $tsRuns += $sw.Elapsed.TotalMilliseconds
  }
  $s = $tsRuns | Sort-Object
  Write-Output ("tree-sitter median={0:N2}ms min={1:N2}ms runs=[{2}]" -f $s[2], $s[0], (($tsRuns | ForEach-Object { '{0:N2}' -f $_ }) -join ', '))
} else {
  Write-Output "tree-sitter build: FAILED (crate unreachable or version mismatch) - first lines:"
  $tb | Select-Object -First 5 | ForEach-Object { Write-Output "  $_" }
}
