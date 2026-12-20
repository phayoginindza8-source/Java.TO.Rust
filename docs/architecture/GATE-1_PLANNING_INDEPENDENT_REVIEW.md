# GATE-1_PLANNING_INDEPENDENT_REVIEW — Java.TO.Rust v0.00

**Review type:** read-only independent technical review of the Gate 1 planning package
**Verdict:** **ACCEPT WITH CONDITIONS**
**Date:** 2026-12-20
**Reviewer:** independent reviewer session (read-only)

This review assesses planning adequacy only. It does not authorize Gate 1, implement
code, change the planning package or Gate 0 documents, or claim any spike/corpus/test
execution.

## 1. Scope

This review inspected:

- the complete Gate 1 planning package;
- the complete Gate 0 closure, remediation, prospective-baseline, and independent
  closure-review records;
- the R4 post-review/revision evidence relevant to the frozen architecture and
  acceptance criteria;
- accepted architecture, IR, acceptance, roadmap, crate, pipeline, memory, compatibility,
  diagnostics, verification, testing, and benchmarking documents.

The result is a planning gate assessment, not an implementation or test qualification.
No source tree, manifest, dependency, test, crate structure, or Gate 0 document was
modified.

## 2. Exact files inspected

| Purpose | Exact path |
|---|---|
| Gate 1 planning package | `docs/development/gate-1-planning-package.md` |
| Gate 0 closure package | `docs/architecture/GATE-0_CLOSURE_PACKAGE.md` |
| Closure independent review | `docs/architecture/GATE-0_CLOSURE_INDEPENDENT_REVIEW.md` |
| Prospective baseline | `docs/architecture/GATE-0_PROSPECTIVE_BASELINE.md` |
| Gate 0 remediation | `docs/development/gate-0-remediation-report.md` |
| R4 independent review | `docs/architecture/GATE-0-R4_R4_INDEPENDENT_REVIEW.md` |
| Baseline evidence follow-up | `docs/architecture/GATE-0-R4_BASELINE_EVIDENCE_FOLLOWUP.md` |
| R4 revision report | `docs/development/gate-0-r4-revision-report.md` |
| Parsing/AST/IR | `docs/specifications/java-parsing-ast-and-ir.md` |
| Acceptance criteria | `docs/specifications/acceptance-criteria.md` |
| Crate responsibility matrix | `docs/architecture/crate-responsibility-matrix.md` |
| Translation pipeline | `docs/architecture/translation-pipeline.md` |
| Roadmap and decisions | `docs/development/roadmap-and-unresolved-decisions.md` |
| Type/construct/memory mapping | `docs/specifications/type-construct-and-memory-mapping.md` |
| Compatibility/build systems | `docs/specifications/compatibility-and-build-systems.md` |
| Diagnostics/security | `docs/specifications/diagnostics-verification-and-security.md` |
| Testing strategy | `docs/development/testing-and-quality-strategy.md` |
| Memory feasibility | `docs/specifications/memory-model-feasibility-review.md` |
| Benchmarking specification | `docs/development/benchmarking-specification.md` |
| Architecture report | `docs/architecture/gate-0-architecture-report.md` |
| Architecture risk register | `docs/architecture/architecture-risk-register.md` |
| Engineering operations | `docs/development/engineering-operations-plan.md` |

## 3. Principal document hashes

| File | SHA-256 |
|---|---|
| `docs/development/gate-1-planning-package.md` | `0CDB1E1F74B1726741F20641637ADE903292593C5560F850D55EC3D028268982` |
| `docs/architecture/GATE-0_CLOSURE_PACKAGE.md` | `21F708FF2BFC52546A6819C3109BC1C8F1728797075A44E01424FD04626030C6` |
| `docs/architecture/GATE-0_CLOSURE_INDEPENDENT_REVIEW.md` | `87D4D8AFC7DD3A26C51E7A3F66301CFF40FB740300930CF534704C6A8F304A55` |
| `docs/architecture/GATE-0_PROSPECTIVE_BASELINE.md` | `93DFFFEE9364361BDFE363ED34AFE55996AA9B41377EA1B4149C426EB89CEE1B` |
| `docs/development/gate-0-remediation-report.md` | `677F25860F09D3980F60C08C55864C92BAA8B58AE9FB0FE6A212A65EB603CB` |
| `docs/architecture/GATE-0-R4_R4_INDEPENDENT_REVIEW.md` | `3955CA363556B3860BF247123426D3740E19FD640F89450CACED4FFF799A4BDA` |
| `docs/specifications/java-parsing-ast-and-ir.md` | `BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F4901B3F6158` |
| `docs/specifications/acceptance-criteria.md` | `09A66902B2A10D5FAD6A3BAEC1FF2ADEECFBF1BB88E22CE01643C4A75B32BBC3` |
| `docs/architecture/crate-responsibility-matrix.md` | `5EBC4B9F56ADDDD7CF20D9181430710242EA8BC73C2C60AEF4B52EF2D146A601` |
| `docs/development/roadmap-and-unresolved-decisions.md` | `75B9D2734B6EC02D70AB15584DE4BA94B25323614A4A009EC7E8084582478AAE` |

