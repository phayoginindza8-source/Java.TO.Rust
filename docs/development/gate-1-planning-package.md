# Java.TO.Rust — Gate 1 Planning Package (preparation only)

Status: planning documentation. Gate 1 implementation is **not**
authorized by this package; entry requires formal Gate 0 owner
acceptance + separate Gate 1 authorization + pre-Gate-1 baseline
refresh (prospective baseline procedure, `GATE-0_PROSPECTIVE_BASELINE.md` §4)
+ owner decision on Git initialization.

## 1. Objectives & scope (Gate 1 = spikes & freeze, per roadmap)
1. **OD-01 parser spike:** tree-sitter-java adapter vs custom recursive
   descent against the frozen v1 subset catalog; timed, measured.
2. **OD-02 memory-model dual prototype:** A1 leak-slab vs
   `Rc<RefCell>` over expanded cases (cyclic graph, aliasing,
   reentrant mutation, supertype/interface dispatch incl. generic
   methods, covariant array store, unbounded-allocation loop,
   exception cause cycles), scored on pre-declared metrics incl. the
   four preserved performance baselines (UTF-16 helper allocations,
   dispatch-table overhead, generic-method dispatch, reentrancy
   panic rates). Throwaway prototypes; artifact location decided at
   Gate 1 entry (not in production crates).
3. **OD-03 string/char prototype:** UTF-16-view helpers vs diagnosed
   index APIs; `JavaChar(u16)` semantics; surrogate-split limitation.
4. **Baseline corpus:** build `tests/{basic,classes,collections}` to
   acceptance §1.4 minimums (≥40 each, ≥3 per L-/S-feature, advanced
   ≥1 per excluded feature) with manifests + pre-registered
   normalization; add AC-V1-12 switch/yield cases as *specifications*.
5. **Freeze decisions:** subset catalog v1.0 (already frozen Gate 0-R;
   Gate 1 adds cases only), split-package→module mapping policy,
   OD-06 Gradle v1 scope confirmation, OD-09 overflow ratification.
Out of scope for Gate 1: production pipeline implementation (Gate 2+),
any feature beyond the frozen catalog, corpus execution claims.

## 2. Architecture dependencies
Frozen DAG: `jtr_model → java_parser → semantic → java_ir →
compatibility → translator → rust_codegen → verifier`, `cli` root.
Gate 1 artifacts must not create upward dependencies; spike code
validates OD-01/02/03 choices against these boundaries (parser adapter
lives behind `java_parser` interface; memory prototypes behind
translator policy types).

## 3. Crate responsibilities in Gate 1
`jtr_model` (types/caps/catalog schemas — used by spikes),
`java_parser` (OD-01 spike + adapter prototype), `semantic`
(catalog consumption shape only), `java_ir` (slot/type-id flags
already in schema — prototype must exercise them), `compatibility`
(Tier-1 inventory rows as data; manifest model shape), `translator`
(OD-02 prototype policies A1/B behind policy interface),
`rust_codegen` (none/Gate 2), `verifier` (none/Gate 7; corpus manifest
format defined now), `cli` (spike harness entry points only).
Plus real `java_compat` workspace crate: created at Gate 2 skeleton;
Gate 1 defines its vendoring manifest format (compat §2 as revised).

## 4. Java coverage & Rust compatibility
Java: feature-ID catalog L-01…L-11/S-01…S-08 (acceptance §1) on a
Java 21 grammar baseline; post-21 → unsupported-node diagnostics;
per-project `--java-version` gating. Rust: generated projects edition
2021, stable-only features, no generated `unsafe`/build.rs; translator
pins `syn`/`prettyplease` + declares MSRV (ratified at v0.01) tested
on MSRV + current stable; long-term evolution via major-version
decisions + changelog (Gate report §11).

## 5. Testing & verification strategy (Gate 1 slice)
Corpus manifests frozen before execution claims; spike exit criteria
measured (parser coverage/recovery ≥95% corpus error cases per IR doc
§1; memory metrics §1.2 above); no differential claims until Gate 7;
fuzz budgets (AC-V1-8) apply from Gate 3. Gate 5 corpus cases remain
specifications until Gate 5/7 (remediation §C).

## 6. Performance & correctness considerations
Preserved baselines measured in prototypes (allocations, dispatch
overhead, generic dispatch, reentrancy panics); benchmark spec
protocol (medians, environment records, no invented numbers);
correctness gates L0→L2 per testing strategy; numeric fidelity edges
(AC-V1-7 list) designed into corpus from the start.

## 7. Failure handling & diagnostics
Uniform `*Outcome` signatures; code ranges E01xx–E06xx per owner;
exit codes 0–4; unsupported → exact-code diagnostics (AC-V1-4);
caps frozen (diagnostics §6); security boundaries (no execution of
input, sandboxed verifier only) apply to spikes with untrusted inputs.

## 8. Dependency policy
Translator fetches nothing at runtime; spike dependencies (e.g.
tree-sitter grammar crate) pinned by version+hash in workspace
lockfile and justified in spike report; generated projects depend
only on vendored `java_compat`; no automatic Java→Cargo dependency
mapping (explicit rows only).

