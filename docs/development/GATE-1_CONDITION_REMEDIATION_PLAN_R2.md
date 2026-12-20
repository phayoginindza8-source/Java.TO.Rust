# GATE-1_CONDITION_REMEDIATION_PLAN_R2 — Java.TO.Rust v0.00

**Status: REVISED PLAN ONLY.** No correction herein has been executed;
Gate 1 implementation remains unauthorized; no owner decision is
presented as approved. Original plan, both Copilot reviews, and all
Gate 0 documents are untouched by this revision.

## 0. Revision history & references

| Document | SHA-256 |
|---|---|
| Original remediation plan | `AB035712D783C09F0158D371F25D77270EF29C7EC86197BE2838077758054ECF` |
| Gate 1 planning package | `0CDB1E1F74B1726741F20641637ADE903292593C5560F850D55EC3D028268982` |
| Copilot planning review | `FFC5DEC45D6E4B43E6CDA1340EC9E745EA741BB1FA766F5523A775855C68285A` |
| Copilot remediation-plan review (REVISE AND RESUBMIT) | recomputed at delivery of this R2 (producer-reported) |
| IR specification (recomputed) | `BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158` |

R2 preserves R1's structure and all technically valid content; it
corrects the six required revisions in the Copilot remediation review
§8, item by item (§§1–2), and records one evidence-based disagreement
(X-01, §3).

## 1. Traceability: original findings → R2 treatment

