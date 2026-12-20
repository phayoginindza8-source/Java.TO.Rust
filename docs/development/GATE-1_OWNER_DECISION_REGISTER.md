# GATE-1_OWNER_DECISION_REGISTER — Java.TO.Rust v0.00

**Status: REGISTER ONLY — statuses updated by Gate 1 decision
resolution.** DEC-01…DEC-10 are now **ADOPTED** as recorded in
`GATE-1_DECISION_RESOLUTION_RECORD.md` (DEC-01 envelope = 1 GiB peak
cap for workload W; DEC-10 = amendments-only authorization).
DEC-F1…F6 remain PENDING-DEFERRED. Nothing herein freezes evidence or
authorizes Gate 1 implementation. Recommendations remain labeled and
were not decisions until adopted in that record.

## Executive summary
Gate 0 is formally accepted with documented conditions (closure
package §9, recorded). Gate 1 planning is ACCEPT WITH CONDITIONS;
remediation plan R2 is ACCEPT WITH CONDITIONS (F1–F7 resolved as plan
text; X-01 confirmed as a 56-char transcription defect in the planning
review §3/L65 — see §7). **10 owner decisions** are required for
Gate 1 entry/exit (§3), plus **6 future-gate decisions** carried for
visibility (§4). **10 evidence-freeze prerequisites** (§5) — **none is
frozen yet**. Gate 1 implementation remains unauthorized.

## 1. Source traceability
Planning package `gate-1-planning-package.md` (`0CDB1E1F…`) · Copilot
planning review `GATE-1_PLANNING_INDEPENDENT_REVIEW.md` (`FFC5DEC4…`,
ACCEPT WITH CONDITIONS; findings G1-M-01…03, G1-MI-01/02, G1-O-01/02) ·
remediation plan R1 (`AB035712…`) · remediation-plan review
`GATE-1_REMEDIATION_PLAN_INDEPENDENT_REVIEW.md` (`A8828357…`, REVISE
AND RESUBMIT; required revisions §8.1–8.6) · remediation plan R2
(`0E9E1491…`, hash re-verified this session) · R2 independent review
`GATE-1_REMEDIATION_PLAN_R2_INDEPENDENT_REVIEW.md` (ACCEPT WITH
CONDITIONS; F1–F7 RESOLVED as plan text; conditions §13.1–13.8) ·
Gate 0 closure package §9 (owner acceptance recorded, SHA `21F708FF…`) ·
prospective baseline (`93DFFFEE…`) · roadmap OD log (OD-01…OD-12).

## 2. Consolidated owner decision table

| ID | Decision | Source | Needed by | Status |
|---|---|---|---|---|
| DEC-01 | OD-02 envelope + disqualifiers + tie-break ratification | G1-M-01; R2-review §13.1 | Before OD-02 prototypes run | ADOPTED |
| DEC-02 | Corpus freeze-manifest schema approval | G1-M-02; §13.2 | Before corpus build/freeze | ADOPTED |
| DEC-03 | Freeze sign-off authority appointment | G1-M-02; §13.2 | At freeze | ADOPTED |
| DEC-04 | Benchmark protocol ratification (repetitions/statistics/javac identity) | G1-M-03; §13.3 | Before OD-01 spike runs | ADOPTED |
| DEC-05 | Split-package Option A vs B | G1-MI-01; §13.4 | Before Gate 4 (record at Gate 1 exit) | ADOPTED |
| DEC-06 | OD-06 Gradle v1 scope confirmation | R2-review §4.1/§13.5 | Gate 1 exit | ADOPTED |
| DEC-07 | OD-09 overflow ratification | R2-review §4.1/§13.5 | Gate 1 exit (feeds Gate 5) | ADOPTED |
| DEC-08 | Git initialization (+ initial-commit scope) | Planning §10 entry; R2-review §9 | Before Gate 1 implementation | ADOPTED |
| DEC-09 | Spike-artifact location | Planning §1.2/§10; G1-O-02 | Gate 1 entry | ADOPTED |
| DEC-10 | Authorization to execute R2 document amendments | R2-review §13.6/§12 | Before any planning-doc edits | ADOPTED |

