# GATE-1_CONDITION_REMEDIATION_PLAN — Java.TO.Rust v0.00

**Status: PLAN ONLY.** No correction in this document has been executed;
no Gate 1 work has begun; no tests or measurements have been run.
Remediation execution requires separate owner authorization (§7).

## Executive summary
Copilot's independent review (`GATE-1_PLANNING_INDEPENDENT_REVIEW.md`,
verdict **ACCEPT WITH CONDITIONS**, no blocking findings) requires five
planning corrections before Gate 1 entry/exit evidence can authorize
implementation: an OD-02 decision rubric (G1-M-01), a corpus freeze
manifest schema/procedure (G1-M-02), and an OD-01 parser measurement
record (G1-M-03) — all MAJOR — plus a split-package decision record
(G1-MI-01) and OD-03 surrogate-limitation retention (G1-MI-02) —
MINOR. Two OBSERVATIONs (G1-O-01/02) require no correction. This plan
maps each finding to the smallest appropriate correction, objective
verification, dependencies, and owner decisions. One additional
transcription discrepancy (X-01) was found in the review's own hash
table and is routed to Copilot re-review, not edited here.

## 1. Exact Copilot findings (verbatim identifiers)

### G1-M-01 — OD-02 has no pre-declared selection threshold or decision record minimum (MAJOR, review §5/§11.1)
Package "does not define an acceptance rubric": max spurious `RefCell`
panics; signature-pollution threshold; correctness/performance/
portability weighting; whether leak/borrow-panic/unbounded-allocation
divergence is automatically disqualifying; documentation of divergence,
lock-in/migration cost, Gate 6 preconditions. Required: decision-record
template with pre-declared thresholds, case-class pass/fail, panic
counts, pollution/LOC, four preserved baselines, tie-breaks, divergence,
follow-up debt/limitations.

### G1-M-02 — Corpus freeze data is less complete than the frozen acceptance process requires (MAJOR, §5/§11.2)
Missing freeze fields: catalog/IR/acceptance/baseline revision refs;
feature IDs; Java version + expected outcome class; inputs/fixtures and
oracle availability; normalization entry + pre-registration status;
count treatment + non-duplication rule; `advanced`/`examples`
completeness. Required: exact manifest schema + freeze procedure,
pre-registration, post-hoc prohibition, frozen hash/manifest before
any execution claim.

### G1-M-03 — Parser and benchmark exit evidence lack an explicit Gate 1 measurement record (MAJOR, §5/§11.3)
Missing: exact parser corpus, engine/grammar/version identity, machine
environment, repetitions/statistics, malformed-case denominator,
parser-vs-adapter timing split in one exit artifact. Required: spike
report with benchmark-spec environment fields, corpus/seed identity,
warm-up/repetition method, median+dispersion, 100% syntax denominator,
≥95% malformed denominator, discarded-configuration list.

### G1-MI-01 — Split-package freeze needs an explicit normative policy record (MINOR, §5/§11.4)
Package lists the freeze item without artifact format/decision fields.
Required: decision record naming split-package behavior,
conflicts/collisions, Rust-module naming, Maven/Gradle
multi-package mapping boundaries (pipeline: packages→Rust modules,
Maven/Gradle modules→Cargo packages).

### G1-MI-02 — OD-03 should explicitly retain the surrogate-split limitation in the exit decision (MINOR, §5/§11.5)
OD-03 report must state backing choice, UTF-16 index semantics,
helper allocations, and whether unpaired-surrogate results remain
corpus-excluded and user-visible.

### G1-O-01 / G1-O-02 (OBSERVATION, §5)
Planning-is-documentation-only consistency; spike artifacts outside
production crate surfaces until ratified. **No correction required** —
remediation preserves both (entry decision on artifact location stands).

### X-01 (found by this planner, for Copilot re-review)
Copilot §3 hash table IR entry (`BE934C3E…F4901B3F6158`, L65) appears
shorter than 64 hex chars and differs from the recomputed current hash
`BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158`.
Smallest correction: Copilot confirms/errata-corrects its own table in
re-review. This plan does not modify the Copilot report. (Other §3
hashes spot-agree with baseline records.)

## 2. Remediation table

