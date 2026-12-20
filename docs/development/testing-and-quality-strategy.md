# Java.TO.Rust — Testing and Quality Strategy (Audit 6E)

Gate 0 verification levels L0–L3 (`diagnostics…md` §5) are retained and
expanded. No test results exist yet; targets marked **[PROPOSED]** bind
only after ratification at their first milestone.

## 1. Test layers

| Layer | What | Where/how | Gate |
|---|---|---|---|
| Unit | parser-adapter node mapping; semantic resolution/typing cases; IR lowering per construct; compat-table completeness (every Tier-1 row resolves or diagnoses); translator policy units; codegen `syn` validity (parse emitted trees back) | per-crate tests, fixtures in-crate | every commit (with L0) |
| Golden | AST snapshots (parse-only), IR snapshots (semantic behavior), generated-Rust trees for `examples/`, report-JSON schema snapshots | committed goldens; change = linked record (AC-V1-6 operationalization) | every commit |
| Integration | end-to-end CLI on fixture projects: discovery, Maven multi-module, caps rejection, exit codes, output layout, determinism (run twice ⇒ byte-identical) | `tests/` fixtures via CLI tests | CI |
| Differential | Java oracle vs generated Rust: stdout/stderr bytes, exit status, artifact files; pre-registered normalization per case (no post-hoc reclassification — audit F-HIGH-06) | verifier L2, opt-in sandbox | nightly + release (L2) |
| Regression | one linked test per closed bug (`bug-management…md` §6) | cheapest layer capturing mechanism | with the fix |
| Property-based | (a) numeric-op model: generated arithmetic evaluator vs Java-semantics model over edge values (MIN, -1, shifts, NaN payloads — model encodes *specified* Java rules, not guesses); (b) name sanitization injectivity (no two Java names map to one Rust name); (c) IR invariants (typed-everywhere, spans present, signature ids resolve); (d) string helpers vs UTF-16 model | property tests with shrinking; seeds recorded | from v0.04 (IR invariants), v0.05 (others) |
| Fuzz | parser on mutated valid sources + random text (panic-free, caps honored); manifest/XML fuzzer; CLI path-input fuzzer. Crashes ⇒ JTR-BUGs with artifacts (§4 bug spec) | budget: **[PROPOSED]** fixed iterations per CI cycle + seed corpus; release runs larger budget (AC-V1-8 needs the number frozen Gate 1) | CI + release |
| Large-project | named licensed projects; L1 on all zero-diagnostic modules; manual-intervention accounting (AC-V2-2 definition work) | v2 phases; smoke subset at v1.00 if available | per release (L3) |
| Release qualification | full AC-V1 (later AC-V2) table evaluated with evidence links; security corpus; determinism; benchmark baselines current | v0.09 / v1.00 / v2.00 records | release gate |

## 2. Coverage policy

Feature coverage first: **[PROPOSED]** 100% of subset-catalog features
have ≥1 test at integration level or above (differential for semantics,
expected-diagnostic for exclusions — AC-V1-4); AST node-kind inventory
audit (readiness doc) runs in CI so untested node kinds cannot hide.
Code coverage is measured and trended from v0.02 but used diagnostically,
not as a gate number **[PROPOSED: no % gate in v0; revisit v0.06]** —
a coverage % gate before the catalog is frozen would optimize the wrong thing.

## 3. Differential-testing rules (tightening Gate 0 §4)

Normalization registry lives in corpus manifests, written *before* first
run of a case; changing a normalization entry requires a change record
citing why the Java/Rust difference is unspecified behavior (e.g. map
iteration order) — never "to make it pass". Registry shrinks over time
(AC-V2-5); entries that stop being needed are removed with evidence.
Identity-hash, wall-clock, unseeded-random outputs are excluded by
construction (cases must be seeded/deterministic), not normalized after
the fact. Sandbox rules per `diagnostics…md` §6 (opt-in, temp copies,
timeouts, argv-only process launch).

## 4. Quality gates summary

L0 goldens+units every commit · L1 `cargo check` on all modules +
`cargo build` on binary targets (G0R-D1, resolved) on all zero-diagnostic corpus
projects in CI · L2 differential nightly/release · L3 large-project per
release · security corpus + fuzz budget at release · benchmark
regression flags at milestone exits. A red gate blocks milestone exit
unless waived per acceptance §4 (published, time-boxed).

## 5. Test-data governance

Corpus cases carry: catalog feature id(s), expected outcome class
(full-translation / diagnostic-code / differential-with-normalization
ref), inputs/fixtures, Java version target. Cases are append-mostly;
deleting a failing case instead of fixing or waiving it is prohibited
without a decision record. External/licensed corpora stay out of the
repo tree (benchmark spec §3) with coordinate records only.
