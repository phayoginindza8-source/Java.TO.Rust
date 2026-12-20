# Java.TO.Rust — Versioned Roadmap and Unresolved Decisions (Task 15 support)

## 1. Gates to v1

| Gate | Deliverable | Exit evidence |
|---|---|---|
| **Gate 0** (this doc set) | Architecture + specs, OD log | docs reviewed; structure untouched |
| **Gate 0-R** (v0.00 revision) | Audit corrections 1–5 applied; denominators frozen; contradictions X-01…X-12 resolved | revision report (`gate-0-r-revision-report.md`); independent re-review |
| **Gate 1** Spikes & subset freeze | OD-01 parser spike; OD-02 memory-model prototype (A1 leak-slab vs Rc) on expanded cases (reentrancy, supertype dispatch, covariant store, allocation loop, cause cycles — types §6); OD-03 char/string prototype; baseline corpus at §1.4 minimums; subset catalog v1.0 already frozen at Gate 0-R (Gate 1 adds cases, may not lower AC thresholds) | spike reports with measured friction metrics **incl. the four preserved Gate 1 performance-baseline measurements (UTF-16 helper allocations, dispatch-table overhead, generic-method dispatch, reentrancy panic rates — types §6)**; corpus counts |
| **Gate 2** Skeleton | 8 stage crates + `jtr_model` foundation + real `java_compat` workspace crate compile; `cli` end-to-end on empty projects; diagnostics infra + exit codes; IR schema v0.1 + goldens harness | CI green; empty-project translation emits valid Cargo skeleton that passes `cargo check` |
| **Gate 3** Parser+AST | full subset syntax via chosen engine; recovery; AST goldens | AC-V1-8 fuzz preliminaries; parse corpus 100% |
| **Gate 4** Semantic | resolution, overloads, subset type checking, definite assignment | semantic diagnostics corpus; L0 goldens at IR boundary |
| **Gate 5** IR lowering | desugaring complete; IR schema v1.0 frozen | IR goldens for all basic+classes cases |
| **Gate 6** Translator + codegen + compat Tier 1 | OD-02/04 policies implemented; `java_compat` Tier 1; Cargo generation (single + Maven multi-module) | AC-V1-1/3/9 measurable on corpus |
| **Gate 7** Verifier + differential | L1/L2 harness, normalization catalog, sandbox | AC-V1-2/7 runs published |
| **Gate 8** Hardening to v1 | collections/generics/sealed completion, security corpus, docs (`README`), release report | all AC-V1 criteria green or waived per §acceptance-4 |
| **v1.0** | Functional Build release | — |

Feature additions after Gate 6 follow the subset catalog: new construct ⇒
catalog entry + corpus case + diagnostic tests before implementation.

## 2. v2 phases (Finished Build)

| Phase | Scope |
|---|---|
| v2.1 Breadth | Tier-2 stdlib, lambdas/streams subset, records, fuller pattern matching, test-source translation |
| v2.2 Scale | Gradle fidelity (OD-06 outcome), incremental/parallel analysis, large-project L3 corpus, JPMS |
| v2.3 Concurrency | monitor/`synchronized` model, concurrent collections, deterministic thread differential testing |
| v2.4 Verification | expanded normalization-free differential coverage, benchmark envelope (AC-V2-6), security re-audit (AC-V2-7) |

Permanent non-goals (documented, diagnosed): JNI/native interop fidelity,
Java serialization wire-compatibility, AWT/Swing, classloader semantics.

## 3. Unresolved decisions log (OD-01…OD-12)

Nothing below is assumed by the specifications; each spec section depending
on an OD names it. "Decide by" = latest gate by which the spike/prototype
must conclude.

