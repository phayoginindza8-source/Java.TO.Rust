# Java.TO.Rust v0.00 — Gate 0-R Revision Report

Authorization: Gate 0-R only. Documentation only; no code, no
dependencies installed, no Gate 1 work, no invented results.
Plan: `gate-0-r-correction-plan.md` (same directory).
Source: `docs/architecture/independent-architecture-audit.md` §9.

## 1. The five corrections — before → after

### Correction 1 — DAG, signatures, owners (F-CRIT-01, F-HIGH-01/02/04, F-MED-01/02)
- **Before:** 8 crates, claimed DAG containing `cli→verifier→cli` and
  `semantic→compatibility→java_ir→semantic` cycles; all-or-nothing
  `java_ir::lower -> Result<_,Vec<_>>`; `compatibility::resolve` with no
  diagnostics channel; manifest/discovery/catalog ownerless; span types
  homed in `java_parser`.
- **After:** 8 stage crates + foundation crate `jtr_model` (types only:
  spans, diagnostics, `BuildModel`, catalog schemas, `ProjectContext`);
  DAG `jtr_model→java_parser→semantic→java_ir→compatibility→translator→
  rust_codegen→verifier`, `cli` composition-only (nothing depends on it).
  Uniform `*Outcome{partial, diagnostics}` signatures; owners assigned:
  discovery/path policy→`cli`, manifest parsing→`compatibility::manifest`,
  subset+stdlib catalog contents→`compatibility` (schema in `jtr_model`,
  composed by `cli`), `ProjectContext` threaded into `semantic`.

### Correction 2 — IR foundations (F-CRIT-02, F-HIGH-05)
- **Before:** vocabulary sketch; `IrMethod{name}` (no overload identity),
  no statement set, no erasure/bridges, no initializers order, `modifiers`
  = final/mutable only, undefined `error` sentinel vs pipeline ban.
- **After:** signature IDs + resolved call targets; type params/bounds at
  type+method level; recorded erasure + marked synthetic bridges; explicit
  `IrStmt` (try/catch/finally, both switch forms, throw); array
  create/access/length/initializer; ordered `initializers[]`; full
  modifiers; enum constants; sealed permits; `outer/is_static_nested`;
  annotations; `class_literal`; reserved `unsupported{feature}` nodes;
  `module_decl` AST node; slot flags + `type_id`s; span units (Unicode
  scalars) + provenance; NodeId diagnostic-only stability policy;
  single `schema_version` with reader-rejects-newer-major rule. Sentinel
  lifecycle: only in `complete:false` modules, never emitted (X-03).
  Catalog boundary: top-level + static-nested only; non-static inner and
  anonymous classes diagnosed.

### Correction 3 — Memory-model framing (F-CRIT-03)
- **Before:** A (arena, tracing mentioned in a footnote) vs B, prototype
  cases = cyclic/aliasing only; dispatch through erased handles undefined;
  arrays = bare `Vec`; try-with-resources described as RAII.
- **After:** A1 leak-slab vs B candidates; A2 tracing GC classified v2
  research (root enumeration without `unsafe` infeasible on current
  design, kept open by IR slot flags); §4.9 dispatch tables specified;
  `JavaArray<T>` identity wrapper + store checks; OD-02 prototype cases
  expanded (reentrancy, supertype/interface dispatch, covariant store,
  allocation loop, cause cycles) with pre-declared metrics; leak
  divergence declared known limitation with AC-V1-14 measuring case.
  **No model selected.**

### Correction 4 — Acceptance denominators + contradiction sweep (F-HIGH-06)
- **Before:** † thresholds over unfrozen corpus; package-level Tier 1;
  post-hoc normalization permitted; `cargo check` vs prose `cargo build`
  mismatch; no cap values; missing suites.
- **After:** frozen denominators — corpus minimums (basic/classes/
  collections ≥40 each, advanced ≥1 per excluded feature), feature IDs
  L-01…L-11/S-01…08 each ≥3 cases, Tier-1 **method-level inventory**
  (§1.3, unlisted = diagnosed), pre-registered normalization rule,
  **G0R-D1:** `cargo check` 100% modules + `cargo build` 100% binaries,
  frozen caps (8 MiB/file, 2M nodes, depth 512, 50 diags/file, 20k files,
  512 MiB), fuzz budgets (CI 10k / release 100k, 10 s/case), new
  AC-V1-1b/11/12/13/14. AC-V2 † remain proposed by design.

