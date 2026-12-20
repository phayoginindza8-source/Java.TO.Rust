# Java.TO.Rust — Architecture Risk Register (v0.00 audit companion)

Qualitative ratings (High/Medium/Low) are audit judgments, not measured
probabilities. "Trigger" = observable early-warning signal.
Source: Gate 0 `roadmap…md` §4 risks retained/extended with audit findings
(`independent-architecture-audit.md` F-/X-ids).

| ID | Risk | Gate 0 / audit source | L×I | Mitigation (owner gate) | Trigger / early warning | Residual |
|---|---|---|---|---|---|---|
| R-01 | OD-02 memory model picked wrong; translator rewrite | Gate report §4.3; F-CRIT-03 | H×H | Expanded dual prototype incl. dispatch/reentrancy/array-store cases; policy isolation in `translator` (Gate 1) | Prototype must special-case >agreed threshold of corpus cases | Medium |
| R-02 | Scope creep toward "all of Java" | Roadmap §4; acceptance §1 | H×H | Versioned subset catalog as data (F-HIGH-04); new feature ⇒ catalog+corpus+diagnostics first (Gate 1 freeze) | Catalog diffs without corpus cases | Medium |
| R-03 | IR schema v1 freezes without signature/erasure/statement foundations | F-CRIT-02 | M×H | Essential-foundations expansion before schema freeze (Gate 0-R; freeze at Gate 5) | Translator needs facts IR lacks → reaches back into AST/semantic | Low after fix |
| R-04 | Dependency cycles coded literally (Rust rejects; late refactor) | F-CRIT-01 | M×M | `jtr_model` foundation + DAG (§2.3 audit) adopted at Gate 0-R, enforced by workspace build at Gate 2 | Any `use` of `cli` types below top layer | Low |
| R-05 | Tier-1 stdlib unbounded (package-level prose, no method inventory) | F-HIGH-06; compat §3 | H×M | Method-level Tier-1 inventory with per-API fidelity rows is a Gate 1 freeze artifact | Corpus passes while API rows missing | Medium |
| R-06 | Differential flakiness from nondeterminism; gates lose meaning | Roadmap §4; diagnostics §4 | M×H | Pre-registered per-case normalization registry; seeded `Random` replica (compat §3) (Gate 7) | Same case flips pass/fail across runs | Medium |
| R-07 | Gradle dynamic scripts: dependency model silently incomplete | Roadmap §4; OD-06 | H×M | Static-only v1 + explicit diagnostics + mapping file; sandboxed-eval design review before any v2 execution (v2.2) | Projects whose deps are computed, not declared | Medium (accepted v1) |
| R-08 | Generic bounds/erasure mistranslation breaks generated builds | Roadmap §4; types §4.8 | M×H | Semantic erasure extraction + bridge methods (IR foundations); heap-pollution diagnostics; L1 in CI (Gates 4–6) | `cargo check` failures concentrated in generic cases | Medium |
| R-09 | `RefCell`/arena borrow friction turns legal Java aliasing into runtime panics | types §6 (B row) | M×H | Reentrancy corpus in OD-02 prototype; translator extraction discipline specified before Gate 6 | Differential failures with borrow-panic signatures | Medium |
| R-10 | Leak-model divergence: unbounded-allocation programs exhaust memory where Java GC continues | types §6 footnote | M×M | Declare known limitation; measuring corpus case; tracing-GC research track for v2 (needs root flags now) | Loop-allocation case OOMs in generated Rust only | Medium (accepted, documented) |
| R-11 | `String` UTF-16 index semantics diverge (OD-03) | types §2; X-08 | M×M | Gate 1 prototype: UTF-16-view helpers vs diagnosed index APIs; `encode_utf16` hashing path for `String.hashCode` | String-index corpus cases need per-case exclusions | Medium |
| R-12 | Exception-channel mismatch observable: panic where Java `catch` would fire (or vice versa) | types §7.1; X-05 | M×H | Decide OD-04 with catch-scope analysis owner named (semantic marks catchable scopes; translator follows) (Gate 5) | Differential cases throwing RuntimeExceptions inside try | Medium |
| R-13 | Parser differential: our parser accepts what `javac` rejects (or crashes) | diagnostics §6 residual | M×M | Caps + mutation fuzzing AC-V1-8; AST node-kind inventory ⇒ every kind translated or diagnosed (Gate 3) | Fuzz panics; accepted-invalid corpus grows | Low–Med |
| R-14 | Generated-project build executes unexpected build.rs/proc-macros from dependencies | diagnostics §6 | L×H | No build.rs generation (v1 rule); path-only `java_compat` dep; `Cargo.lock` pinned; verifier sandbox (Gates 6–7) | Any non-path dependency appears in generated lockfile | Low |
| R-15 | Performance/memory blow-up on large projects (whole-program AST+IR retention) | compat §8 | M×M | Benchmark spec scaling cases (`benchmarking-specification.md`); per-module lowering/drop points designed at Gate 5 | Peak RSS superlinear in file count on scaling suite | Medium |
| R-16 | `java_compat` template rot: shipped templates diverge from tested code | F-HIGH-03 | M×M | Real workspace crate vendored at generation; compat version stamped (Gate 0-R) | L1 failures only in generated projects, never in workspace tests | Low after fix |