| ID | Decision | Options | Current recommendation | Decide by | Blocks |
|---|---|---|---|---|---|
| OD-01 | Parser engine | tree-sitter-java+adapter vs custom RD | tree-sitter (spike) | Gate 1 | Gate 3 |
| OD-02 | Memory model | A1 leak-slab vs `Rc<RefCell>` (A2 tracing = v2 track; see memory review) | dual prototype on expanded cases (types §6), metrics pre-declared | Gate 1 | Gates 6 (policy); IR slot flags/type-ids already in schema |
| OD-03 | `String`/`char` representation | UTF-8 `String`+`u16` char vs UTF-16 backing | backing open; UTF-16-view index semantics normative (Gate 0-R) | Gate 1 | compat string helpers |
| OD-04 | Exception error-type shape | `Box<dyn Throwable>` vs per-method enum (hybrid channel **decided G0R-D4**: declared/caught→Result; VM-thrown panic only when uncatchable; owner `semantic`) | decide shape at Gate 5 | Gate 5 | translator signatures |
| OD-05 | Inheritance lowering shape | ~~flattened vs embedded~~ | **Closed Gate 0-R (G0R-D3): embedded super-field + delegation + dispatch tables** (types §4.3/§4.9) | — | codegen shapes |
| OD-06 | Gradle support scope | static declarative-only (v1) vs sandboxed script eval (v2) | static-only v1; v2 needs security review | Gate 1 (scope), v2.2 (eval) | dependency model |
| OD-07 | `java_compat` distribution | ~~templates vs published crate~~ | **Closed Gate 0-R (G0R-D2): real workspace crate, vendored version-stamped at generation** | — | generated project layout |
| OD-08 | Array storage | `Vec<T>` vs `Box<[T]>` inside `JavaArray<T>` wrapper | wrapper (identity/clone/store-check) decided Gate 0-R; storage detail Gate 5 | Gate 5 | compat collection APIs |
| OD-09 | Overflow policy default | always-wrapping vs debug-panic/release-wrap | always-wrapping (observable Java parity) | Gate 1 | IR op annotations |
| OD-10 | Checked-exception threading through compat APIs | compat fns return `Result` vs panic-only subset | `Result` where Java declares `throws`; else panic-path | Gate 6 | Tier-1 table rows |
| OD-11 | Concurrency in v1 | excluded vs minimal `synchronized`→Mutex | excluded (diagnostic) | Gate 0 ✓ (recorded exclusion) | subset catalog |
| OD-12 | IR debug serialization format | RON vs JSON vs bincode | RON (human-diffable goldens) | Gate 2 | golden tests |

## 4. Principal risks (register)

| Risk | Impact | Mitigation in plan |
|---|---|---|
| OD-02 wrong choice discovered late | translator rewrite | Gate 1 dual prototype; policy isolation (pipeline §2) |
| Scope creep to "all of Java" | v1 never ships | subset catalog + honesty rule (AC-V1-4) |
| Differential corpus flakiness (nondeterminism) | gates lose meaning | normalization catalog §4 diagnostics doc |
| Gradle dynamic scripts in real projects | dependency model incomplete | diagnostic + mapping file; v2.2 phase |
| Generated-code compile failures from generic bounds mistranslation | AC-V1-3 red | semantic-side bound extraction; heap-pollution diagnostics; L1 in CI |

## 5. Gate 0 completion statement

This roadmap, with the architecture report, crate matrix, pipeline spec,
and the five specification documents, constitutes the Gate 0 deliverable:
architecture report ✓ · crate responsibility matrix ✓ · translation
pipeline specification ✓ · compatibility strategy ✓ · versioned roadmap
with unresolved decisions ✓. No implementation has begun.
**Gate 0-R update:** audit corrections 1–5 applied (see
`gate-0-r-revision-report.md`); OD-05/OD-07 closed, OD-04/OD-08 narrowed,
all other ODs preserved. Java.TO.Rust remains v0.00 pending formal
acceptance; Gate 1 not started.
**Gate 0-R3 status:** Gate 0-R2 complete; Gate 0-R3 errata applied
(`gate-0-r3-revision-report.md`), pending independent re-review and
formal v0.00 acceptance. Gate 1 remains unauthorized and unstarted.