Future-gate decisions (not Gate 1 entry blockers): DEC-F1 OD-04 error
shape (Gate 5) · DEC-F2 OD-08 array storage (Gate 5) · DEC-F3 OD-10
compat threading (Gate 6) · DEC-F4 OD-12 IR serialization (Gate 2) ·
DEC-F5 MSRV concrete version (v0.01) · DEC-F6 enum ordinal encoding
(Gate 5 freeze). All PENDING-DEFERRED.

## 3. Detailed decision records (DEC-01…DEC-10)

### DEC-01 — OD-02 numeric envelope & disqualifier rules
- **Source:** G1-M-01 (planning review §5, §11.1); R2 F1; review §13.1.
- **Problem:** dual-prototype selection needs pre-declared, reproducible criteria.
- **Options:** (a) Lexicographic rubric as drafted in R2-F1 — correctness
  gates first (100% expanded-case pass, 0 spurious borrow panics),
  divergence rule (leak = documented limitation; OOM before workload
  completion within ratified envelope = disqualifying), then four
  performance baselines, then pollution/LOC tie-break, then portability
  note. (b) Weighted scoring instead of gates. (c) Owner-set hybrid.
- **Recommendation (not a decision):** (a) — gates-before-scores matches
  memory-review §5 metrics and keeps leakage-vs-panic divergence explicit.
- **Consequences:** (a) a model failing a gate cannot win on speed;
  (b) risks trading correctness for performance invisibly.
- **Dependencies:** corpus cases (DEC-02/03), OD-03 helper allocations,
  baseline refresh. **Affected:** translator (Gate 6 policy), java_compat.
- **Evidence before approval:** none required to *ratify values*
  (values are policy, not measurements); ratification record must carry
  value+unit+workload+completion criterion+timestamp+hash and predate runs.
- **Reversible:** record-versioned; post-run edits create new versions only.
- **Exact owner decision required:** ratify (or amend) envelope value/unit/
  workload, 100%/0-panic gate status, disqualifiers, tie-break order —
  in a signed ratification record. **Status: PENDING.**

### DEC-02 — Corpus freeze-manifest schema approval
- **Source:** G1-M-02; R2 F2. **Problem:** freeze must be immutable/auditable.
- **Options:** (a) schema as drafted in R2-F2 (16-field manifest incl.
  per-file source/fixture SHA-256, revision refs, outcome class,
  normalization + pre-registration, count treatment, sign-off);
  (b) leaner schema (rejected in reviews: fields were the finding).
- **Recommendation:** (a). **Consequences:** (a) heavier manifest work,
  exact reproducibility; (b) repeats G1-M-02.
- **Dependencies:** acceptance §1.4 minimums, catalog IDs, baseline hashes.
- **Evidence:** schema text suffices for approval. **Reversible:** yes,
  by new schema version before any freeze.
- **Exact decision:** approve schema (or amend fields). **PENDING.**

### DEC-03 — Freeze sign-off authority appointment
- **Source:** G1-M-02 (§4.3 strengthening). **Problem:** freezes need one
  accountable signer; renames/replacements otherwise silent.
- **Options:** (a) named individual/role (owner or delegate as recorded);
  (b) owner self-signs each freeze. **Recommendation:** (a) recorded in
  manifest; owner retains audit right. **Consequences:** single point of
  freeze integrity either way; (b) simpler, slower.
- **Dependencies:** DEC-02. **Evidence:** appointment recorded in first
  frozen manifest. **Reversible:** yes, prospective only.
- **Exact decision:** appoint authority (name/role). **PENDING.**

### DEC-04 — Benchmark protocol & repetition ratification
- **Source:** G1-M-03; benchmarking spec §4–5 (`[PROPOSED]` ≥5 runs,
  median/min/IQR-or-range). **Problem:** proposed values are not normative
  until ratified; spike evidence needs javac/java identity explicit.
- **Options:** (a) ratify spec protocol as-is for Gate 1 spikes;
  (b) owner-set stricter/looser repetitions/statistics.
- **Recommendation:** (a), plus mandatory env fields incl. javac/java
  version+vendor and parser engine/grammar identity.
- **Dependencies:** OD-01 spike; corpus freeze (denominators).
- **Evidence:** ratification record (value/method) predating spike runs.
- **Reversible:** yes for future spikes. **Exact decision:** ratify (a)
  or set values. **PENDING.**

