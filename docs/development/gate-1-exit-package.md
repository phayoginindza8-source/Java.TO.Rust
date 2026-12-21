# Gate 1 Exit Package — Java.TO.Rust

Status: Gate 1 exit evidence assembly. Gate 0 architecture, DAG,
frozen thresholds, and historical records are preserved unchanged.
This package records evidence only; it does not amend any accepted
Gate 0 decision.

## 1. Corpus freeze (DEC-02/DEC-03)
- Manifest `tests/corpus-manifest.json`, schema
  `jtr-corpus-manifest/1`, SHA-256
  `60fe3f222cf34c92f6c4a44140878b59580f96c3b495076909d57fb1b502a2ce`.
- 135 cases: basic 40, classes 40, collections 40, advanced 15.
- Per-case SHA-256 verified: 135/135 match (this session,
  `spikes/verify_manifest.ps1`).
- javac (Temurin 25.0.5.1) compile of positive tiers: 120/120.
- Freeze record: `gate-1-corpus-freeze-record.md`.
- Normalization registry: empty at freeze; no post-hoc
  reclassification performed.

## 2. Spike evidence (DEC-01/DEC-04/DEC-09)
- OD-01 parser: `gate-1-od01-spike-report.md` — custom
  recursive-descent retained; DEC-04 protocol (warm-up + 5 runs,
  median/min/range, environment identity recorded).
- OD-02 memory model: `gate-1-od02-spike-report.md` — model B
  selected under the DEC-01 lexicographic rubric (correctness gates
  → 1 GiB divergence envelope → performance baselines → pollution
  tie-break). Cycle leak published as known limitation (AC-V1-14).
- OD-03 strings: `gate-1-od03-spike-report.md` — UTF-8 backing +
  UTF-16 view; surrogate-split documented limitation.
- Spike artifacts under `spikes/` (DEC-09), excluded from workspace
  default members.

## 3. Decision consistency (DEC-01…DEC-10)
Adopted values as recorded in `GATE-1_DECISION_RESOLUTION_RECORD.md`
and verified in `GATE-1_DECISION_RESOLUTION_VERIFICATION.md`:
DEC-01 1 GiB envelope · DEC-02 manifest schema · DEC-03 Project Owner
freeze authority · DEC-04 benchmark protocol · DEC-05 split-package
Option A (deadline: before Gate 4; recorded here as adopted, not yet
needed) · DEC-06 static-only Gradle v1 · DEC-07 always-wrapping
arithmetic · DEC-08 Git init · DEC-09 `spikes/` · DEC-10
amendments-only authorization (executed; see
`gate-1-amendment-execution-report.md`).
No v1 threshold, DAG edge, or IR/C1 rule was altered.

## 4. Implementation verification (this package's run)
- Workspace unit tests: 17 tests pass
  (jtr_model 2, java_parser 3, compatibility 3, verifier 2,
  rust_codegen 1, java_compat 6).
- Positive tiers translate exit-0: 120/120 (`spikes/run_corpus.ps1`).
- Generated-Rust builds + stdout differential vs `java`
  (`spikes/diff_corpus.ps1`, stdout-only compare, CRLF-normalized):
  **pass=120 fail=0** (`spikes/diff_corpus.log`).
- Advanced tier: 15/15 diagnosed, 0 silent passes, 0 panics
  (`spikes/check_advanced.ps1`).
- Golden examples: 4/4 (`spikes/run_examples.ps1`);
  `examples/expected_rust/` holds the verified generated sources.

## 5. Known limitations (published, not waived silently)
- Object cycles leak under model B (AC-V1-14 documented divergence).
- String surrogate-split ranges panic (OD-03 limitation).
- Return/break/continue crossing try-catch closures are diagnosed
  best-effort (JTR-E0503) rather than fully lowered.
- Instance initializer blocks are not applied in `new_default`
  (field initializers are).
- Exact-code diagnostics per advanced case are verified at the
  Gate 7 differential level; Gate 1 records diagnosis presence.

## 6. Hash integrity
- Corpus manifest SHA-256 above (pre-execution freeze).
- Per-case sources re-hashed this session: 135/135.
- Gate 0 prospective baseline (`GATE-0_PROSPECTIVE_BASELINE.md`)
  unchanged by this package.

## 7. Next steps (not claimed here)
Full v1 waves (verifier differential depth, AC-V1-5…14 suites,
README/API docs completion) and, only after a frozen v1.0 candidate
exists, independent read-only external reviews.