### Correction 5 — `java_compat` as real crate (F-HIGH-03)
- **Before:** string templates "emitted verbatim", untestable.
- **After:** real compilable/unit-tested workspace crate, vendored
  version-stamped into generated projects by `rust_codegen` (**G0R-D2**,
  closes OD-07).

**Gate 0-R decisions recorded:** G0R-D1 check+build (X-07) · G0R-D2
java_compat distribution (closes OD-07) · G0R-D3 embedded super-field +
dispatch tables (closes OD-05, X-12) · G0R-D4 exception hybrid channel,
owner `semantic` (narrows OD-04 to error-type shape, X-04/X-05).

## 2. Files changed

**Edited (living Gate 0 docs):** `crate-responsibility-matrix.md`,
`gate-0-architecture-report.md` (incl. new §11 language-version strategy:
Java feature-based catalog on 21 baseline, Rust edition 2021 + MSRV
policy), `translation-pipeline.md`, `java-parsing-ast-and-ir.md`,
`type-construct-and-memory-mapping.md`, `compatibility-and-build-systems.md`,
`diagnostics-verification-and-security.md`, `acceptance-criteria.md`,
`roadmap-and-unresolved-decisions.md`, `engineering-operations-plan.md`
(v0.00 exit line only), `bug-management-specification.md` (§3 vocabulary
only — process intact).
**Appended dispositions only (history preserved):**
`independent-architecture-audit.md`, `architecture-risk-register.md`,
`ir-capability-gap-analysis.md`, `memory-model-feasibility-review.md`,
`v1-v2-readiness-assessment.md`.
**Created:** `gate-0-r-correction-plan.md`, this report.
**Untouched:** `benchmarking-specification.md`,
`testing-and-quality-strategy.md`, all source dirs, root placeholders,
`.swarm\`. No directories added or reorganized.

## 3. Contradiction resolution matrix (X-01…X-12)

| ID | Resolution |
|---|---|
| X-01 | `jtr_model` + config types owned by `verifier`; DAG acyclic (matrix, Gate report §6) |
| X-02 | Uniform outcome structs; per-module lowering outcomes (matrix §2, pipeline §2, diagnostics §2) |
| X-03 | Sentinel confined to incomplete modules; translator refusal E0500s (IR rule 7) |
| X-04 | IR explicit-close normative; Drop only with equivalence proof (types §7.1, Gate report §4.4) |
| X-05 | G0R-D4 hybrid; `semantic` owns catch-scope annotation (types §7.1) |
| X-06 | Concurrency/reflection/records = E0200s (semantic); library APIs = E0400s (diagnostics §1, pipeline §3) |
| X-07 | G0R-D1 check-all + build-binaries (AC-V1-3, Gate report §2.4) |
| X-08 | UTF-16-view normative semantics; surrogate-split declared limitation (types §2); backing still OD-03 |
| X-09 | AST nodes for record/annotation/module-decl defined; whitelist + JTR-E02xx diagnosis (IR §2, acceptance §1) |
| X-10 | `--verify` opt-in defined as the execution boundary; default never invokes cargo/java (pipeline §1/§8, diagnostics §6) |
| X-11 | Gate report §9 + §4.3 references corrected (Task 7→types §5–6, Task 8→§7–8, Task 11→compat §7) |
| X-12 | G0R-D3 embedded super-field normative; OD-05 closed (types §4.3) |

## 4. Remaining unresolved decisions

OD-01 parser engine (Gate 1 spike; unaffected) · OD-02 memory model A1
vs B (Gate 1, expanded cases; A2 v2 track) · OD-03 String backing
(semantics frozen, backing open) · OD-04 error-type shape only (Gate 5) ·
OD-06 Gradle scope/eval (Gate 1 scope; v2.2 eval) · OD-08 array storage
detail (Gate 5; wrapper decided) · OD-09 overflow (recommendation stands,
ratify Gate 1) · OD-10 compat exception threading (Gate 6; hybrid channel
may constrain it) · OD-11 concurrency exclusion (decided, unchanged) ·
OD-12 IR serialization format (Gate 2). **Split-package→module mapping
policy** (readiness §4 early-finalize item) remains to freeze at Gate 1 —
recorded here so it is not lost; it needs no schema foundation today.
Rust MSRV concrete version ratified at v0.01 (strategy in Gate report §11).

## 5. Cross-reference validation (performed)

Greps over `docs/` for stale patterns (`E040x` as current code,
"semver-ish" as current design, "(÷)", "flattened or embedded", "§8–9",
"Ttask §9 compat", "depends on cli", "except via verifier", † on v1
criteria): all remaining hits are (a) preserved historical audit text,
(b) retirement notes, or (c) correct current references (types §7.1
exceptions). Acceptance preamble clarified (v2 † proposed by design).

## 6. Validation against Gate 0-R criteria

Eight stage-crate responsibilities documented ✓ (+foundation) · DAG
acyclic as written ✓ · IR foundations cover declared v1 catalog ✓ ·
memory alternatives + OD-02 explicit ✓ · v1 denominators frozen &
measurable ✓ · v2 scalability documented & intact ✓ · bug/testing/
benchmarking processes intact ✓ (benchmarking/testing docs untouched;
bug spec vocabulary-only touch) · audit history preserved ✓ ·
`.swarm\` preserved ✓.

## 7. Outstanding risks

R-01 OD-02 late-swap (prototype cases now expanded; residual Medium) ·
R-05 Tier-1 depth vs frozen inventory (inventory may prove optimistic at
Gate 1 corpus — threshold changes need decision records) · R-08 generics
soundness (bridges/erasure now specified, unproven) · R-12 exception
hybrid implementation complexity in `semantic` · split-package policy
deferred to Gate 1 (above) · surrogate-split String limitation (declared,
corpus-excluded). Full register: `architecture-risk-register.md` + Gate 0-R
update note appended there.

## 8. Independent re-review recommendations

1. Re-audit revised DAG + matrix signatures against pipeline/diagnostics
   for any residual cycle or channel mismatch (X-01/X-02 closure proof).
2. Verify IR §4 foundations against acceptance §1 feature-by-feature
   (each L-/S-feature has a representation + a diagnostic path) — checklist
   re-run of the gap-analysis table.
3. Challenge frozen denominators for deliverability (corpus minimums vs
   Tier-1 inventory size) *before* formal acceptance — this is the last
   cheap moment to adjust thresholds.
4. Confirm G0R-D1…D4 are acceptable closures/narrowings of OD-04/05/07/08
   or reopen explicitly.
5. Only on re-review pass: formally accept v0.00, then authorize Gate 1.

*Gate 0-R complete. Java.TO.Rust remains v0.00 pending formal acceptance.
Gate 1 has not started.*

---

## Gate 0-R2 Addendum (appended; Gate 0-R text above unchanged)

Independent review (`docs/architecture/independent-gate-0-r-review.md`)
returned ACCEPT WITH CONDITIONS with six documentation blockers.
Gate 0-R2 (documentation only) resolves all six: F-R2-01 IR sketch
completed (assignment/local-decl/call receiver+type_args/enum bodies,
generic-dispatch statement); F-R2-02 S-01…S-08 defined (acceptance §1);
F-R2-03 Tier-1 inventory corrected (append×8, explicit interface ops,
Arrays scope); F-R2-09 stale sweep at every cited location; F-R2-07
vendoring mechanics (embedded manifest, self-contained vendored
Cargo.toml, version stamp); F-R2-05 normalization-share rule (≤10% or
waiver, Gate 7 registry review). The four Gate 1 performance-baseline
measurements (UTF-16 helper allocations, dispatch-table overhead,
generic-method dispatch, reentrancy panic rates) are preserved as
explicit prototype requirements in types §6 + roadmap Gate 1.
Full six-item verification matrix and remaining-risk update:
`gate-0-r2-revision-report.md`, `architecture-risk-register.md`.
Gate 1 remains unauthorized. Project remains v0.00.