### DEC-05 — Split-package policy (Option A vs B)
- **Source:** G1-MI-01; R2 F4; review §13.4. **Problem:** same Java package
  spanning Maven/Gradle modules has no recorded mapping.
- **Options:** **A (recommended, UNDECIDED):** diagnose split packages
  across Cargo packages by default; explicit merge-mapping allowlist.
  **B:** merge-by-default into one Cargo package's module tree via
  mapping table. Pipeline rule (packages→modules; build modules→Cargo
  packages) unchanged under either.
- **Consequences:** A fails closed (diagnostics, explicit consent);
  B smooths migrations but hides module-boundary surprises and
  collision risk in one crate.
- **Dependencies:** compat manifest model; deadline before Gate 4.
- **Evidence:** decision record (behavior, collisions/naming,
  Maven/Gradle bounds) — no measurement needed. **Reversible:** yes,
  pre-Gate-4. **Exact decision:** choose A or B (+ deadline). **PENDING.**

### DEC-06 — OD-06 Gradle v1 scope confirmation
- **Source:** roadmap OD-06 (Gate 1 scope); R2-review §4.1/§8.2.
- **Problem:** static-declarative-only v1 boundary needs explicit
  confirmation record (dynamic scripts → diagnostic + mapping file;
  no execution ever in v1). **Options:** (a) confirm static-only;
  (b) expand v1 Gradle scope (would need security design — out of
  proportion for Gate 1). **Recommendation:** (a).
- **Dependencies:** compatibility manifest parsing (Gate 2/6).
- **Evidence:** scope record text. **Reversible:** yes pre-implementation.
- **Exact decision:** confirm (a) or specify (b) scope. **PENDING.**

### DEC-07 — OD-09 overflow behavior ratification
- **Source:** roadmap OD-09 (Gate 1). **Problem:** Java wraps; Rust debug
  panics — policy must be ratified before IR op annotations (Gate 5).
- **Options:** (a) always-wrapping `wrapping_*` everywhere
  (recommendation on record: observable parity); (b) debug-panic/
  release-wrap. **Consequences:** (b) makes debug builds diverge from
  Java observably — parity argument against it.
- **Dependencies:** IR rule 3 annotations (Gate 5). **Evidence:** record
  with rationale. **Reversible:** yes pre-Gate-5. **Exact decision:**
  ratify (a) or choose (b). **PENDING.**

### DEC-08 — Git initialization decision
- **Source:** planning §10 entry; baseline §5; R2-review §9.
- **Problem:** no VCS → prospective hash manifests are the only
  change control; future gates benefit from history.
- **Options:** (a) init Git before Gate 1 implementation (initial commit
  = Gate 0 baseline tree; `.swarm` gitignored; conventions recorded);
  (b) continue manifest-only control. **Recommendation:** (a) — it
  directly closes the retrospective-proof gap class for the future.
- **Dependencies:** none technical; owner workflow preference.
- **Evidence:** none needed to decide. **Reversible:** repo can be
  removed; history value lost if deferred long.
- **Exact decision:** authorize init (a) or defer (b). **PENDING.**

### DEC-09 — Spike-artifact location
- **Source:** planning §1.2/§10; G1-O-02. **Problem:** throwaway OD-01/02/03
  prototypes need a home that cannot pollute production crates.
- **Options:** (a) dedicated `spikes/` tree (excluded from workspace
  default members); (b) temp/scratch outside repo (evidence retention
  poor); (c) inside crates behind features (rejected risk: surface leak).
- **Recommendation:** (a). **Dependencies:** DEC-08 if Git (ignore rules).
- **Reversible:** yes. **Exact decision:** approve location. **PENDING.**

### DEC-10 — Documentation-amendment execution authorization
- **Source:** R2-review §12/§13.6. **Problem:** R2 plan amendments to the
  planning package/templates are not yet executed; ratifying decisions
  ≠ authorizing edits ≠ authorizing Gate 1.
- **Options:** (a) authorize amendment edits only (planning package +
  templates + revision report, baseline-chain per F6); (b) defer.
- **Exact decision:** authorize (a) scope-limited edits, explicitly not
  Gate 1 implementation. **PENDING.** (This register's creation was
  separately authorized and is complete; it does not imply DEC-10.)