## 9. Documentation requirements
Spike reports filed per OD with measured data; catalog/corpus changes
machine-readable (feature IDs); architecture changes via decision
records citing OD/FEAT IDs; baseline refreshed at Gate 1 exit.

## 10. Milestones & acceptance criteria (Gate 1 exit)
Entry: Gate 0 formally accepted; baseline refreshed; Git decision
recorded; spike artifact location decided. Exit: OD-01/02/03 decided
with measured evidence; corpus §1.4 minimums met; split-package +
Gradle-scope + overflow decisions recorded; spike reports reviewed;
no production functionality claimed. (Full v1 roadmap: roadmap §1.)

## 11. Risks & unresolved questions
OD-02 late-swap (mitigated by dual prototype); OD-01 adapter churn;
Tier-1 inventory depth vs corpus minimums; sealed-pattern interplay
(default-required rule); String surrogate-split limitation;
yield-through-finally lowering correctness (Gate 5/7 corpus).
Open beyond Gate 1: OD-04 shape (Gate 5), OD-08 storage (Gate 5),
OD-10 (Gate 6), OD-12 (Gate 2), MSRV concrete version (v0.01).

## 12. OD-02 decision rubric & ratification record (Gate 0-R4 closure amendment; DEC-01 adopted)
Lexicographic selection, pre-declared before prototypes run:
(1) correctness gates — 100% expanded-case differential pass per case
class and **0 spurious borrow panics** on legal reentrancy cases;
(2) divergence — allocation-loop workload W (frozen corpus case,
iteration count fixed at freeze) must complete within **1 GiB peak
RSS**; OOM/abort or exceeding before completion disqualifies; leak
alone is a documented limitation (AC-V1-14 unchanged, supplemented
not reinterpreted); (3) four preserved performance baselines
(UTF-16 allocations, dispatch overhead, generic dispatch, reentrancy
panic rates) by median under the ratified protocol (§13);
(4) signature-pollution/LOC recorded, tie-break only;
(5) portability/lock-in + migration-cost note.
**Ratification record** (separate artifact, owner-signed, dated,
hashed, pre-dating runs): envelope value/unit/workload/completion
criterion, gates above as ratified or amended, tie-break order,
divergence + Gate 6 preconditions, follow-up debt/limitations.
Post-run edits create a new record version only. These are Gate 1
prototype selection criteria, not amendments to AC-V1 thresholds.

## 13. Corpus freeze manifest schema & procedure (DEC-02 adopted)
Per-case fields: `case_id, feature_ids[], tier/path, java_version,
source_sha256[], fixture_sha256[] + fixture hashes,
expected_outcome_class (translate-clean | exact-diagnostic-code |
differential | diagnostic-only), normalization (entry|null) +
preregistration {timestamp, manifest_hash_at_registration},
oracle_available, counts_toward{feature,bucket} +
non_duplication_attestation, revision_refs{catalog, IR, acceptance,
baseline} hashes`. Procedure: collect → validate §1.4 counts
(basic/classes/collections ≥40, ≥3/feature, advanced ≥1/excluded,
examples ≥4) → pre-register normalization (post-hoc reclassification
prohibited) → **freeze sign-off by the Project Owner role (DEC-03)**
→ record frozen manifest SHA-256 before any execution claim.
Renaming/replacing frozen files without a new named freeze version
(new manifest hash) is prohibited.

## 14. OD-01 parser measurement record (DEC-04 adopted)
Spike report must contain one record: env{machine CPU/cores/RAM, OS,
rustc/cargo, **javac/java version+vendor**, parser engine + grammar
crate/version+hash, translator commit/baseline ref}; dataset{corpus/
seed identity+hash}; method{warm-up discarded run, repetitions ≥5,
median/min/IQR-or-range}; denominators{syntax: covered/total catalog
features (100% criterion), malformed: recovered/total ≥95% over
enumerated case list}; split timings{engine parse vs CST→AST
adapter}; discarded configurations{config + correctness-failure
reason}. No single-run claims.

## 15. Freeze decision records (pointers; DEC-05/06/07 adopted)
- **Split-package (DEC-05 Option A):** split packages across Cargo
  packages diagnose by default; explicit merge-mapping allowlist
  required. Record fields: collision/naming rules, Maven/Gradle
  mapping bounds, JPMS interaction. Deadline: before Gate 4.
- **OD-06 (DEC-06):** static/declarative Gradle only in v1; dynamic
  scripts → diagnostic + user mapping file; no script execution;
  sandboxed eval deferred v2.2 + security review.
- **OD-09 (DEC-07):** always-wrapping arithmetic (Java parity);
  feeds IR op annotations at Gate 5.
Full texts: `GATE-1_DECISION_RESOLUTION_RECORD.md`.

## 16. OD-03 exit fields (DEC-01-adjacent; Gate 1)
OD-03 report must state: backing choice + evidence, UTF-16 index
semantics per inventoried method, helper allocation measurements
(baseline #1), and surrogate-split disposition — corpus-excluded and
user-visible known limitation, never silent.
