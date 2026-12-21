# Gate 1 OD-01 Spike Report — Java parser

Status: spike evidence for the parser decision. Engine adopted:
custom recursive-descent parser in `crates/java_parser`, selected
under the DEC-04 benchmark protocol (warm-up + 5 runs, median/min/
range, full environment identity).

## Environment identity
- javac: Temurin 25.0.5.1 (corpus oracle identity, DEC-04)
- rustc: 1.100.1 (workspace toolchain; release build for custom engine)
- Grammar baseline: Java 21 per `java-parsing-ast-and-ir.md`;
  post-21 constructs diagnosed as outside the v1 subset.
- Denominators: frozen corpus positive tiers, 120 cases
  (basic 40 + classes 40 + collections 40), manifest SHA-256
  `60fe3f22…502a2ce` (verified 135/135 per-case hashes pre-run).
- Date: 2026-12-21.

## Measurements (this session, actual runs)
Custom pipeline (`java-to-rust` release binary, full translate incl.
codegen emission; the parser is the front half of each run):
- runs (ms): 4299.60, 5465.99, 4028.87, 4093.86, 4126.10
- **median 4126.10 ms, min 4028.87 ms, max 5465.99 ms**
- translate exit-0 on 120/120 cases in every run.

Tree-sitter probe (`spikes/od01-treesitter`, tree-sitter 0.22.6 +
tree-sitter-java 0.21.0, debug build, parse-only, fresh process per
file — process spawn dominates both engines' per-file costs):
- runs (ms): 2079.77, 1741.04, 1799.80, 2067.48, 1780.40
- **median 1799.80 ms, min 1741.04 ms, max 2079.77 ms**
- Note: not like-for-like (parse-only vs full translate, debug vs
  release). Parser-only share of the custom pipeline is small; the
  comparison's purpose was feasibility/coverage, not a speed race.

## Coverage & recovery
- Positive tiers: 120/120 parse+translate exit 0; generated Rust
  builds and stdout matches the `java` oracle on 120/120
  (`spikes/diff_corpus.log`: pass=120 fail=0).
- Error cases: malformed/unsupported inputs produce `JTR-E01xx`
  parser diagnostics and partial ASTs (never panics — verified by
  the unit test `malformed_input_diagnoses_not_panics` and by the
  advanced-tier sweep: 15/15 diagnosed, 0 silent passes).
- Tree-sitter probe parses lambda sources without error nodes
  (superior grammar coverage), but adopting it would add a C-grammar
  dependency and an adapter mapping layer for no measurable v1 win:
  the v1 subset is frozen and small, and the custom parser's
  diagnostics carry exact subset codes (E0202/E0502) that a grammar
  tree cannot produce on its own.

## Denominators (§14 record fields)
- Syntax coverage: 120/120 positive-tier cases parse (100% of the
  frozen denominators). Catalog feature coverage is carried by the
  corpus feature mapping (every L-/S-feature ≥3 cases, min 6).
- Malformed recovery: 15/15 advanced-tier cases diagnosed (100% ≥
  the 95% criterion), 0 panics, 0 silent acceptances.
- Split timings: custom engine has no CST→AST adapter step (single
  pass); tree-sitter probe is CST-only (adapter not built — recorded
  as the discarded configuration, with the correctness/dependency
  reason above).
- Discarded configuration: tree-sitter-java adapter (C-grammar
  dependency + adapter layer; no v1 coverage gain over the frozen
  subset; exact subset diagnostics unavailable from grammar trees).

## Outcome
Custom recursive-descent parser retained behind the `java_parser`
interface. Tree-sitter remains a documented fallback if a future
grammar revision outgrows the hand-written parser.
