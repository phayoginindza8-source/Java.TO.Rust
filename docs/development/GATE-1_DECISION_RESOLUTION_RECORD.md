# GATE-1_DECISION_RESOLUTION_RECORD — Java.TO.Rust v0.00

Owner authorization basis: owner task "Gate 1 Decision Resolution"
(adopt register recommendations; DEC-10 separately asked and answered).
Recorded decisions below are ADOPTED unless marked otherwise.
Gate 1 implementation remains unauthorized by this record.

## Pre-edit verification (this session)
Register `6D853A90…`, R2 plan `0E9E1491…`, planning package `0CDB1E1F…`,
closure `21F708FF…`, Cargo empty `E3B0C442…` — all match records.
No Git repository present; crates/tests/examples empty (0 files).

## Adopted decisions

| ID | Adopted option | Source recommendation | Dependencies | Reversible |
|---|---|---|---|---|
| DEC-01 | Lexicographic rubric: correctness gates (100% expanded-case differential pass per class; 0 spurious borrow panics) → divergence (allocation-loop workload W must complete within **1 GiB peak RSS**; OOM/abort or >1 GiB before completion = disqualifying; leak alone = documented limitation) → 4 performance baselines → pollution/LOC tie-break → portability/lock-in note. Workload W = frozen corpus allocation-loop case (iteration count fixed at freeze, DEC-02/03) | Register DEC-01 option (a); owner numeric choice 1 GiB (this task) | DEC-02/03 corpus; DEC-04 measurements | Record-versioned; post-run edits = new version only |
| DEC-02 | Corpus freeze-manifest schema as drafted in R2 plan F2 (16-field-style: ids/features/tier/java-version/source+fixture hashes/outcome class/normalization+pre-registration/oracle/count treatment+non-duplication/revision refs) | Register DEC-02 option (a) | Acceptance §1.4; baseline hashes | Yes, pre-freeze schema version |
| DEC-03 | Freeze sign-off authority = **Project Owner role** (no delegation recorded; owner may delegate later in writing) | Register DEC-03 option (a) as directed | DEC-02 | Prospective reassignment yes |
| DEC-04 | Benchmark protocol adopted: warm-up + ≥5 runs (dev), median/min/IQR-or-range, full env record incl. javac/java + parser engine/grammar identity; denominators enumerated | Register DEC-04 option (a); benchmarking §4–5 | OD-01 spike; corpus freeze | Yes for future spikes |
| DEC-05 | **Option A:** diagnose split packages across Cargo packages by default; explicit merge-mapping allowlist required. Pipeline mapping rule unchanged | Register DEC-05 Option A (recommended there, undecided then; adopted now) | Compat manifest model; before Gate 4 | Yes, pre-Gate-4 |
| DEC-06 | OD-06: static/declarative Gradle support only for v1; dynamic scripts diagnosed + user mapping file; no script execution; sandboxed eval remains v2.2 + security review | Register DEC-06 option (a) | Compatibility manifest parsing | Yes pre-implementation |
| DEC-07 | OD-09: always-wrapping arithmetic (Java observable parity) | Register DEC-07 option (a) | IR op annotations Gate 5 | Yes pre-Gate-5 |
| DEC-08 | Git initialization before implementation; initial committed state = accepted Gate 0 baseline + these decision/amendment records; `.swarm/` excluded | Register DEC-08 option (a) (recommended) | DEC-10 amendments executed first for clean initial tree | Repo removable; history value lost if deferred |
| DEC-09 | Dedicated `spikes/` tree, excluded from workspace default members | Register DEC-09 option (a) (recommended) | DEC-08 ignore rules | Yes |
| DEC-10 | **AUTHORIZED (amendments only):** execute R2 documentation amendments (planning-package rubric/schema/templates + revision report + baseline manifests). Explicitly does **not** authorize Gate 1 implementation, spikes, or corpus execution | Owner answer this task | DEC-01…09 records (this document) | n/a (authorization scope) |

## Non-decisions preserved
No accepted Gate 0 threshold, DAG, IR/C1 rule, AC-V1-12 deferral, or
historical record is altered by these adoptions. OD-02 100%/0-panic
values are Gate 1 prototype selection gates, not AC amendments.
AC-V1-14 leak case remains a known-limitation reproduction; the 1 GiB
envelope supplements it for prototype selection (workload W).

## Evidence status
No corpus, spike, benchmark, or freeze evidence exists yet; nothing
is marked frozen by this record. Next authorized steps (§4 of owner
task): execute DEC-10 amendments with before/after baseline manifests,
establish Git baseline (DEC-08), then stop — corpus/spikes/implementation
await separate Gate 1 implementation authorization.

*Decision record complete. Copilot verification to be requested separately.*