| Original finding | R2 treatment | Status in this plan |
|---|---|---|
| G1-M-01 OD-02 rubric | §2 F1: formal pre-run ratification record added | Addressed (pending owner ratification at execution) |
| G1-M-02 corpus freeze | §2 F2: named sign-off authority, per-file hashes, no-rename/new-version-only | Addressed |
| G1-M-03 parser measurement | §2 F3: javac/java identity explicit; protocol ratification named | Addressed |
| G1-MI-01 split-package | §2 F4: default reframed as undecided Option A with deadline | Addressed |
| G1-MI-02 OD-03 surrogate | Unchanged from R1 (Copilot: adequately addresses) | Preserved |
| G1-O-01/O-02 observations | Unchanged (Copilot: resolved by scope preservation) | Preserved, no action |
| X-01 hash discrepancy | §3: recategorized to confirmation with evidence; disagreement recorded | Confirmation routed to Copilot re-review |
| *(new)* OD-06/OD-09 omission | §2 F5: named decision records + owner list entries added | Addressed (decisions still owner's) |
| *(new)* baseline-refresh manifests | §2 F6: before/amended/after manifests explicit | Addressed |
| *(new)* threshold-as-approved risks | §2 F8: all numerics labeled PROPOSED pending ratification; AC-V1-14 supplement-not-reinterpret | Addressed |

## 2. Finding-by-finding analysis

### F1 — G1-M-01 ratification record incomplete (Review §3 row, §4.2, §5, §8.3)
**Validity: VALID.** R1 §5(a) said "ratify numeric envelope" and its
verification cell mentioned date/hash, but no named record with
value/unit/workload/completion criterion existed.
**Smallest correction (in future execution):** add an explicit
**OD-02 Ratification Record** artifact (dated, hashed, owner-signed)
containing: envelope value + unit (peak RSS MiB and/or allocation
count) + workload definition (the unbounded-allocation case file id)
+ completion criterion (workload finishes without OOM/abort);
100%-differential and 0-spurious-panic values labeled **proposed
Gate 1 prototype selection criteria** (owner-ratified or amended in
this record — not Gate 0 acceptance thresholds, not modifications to
AC-V1-1/1b/2/14); tie-break order; divergence/lock-in fields. Any
post-run edit = new record version, never in-place. **Owner decision:**
yes — ratify values before prototypes run. **Copilot verifies:**
record exists, predates runs (timestamp + baseline hash chain),
contains all fields.

### F2 — G1-M-02 freeze governance strengthening (Review §3 row tail, §4.3, §8.4)
**Validity: VALID (partially already present).** R1 had source/fixture
hashes + new-version change rule; missing explicit single sign-off
authority and rename/replacement prohibition.
**Correction:** freeze procedure gains: one named **freeze sign-off
authority** (person/role recorded in manifest); source **and** fixture
per-file SHA-256 fields mandatory; renaming/replacing any frozen file
without a new named freeze version (new manifest hash + version id) is
prohibited; silent manifest replacement invalidates corpus claims.
**Owner decision:** appoint sign-off authority. **Copilot verifies:**
fields + authority + version chain in schema text.

### F3 — G1-M-03 javac identity + protocol ratification (Review §3 row, §4.4, §5, §8.5)
**Validity: VALID.** Benchmarking §4 requires `javac/java` versions
when applicable; R1 env fields omitted them, and ≥5-run protocol was
cited without ratification status.
**Correction:** OD-01 record env fields add `javac/java {version,
vendor, hash of version string}` + parser engine/grammar identity;
repetition protocol (warm-up + ≥5 runs, median/min/IQR-or-range) is
labeled **[PROPOSED — owner ratification required before normative]**,
ratified by named record or replaced with owner-set values.
**Copilot verifies:** fields present; ratification record or explicit
proposed status (never presented approved).

### F4 — G1-MI-01 default-as-decided risk (Review §3 row, §5)
**Validity: VALID as wording risk.** R1 labeled it "proposal" but
presented one option only. **Correction:** record presents two options
with deadline (before Gate 4 visibility work): **Option A (recommended,
UNDECIDED):** diagnose split packages across Cargo packages by default,
explicit merge allowlist; **Option B:** merge-by-default mapping table.
Pipeline mapping rule (packages→modules, build modules→Cargo packages)
stated unchanged. **Owner decision:** choose. **Copilot verifies:**
options + deadline present, neither marked decided.

### F5 — OD-06/OD-09 missing owner decisions (Review §4.1, §8.2)
**Validity: VALID.** Planning package §10 exit requires Gradle-scope +
overflow decisions; R1 §5 omitted both.
**Correction:** add named records — **OD-06 Gradle scope record**
(static-declarative-only v1 confirmation: parse boundaries, dynamic-
script diagnostic, user mapping file; sandboxed evaluation explicitly
v2.2 + security review; decide-by Gate 1) and **OD-09 overflow record**
(always-wrapping ratification vs debug-panic alternative with parity
rationale; feeds IR op annotations at Gate 5). Dependencies: OD-06 →
compatibility manifest model (Gate 2/6); OD-09 → IR annotations
(Gate 5). **Owner decisions:** both. **Copilot verifies:** records +
exit dependencies named.

### F6 — Baseline-refresh manifests explicitness (Review §4.5)
**Validity: VALID (explicitness).** Execution sequence amended:
pre-amendment manifest → planning amendments → amended-document
hashes recorded → post-edit manifest; all appended to the executing
gate's revision report. **Copilot verifies:** three artifacts exist
and chain (before-hash → after-hash diff = authorized files only).

### F7 — Threshold-as-approved separation (Review §5, §6, §8.6)
**Validity: VALID.** All numerics in R2 are labeled **[PROPOSED]**
until owner ratification records exist: OD-02 100%/0-panic gates,
allocation envelope, ≥5-run protocol. Explicit guardrail added:
amendment cycle **cannot alter** any accepted Gate 0 threshold, corpus
threshold (AC-V1-1/1b/2/14), DAG, IR/C1 rules, AC-V1-12 deferred
status, or historical record. AC-V1-14's leak case remains a published
known-limitation reproduction; the OD-02 envelope supplements it for
prototype selection only (workload-completion criterion), classified
separately from leak divergence.

### F8 — X-01 route (Review §3 X-01 row, §4.6, §6, §8.1)
**Validity: PARTIALLY DISAGREE — see §3.** Recategorization to a
confirmation item is accepted; the factual premise is disputed on
direct evidence.

## 3. X-01 disagreement (evidence-based, unresolved pending Copilot confirmation)

Copilot review §3 (X-01 row) asserts the planning review and closure
review "both contain the full 64-character IR hash" and that no
erratum is needed. Direct inspection this session disagrees in part:
- Closure review L33: full correct 64-char hash present. **[Verified]**
- Planning review L65: the string shown is
  `BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F4901B3F6158` — 56 hex
  chars, i.e. the recomputed `BE934C3E…F52DD8E0E4901B3F6158` **minus**
  the `52DD8E0E` segment (counted character-by-character from the
  displayed string; line re-read via two independent tools). **[Verified]**
Disposition in R2: X-01 recategorized from "discrepancy requiring
erratum" to **confirmation item**: Copilot re-review confirms the
character count in its copy of L65; if 56, a reviewer erratum to its
own table is the correction (project evidence unaffected — recomputed
hash is authoritative); if 64, this planner's reading is wrong and
X-01 closes with no action either way. No project document depends on
the outcome. This disagreement is recorded, not silently overridden.

## 4. Dependencies, execution order & verification (revised)
Owner decisions (§5 list incl. OD-06/09) → R2 template amendments to
planning package → baseline-refresh manifests (F6) → corpus schema
lock → corpus build → freeze (signed, hashed) → OD-01 spike under
ratified record → OD-02 ratification record → prototypes → OD-03 report
→ split-package/OD-06/OD-09 records (Gate 1 exit; split before Gate 4)
→ Copilot re-review (§6). OD-02 thresholds and corpus schema complete
**before** respective execution (unchanged). Per-finding objective
verification is in §2's table columns; re-review checklist updated:
F1 ratification record predates runs · F2 sign-off+hashes+versioning ·
F3 javac identity + protocol status · F4 options+deadline ·
F5 OD-06/09 records · F6 three-manifest chain · X-01 confirmation ·
no Gate 0 threshold/record changed · no measurement claimed.

## 5. Owner decisions still outstanding (none presented as approved)
OD-02 envelope values/disqualifiers · corpus schema + freeze sign-off
authority · benchmark protocol ratification · split-package A/B choice ·
OD-06 scope confirmation · OD-09 overflow ratification · Git init +
spike artifact location · authorization to execute amendments
(separate from Gate 1 implementation authorization).

## 6. Self-assessment
All Copilot criticisms are addressed except X-01's factual premise,
disagreed with evidence and routed to confirmation (§3). No numeric
threshold is presented as approved; no Gate 0 decision is altered.
Ready for Copilot re-review of this R2 plan. Gate 1 remains unauthorized.

*Plan R2 complete. No existing file was modified; nothing was run.*