Review cadence: re-score at every milestone exit (see
`engineering-operations-plan.md`); a risk whose trigger fires becomes a
bug (JTR-BUG, `bug-management-specification.md`) or an OD update — never a
silent note. Minecraft validation, if ever run, is private and does not
alter these ratings or any release gate.

**Gate 0-R update (appended):** R-03/R-04 mitigations adopted in revised
specs (residual → Low pending re-review); R-16 mitigated by real
`java_compat` crate (G0R-D2); R-05 mitigated by frozen Tier-1 inventory
(acceptance §1.3, residual Medium); R-01/R-09/R-10 unchanged (OD-02 open,
expanded prototype cases adopted); R-15 unchanged. No risk closed by
documentation alone where a prototype/measurement is the mitigation.

**Gate 0-R2 remaining-risk update (appended):** Documentation risks from
the independent review are resolved (IR sketch completion F-R2-01,
S-group denominators F-R2-02, inventory F-R2-03, vendoring F-R2-07,
normalization-share F-R2-05, stale sweep F-R2-09) — residual Low,
pending expedited re-check. **Remaining substantive risks, unchanged in
kind:** R-01 OD-02 late-swap (Medium; mitigated only by Gate 1 prototype
incl. the four preserved performance-baseline measurements — UTF-16
helper allocations, dispatch-table overhead, generic-method dispatch,
reentrancy panic rates); R-08 generics soundness/bridges (Medium,
specified but unproven); R-09 RefCell reentrancy (Medium, B-conditional);
R-10 leak divergence (Medium, declared limitation + AC-V1-14);
R-05 Tier-1 depth (Medium-Low post-inventory); R-12 exception hybrid
complexity (Medium-Low). Split-package policy remains a Gate 1 freeze
item. No risk is scored closed on documentation alone.

**Gate 0-R3 reconciliation (appended; rows above preserved):**
- **R-05** (Tier-1 unbounded): score reconciled **Medium-Low → Low** for
  the *documentation/denominator* risk — frozen method inventory +
  defined S-01…S-08 groups + explicit interface ops (Gate 0-R2/R3) remove
  the unbounded-scope mechanism. Implementation-depth risk remains a
  Gate 6 delivery risk tracked by AC-V1-13 evidence, not this entry.
- **R-12** (exception-channel mismatch): score reconciled **Medium-Low →
  Low-Medium** — G0R-D4 hybrid + `semantic` catch-scope ownership removed
  the ambiguity that drove the original Medium; residual is implementation
  complexity of catch-scope annotation (Gate 4/5), observable via
  differential cases throwing RuntimeExceptions inside try blocks.
No other scores changed by R3; R-01/R-08/R-09/R-10 remain Medium pending
Gate 1 prototype evidence.