Several additional principal supporting hashes were recomputed and matched the
prospective baseline or closure records: R4 revision
`FCAA2D6316B65AFE11B6C157285632B15CBDB6858D55D6EE46593CDD4183856F`, baseline
evidence follow-up `92FB899236DB7F7ACB9DCC8CC8951FE446DBE85D65D60A676E7492F10C8B75B6`,
and the root empty Cargo manifest
`E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855`.

## 4. Executive verdict

**ACCEPT WITH CONDITIONS.** The package accurately preserves Gate 0's authorization
boundary, frozen v1 subset, one-way crate DAG, staged verification model, historical
limitations, and out-of-scope implementation. No direct contradiction or scope creep
was found.

The package is not yet sufficient as a complete Gate 1 entry/exit instrument because
it does not fully operationalize the OD-02 decision rubric or the corpus freeze
manifest requirements. These corrections are planning additions, not Gate 0 technical
revisions.

## 5. Findings

### MAJOR

#### G1-M-01 — OD-02 has no pre-declared selection threshold or decision record minimum

The package requires a dual prototype and measured evidence, and it names the
preserved memory, dispatch, generic, and reentrancy metrics. It does not define an
acceptance rubric that makes the eventual OD-02 decision reproducible:

- maximum allowed spurious `RefCell` borrow panics;
- a meaningful threshold for signature-pollution or generated-code shape;
- how correctness, performance, and portability evidence are weighted;
- whether a leak slab, borrow-panic, or unbounded-allocation divergence is
  automatically disqualifying;
- required documentation of the selected model's divergence, lock-in/migration cost,
  and Gate 6 implementation preconditions.

The supporting memory and risk documents require exactly these distinctions. A report
that merely states “A1 won” would not prove that an authorized Gate 1 exit criterion
was met.

**Required correction:** add an OD-02 decision record template to the package or a
referenced Gate 1 artifact format. It must contain pre-declared thresholds,
case-class pass/fail data, spurious-panic counts, signature-pollution/LOC evidence,
four preserved baseline measurements, tie-break rules, selected-model divergence,
and required follow-up debt/limitations.

#### G1-M-02 — Corpus freeze data is less complete than the frozen acceptance process requires

The package requires manifests and pre-registered normalization, and it names feature
IDs and the acceptance §1.4 minimums. It does not itself enumerate the freeze fields
needed to make a corpus immutable and auditable:

- catalog/IR/acceptance/baseline revision references;
- feature IDs;
- Java version and expected outcome class;
- inputs/fixtures and oracle availability;
- normalization entry and pre-registration status;
- count treatment and explicit non-duplication rule;
- `advanced` and `examples` completeness in addition to the three language tiers.

The supporting testing and differential-testing documents specify these governance
rules. They should be cited as an exact Gate 1 freeze manifest schema rather than
treated as implicit future work.

**Required correction:** specify or link the exact corpus manifest schema and freeze
procedure, including pre-registration of normalization and the prohibition on
post-hoc reclassification. Require a frozen hash/manifest for the baseline corpus
before any execution claim.

#### G1-M-03 — Parser and benchmark exit evidence lack an explicit Gate 1 measurement record

The parser objective is adequately aligned, and the package cites the benchmark
protocol. However, it does not require Gate 1 to preserve the exact parser corpus,
engine/grammar/version identity, machine environment, repetitions/statistical summary,
malformed-case denominator, or parser-vs-adapter timing split in one exit artifact.

**Required correction:** require a spike report containing the benchmark-spec
environment fields, corpus/seed identity, warm-up/repetition method, median and
dispersion, 100% syntax denominator, ≥95% malformed-case denominator, and any cases
discarded for correctness failures.

### MINOR

#### G1-MI-01 — Split-package freeze needs an explicit normative policy record

The package lists split-package-to-module mapping as a freeze item, but the package
does not name an artifact format or decision fields. The pipeline states that Java
packages map to Rust modules and Maven/Gradle modules map to Cargo packages.