## 4. Future-gate decisions (recorded, not Gate 1 entry blockers)
DEC-F1 OD-04 error-type shape (Gate 5; options boxed-dyn vs per-hierarchy
enum; feeds translator signatures) · DEC-F2 OD-08 array storage Vec vs
Box<[T]> inside decided `JavaArray` wrapper (Gate 5) · DEC-F3 OD-10
compat exception threading (Gate 6; constrained by G0R-D4 hybrid) ·
DEC-F4 OD-12 IR serialization RON/JSON/bincode (Gate 2; RON recommended
for goldens) · DEC-F5 MSRV concrete version (v0.01) · DEC-F6 enum-label
ordinal encoding (Gate 5 freeze; name-resolved vs baked ordinal).
All PENDING-DEFERRED to their gates.

## 5. Evidence-freeze register (prerequisites; NONE frozen yet)

| ID | Evidence item | Prerequisites | Owner of record | Verification method | Freeze status |
|---|---|---|---|---|---|
| E-01 | Corpus manifest schema (approved text) | DEC-02 | Owner | Copilot checklist vs G1-M-02 fields | NOT FROZEN |
| E-02 | Per-file source/fixture SHA-256 set | Corpus built (Gate 1) | Implementer | Recompute hashes | NOT FROZEN (no corpus exists) |
| E-03 | Corpus freeze version + sign-off | DEC-03, E-01, E-02 | Freeze authority | Manifest hash + signature record; counts recomputed | NOT FROZEN |
| E-04 | Frozen corpus manifest hash (pre-execution) | E-03 | Freeze authority | Hash predates any execution claim | NOT FROZEN |
| E-05 | Benchmark environment identity (incl. javac/java, engine/grammar) | DEC-04 | Spike operator | Record completeness (benchmarking §4) | NOT FROZEN (no runs) |
| E-06 | Parser measurement protocol + denominators | DEC-04, E-03 | Spike operator | Enumerated case lists; ≥5-run stats | NOT FROZEN (no runs) |
| E-07 | OD-02 ratification record (envelope etc.) | DEC-01 | Owner | Record hash/timestamp predates prototypes | NOT FROZEN (no record) |
| E-08 | Before/amended/after baseline manifests | DEC-10 execution | Implementer | Hash chain diff = authorized files only | NOT FROZEN (future chain) |
| E-09 | Decision-record hash collection | DEC-01…10 records | Owner/coordinator | Each record hashed in gate revision report | NOT FROZEN (no records yet) |
| E-10 | Independent verification (Copilot re-review) | E-01…E-09 artifacts | Copilot | Checklist §7 | NOT DONE for Gate 1 items |

## 6. Dependencies & execution order
DEC-10 → planning amendments → baseline refresh (E-08) → DEC-02/03 →
corpus build → E-02/E-03/E-04 freeze → DEC-04 → OD-01 spike (E-05/E-06)
→ DEC-01 record → OD-02 prototypes → OD-03 report (DEC-06/07 records
parallel, Gate 1 exit) → DEC-05 record (before Gate 4) → E-09/E-10 →
Gate 1 exit review. DEC-08 (Git) can precede any step once approved;
DEC-09 before first spike artifact. Gate 0 accepted decisions,
thresholds, DAG, IR/C1 rules, AC-V1-12 deferral, and historical
limitations are **not** reopened by any entry above.

## 7. Outstanding questions & Copilot verification checklist
- X-01: **resolved as confirmation** — R2 independent review §3
  confirms planning-review L65 holds a 56-char transcript missing
  `52DD8E0E`; recomputed 64-char hash is authoritative; historical
  erratum routing (review §13.7) remains Copilot's to record without
  rewriting either report. No owner decision required.
- Review §13.8 ("obtain separate Gate 0 owner acceptance") is noted
  as already satisfied by the recorded §9 acceptance in the closure
  package; only its Gate 1-authorization half remains outstanding.
- Checklist for Copilot: ☐ DEC-01…10 each have options/recommendation/
  reversibility/evidence fields ☐ no value presented as approved
  ☐ E-01…E-10 all NOT FROZEN honestly ☐ Gate 0 thresholds untouched
  ☐ DEC-F1…F6 correctly deferred ☐ Gate 1 unauthorized stated.

## 8. Explicit boundary
**All decisions above remain PENDING owner approval. No evidence has
been frozen. Gate 1 implementation remains unauthorized.**

*Register complete. No existing file was modified; no decisions made.*