| ID | Affected files (future edit) | Smallest correction proposed | Objective verification | Dependencies / prerequisites | Owner decision? | Copilot re-verifies |
|---|---|---|---|---|---|---|
| G1-M-01 | `gate-1-planning-package.md` §1.2/§10 (add rubric subsection); new OD-02 decision-record template (in-package appendix) | Pre-declared rubric, lexicographic: (1) correctness gates — 100% expanded-case differential pass per case class, **0 spurious borrow panics** on legal reentrancy cases (any >0 = model fails unless discipline fix re-proven); (2) divergence disqualification — unbounded-allocation loop must complete its workload within an owner-set memory envelope (value ratified at Gate 1 entry; leak alone = documented limitation, OOM-before-completion = disqualifying); (3) performance — four preserved baselines (medians, benchmark protocol); (4) pollution/LOC recorded comparatively, tie-break only; (5) portability/lock-in note. Template fields: thresholds-as-ratified, per-case-class table, panic counts, pollution/LOC, 4 baseline measurements, tie-break applied, divergence + migration cost, Gate 6 preconditions, debt/limitations | Template exists in package; thresholds carry owner-ratification date/hash predating prototype runs; no threshold edited after runs without decision record | Corpus cases (G1-M-02) exist; OD-03 helper choice affects allocations; baseline refresh | **Yes** — ratify numeric envelope + disqualifiers before prototypes run | Template completeness vs review L111–115; thresholds pre-date evidence (timestamps/hashes) |
| G1-M-02 | `gate-1-planning-package.md` §1.4/§5/§10; schema may live as appendix or referenced artifact format | Exact freeze-manifest schema table: case_id, feature_ids[], tier/path, java_version, source+fixture SHA-256s, expected_outcome_class (translate-clean / exact diagnostic code / differential / diagnostic-only), normalization entry or null + pre-registration {timestamp, manifest-hash-at-registration}, oracle_available, counts_toward{feature,minimum-bucket} + non-duplication attestation, revision refs {catalog, IR schema, acceptance, baseline} hashes. Procedure: collect → validate §1.4 counts (basic/classes/collections ≥40, ≥3/feature, advanced ≥1/excluded, examples ≥4) → pre-register normalization → freeze manifest hash recorded → changes = new version only; post-hoc reclassification prohibited (diagnostics §4) | Schema enumerates every field in review L123–129; frozen manifest hash recorded before first execution claim; count validation reproducible from manifest alone | Acceptance §1.4 minimums; catalog feature IDs; baseline hashes (prospective baseline §1) | **Yes** — approve schema + freeze sign-off authority | Schema field coverage; freeze hash predates executions; §1.4 counts recomputed from manifest |
| G1-M-03 | `gate-1-planning-package.md` §1.1/§5/§10 (OD-01 spike-report requirements) | Mandatory spike-report fields merging benchmarking-spec §4–5 record: env{machine,os/rustc,grammar crate+version+hash}, dataset{corpus/seed identity+hash}, method{warmup, repetitions (≥5 dev protocol), median/min/IQR-or-range}, denominators{syntax: catalog features covered/total=100% criterion; malformed: recovered/total ≥95% with case list}, split timings{engine parse vs CST→AST adapter}, discarded configs{+correctness-failure reason} | Report template contains all fields; denominators are counts over enumerated case lists, not bare %; env record complete per benchmarking §4 | OD-01 engine candidate pinned; corpus malformed cases (G1-M-02 freeze) | **Yes** — ratify repetition protocol (≥5) or amend benchmark spec thresholds | Field completeness; % denominators trace to case lists; no single-run claims |
| G1-MI-01 | Gate 1 freeze artifact (new decision record under planning package/appendix at execution) | Record fields: default split-package behavior (**proposal: diagnose across Cargo packages by default; explicit merge-mapping allowlist required**), collision/naming rules (Rust module path sanitization), Maven reactor + Gradle subproject boundaries, JPMS exports interaction (compat §7). Decision recorded before Gate 4 visibility work | Record exists, names behavior+collisions+naming+mapping bounds; default-deny vs merge choice unambiguous | Pipeline §4 mapping rule; compat §7 | **Yes** — choose default policy | Record completeness vs review L160–162 |
| G1-MI-02 | `gate-1-planning-package.md` §1.3 (OD-03 exit fields) | OD-03 report must state: backing decision + evidence, UTF-16 index semantics per inventoried method, helper allocation measurements (baseline #1), surrogate-split disposition (corpus-excluded + user-visible known limitation, never silent) | Report fields present; limitation text matches types §2 declared limitation | OD-03 prototype (Gate 1) | Backing choice decided at Gate 1 on evidence (not now) | Field presence; limitation wording consistent with types §2 |
| X-01 | Copilot review §3 (their erratum only) | Copilot confirms/corrects IR hash transcription in re-review | Recomputed IR hash = `BE934C3E…F6158` (64 hex) | None | No (reviewer erratum) | Self-verified at re-review |

## 3. Required document changes (when owner authorizes execution)
Only: `gate-1-planning-package.md` (rubric §, corpus schema/procedure
link-or-appendix, OD-01 record fields, split-package record pointer,
OD-03 fields) + the new OD-02/spike/freeze templates as appendices or
referenced artifacts + a remediation revision report. **No** changes to
Gate 0 architecture decisions, thresholds, scope, Copilot report, or
any historical record. This plan file itself is not edited by execution.

## 4. Dependencies & prerequisites (execution order)
1. Owner decisions (§5) → 2. planning-package template amendments →
3. prospective baseline refresh → 4. Git decision (owner) →
5. corpus schema locked → corpus built → frozen manifest hash →
6. OD-01 spike under locked measurement record → 7. OD-02 rubric locked
→ dual prototypes → OD-03 report → 8. split-package record (before
Gate 4) → 9. Copilot re-review (§6 checklist). OD-02 thresholds and
corpus schema must complete **before** their spikes/freeze execution
(review §8) — narrative follow-up is not acceptable.

## 5. Owner decisions required
(a) OD-02 numeric envelope + disqualifier rules; (b) corpus schema +
freeze sign-off authority; (c) benchmark repetition ratification;
(d) split-package default policy; (e) Git initialization + spike
artifact location (already Gate 1 entry items); (f) authorization to
execute this plan's document amendments (separate from Gate 1
implementation authorization, which remains outstanding).

## 6. Independent Copilot re-review checklist
☐ G1-M-01 template fields + pre-declared thresholds predate runs
☐ G1-M-02 schema covers all L123–129 fields; freeze hash predates execution; counts recompute
☐ G1-M-03 record fields complete; denominators enumerated; no single-run claims
☐ G1-MI-01 split-package record complete · ☐ G1-MI-02 OD-03 fields present
☐ X-01 hash table corrected/confirmed · ☐ No Gate 0 decision/threshold changed
☐ No implementation/test/measurement claimed without evidence

## 7. Explicit boundary
**Gate 1 implementation remains unauthorized.** This plan prepares
corrections only; executing §3's amendments itself requires owner
authorization. Nothing here marks any condition resolved.

*Plan complete. No existing file was modified; no tests or
measurements were run or claimed.*