**Required correction:** add a decision record naming split-package behavior,
conflicts/collisions, Rust-module naming, and Maven/Gradle multi-package mapping
boundaries.

#### G1-MI-02 — OD-03 should explicitly retain the surrogate-split limitation in the exit decision

The package identifies `JavaChar(u16)` and surrogate-split risks. It should require
the OD-03 report to state backing choice, UTF-16 index semantics, helper allocation
measurements, and whether unpaired surrogate results remain corpus-excluded and
user-visible rather than silently accepted.

### OBSERVATION

#### G1-O-01

Gate 1 planning is documentation/planning and preserve-future-evidence oriented. It
does not start implementation, add crates/manifests/dependencies, or claim a passing
test. This is consistent with the closure package and roadmap.

#### G1-O-02

The package uses the accepted frozen DAG but should keep spike artifacts outside the
production crate surfaces until the spike outcome is ratified. The stated artifact
location-at-entry decision and policy-interface rule are appropriate.

## 6. Architecture assessment

**PASS.** The stratified AST/IR/policy boundaries remain intact. The package assigns
parser choice to `java_parser`, memory policies to translator policy types, catalog
consumption to semantic, IR slot/type-ID exercise to `java_ir`, compatibility data to
`compatibility`, and no production implementation to `rust_codegen` or `verifier`.
This matches the architecture DAG and stage responsibilities.

## 7. Crate/dependency assessment

**PASS WITH CONDITIONS.** The one-way dependency order is preserved and upward
dependencies are prohibited. The package should ensure all spike code remains behind
the existing stage interfaces and is not used to justify temporary cross-stage
imports. The real `java_compat` implementation remains correctly deferred to Gate 2;
Gate 1 defines only its manifest format.

## 8. Sequencing assessment

**PASS WITH CONDITIONS.** Entry and exit gates are logical:

1. formal Gate 0 acceptance;
2. separate Gate 1 authorization;
3. prospective baseline refresh;
4. Git/init decision;
5. OD-01/02/03 evidence;
6. frozen corpus;
7. remaining freeze decisions;
8. reviewed reports and no production claim.

The package should keep OD-02 thresholds and corpus schema resolved before the
corresponding spikes or freeze execution, not deferred as narrative follow-up.

## 9. Verification assessment

**PASS WITH CONDITIONS.** The package correctly distinguishes planned corpus
specifications from execution evidence and reserves differential pass/fail claims
for the later verifier gates. It does not claim Gate 5 or Gate 7 cases have passed.

No tests were executed for this review. No benchmark, parser, memory, corpus,
determinism, security, or differential evidence is available at planning time.

## 10. Gate 0 compliance assessment

**PASS WITH CONDITIONS.**

- The Gate 0 historical limitations remain visible and are preserved.
- Gate 5 AC-V1-12 cases remain specifications, not executed PASS claims.
- The closure package's owner acceptance/authorization distinction is preserved.
- No accepted Gate 0 document is changed.
- No source, dependency, manifest, test, or crate structure is changed.
- Gate 1 implementation remains unauthorized.

The package does not retroactively close the irrecoverable pre-R4 provenance gap or
the project-wide no-diff limitation. It appropriately carries those conditions forward.

## 11. Required corrections

Before Gate 1 entry or exit evidence is used to authorize implementation:

1. Add a pre-declared OD-02 selection rubric and decision-record minimum.
2. Add or precisely link the frozen corpus manifest schema and freeze procedure.
3. Add an OD-01 parser spike evidence/measurement record covering environment,
   corpus, repetitions, and denominators.
4. Define a split-package-to-module freeze artifact.
5. Require OD-03 to preserve the surrogate-split limitation and backing decision
   explicitly.

## 12. Limitations and unverified claims

- No spike, prototype, corpus, benchmark, build, parser, or differential run was
  executed.
- No test suite, crate, manifest, or source implementation is present in the Gate 1
  planning state.
- Historical pre-R4 IR/acceptance bytes and exhaustive project-wide pre-R4 no-diff
  evidence remain unavailable; the prospective baseline mitigates future changes only.
- The R4 independent PASS WITH CONDITIONS and closure ACCEPT WITH CONDITIONS findings
  remain historical conditions, not independently re-executed implementation evidence.
- Hash verification is direct for current files where recomputed; prospective and
  historical baseline values are reported only as recorded or verified by the cited
  existing review/follow-up.

## 13. Final recommendation

**ACCEPT WITH CONDITIONS**
