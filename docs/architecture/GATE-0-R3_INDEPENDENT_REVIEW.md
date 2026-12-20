# GATE-0-R3_INDEPENDENT_REVIEW — Java.TO.Rust v0.00

Independent read-only review of the Gate 0-R3 Errata. This reviewer did
not modify any reviewed document. Gate 1 is not authorized by this
review, and Gate 0 acceptance remains the project owner's decision.

## 1. Scope and methodology

Scope (discovered in-project): the eight living documents edited by
Gate 0-R3 — `docs/specifications/java-parsing-ast-and-ir.md`,
`docs/architecture/translation-pipeline.md`,
`docs/specifications/acceptance-criteria.md`,
`docs/specifications/type-construct-and-memory-mapping.md`,
`docs/architecture/gate-0-architecture-report.md`,
`docs/development/testing-and-quality-strategy.md`,
`docs/development/engineering-operations-plan.md`,
`docs/development/roadmap-and-unresolved-decisions.md` — plus the two
historical records appended-to (`gate-0-r2-revision-report.md`,
`architecture-risk-register.md`), the R3 deliverables
(`gate-0-r3-correction-plan.md`, `gate-0-r3-revision-report.md`), and
unchanged-file spot checks. No Antigravity review file exists in-repo
for R2; findings were taken from the R3 authorization text, as instructed.

Method: full re-read of every corrected section in context (not the R3
report's claims), targeted greps for stale wording (`pending X-07`,
`internal error only`, `body?: IrStmt`, `StringBuffer`, `yield`,
`switch_expr`, `10%`), and size checks on historical files. No VCS
exists in this workspace, so "diff" evidence is textual, not commit-based.

Files inspected (direct reads): all of the above living/historical/R3
documents' corrected sections; spot-verified unchanged:
independent audit (21240 B), Gate 0-R review (12975 B), benchmarking
spec (4876 B), root Cargo.toml/README.md (0 B).

## 2. Evidence per previous blocker

### F-R2R-01 — Increment/decrement: **PASS**
AST Expr (IR doc L36) now lists `assign | compound_assign |
inc_dec{op: inc|dec, prefix}`; IR (L98) `inc_dec{place, op: inc|dec,
pre: bool}`; rule 9 (L162–165) states both discriminators are semantic
and prefix yields new/postfix old. Types §7.2 retains once-evaluation
for compound assignment (no contradiction; inc/dec value rule lives in
IR rule 9 — acceptable placement).

### F-R2R-04 — Enum constant body: **PASS** (minor note N2)
`IrEnumConst{body?: IrMember[]}` (L74) with `IrMember` defined (L77);
rule 9 (L168–173): bodied → semantic diagnosis + incomplete module, no
`IrExpr` in member position. Acceptance L-04 (plain constants only)
agrees. Minor: rule 9 text mentions constructors among body members,
but `IrMember` union omits an explicit ctor variant — constructors are
representable as `method(IrMethod{kind: ctor})` only by implication.

### F-R2R-06 — Pipeline/IR consistency: **PARTIALLY CORRECTED**
Verified: pipeline Analyze (L10–14) + §3 (L74–75) document record/
annotation-type semantic preemption (`JTR-E0200s`); Lower (L49–57)
states preempted modules are incomplete by construction; annotation
types now referenced in pipeline §3; `IrField.erasure` (L79) and
`IrMethod.erasure{params,ret}` (L83) present, matching rule 10 text;
acceptance L-07 includes switch expressions with `yield`.
**Residual (N1, Medium):** `switch_expr` arms are `result: IrExpr`
(L102) only, yet rule 10 (L186–190) requires block-form arms whose
`yield` statements produce the value — a block arm cannot be
represented as a single `IrExpr`, and AST Stmt inventory (L39–40) has
no `yield` node. Expression-form arms are adequately represented;
block-form arms (the only place `yield` legally appears) are not.

### F-R2R-07 — Acceptance corrections: **PASS** (minor note N3)
AC-V1-1b (acceptance L113) cites §1 S-rows; S-02 (L31) states ≥3
collectively per group with AC-V1-13 as per-method denominator;
`Math.random`/`currentTimeMillis` nondeterministic-excluded, seeded
`Random` is S-08 differential-eligible — consistent with §1.3
inventory notes (verified). Minor: S-01 row still says "each ≥3",
ambiguous between per-class and group readings (cf. S-05's explicit
"each" for two classes).

### F-R2R-10 — StringBuffer: **PASS**
Types §2 (L28–29): StringBuilder supported; StringBuffer
excluded-diagnosed v1 (`JTR-E0400s`). Repo-wide grep: StringBuffer
occurs only there (living spec) plus R3/R2 planning/history texts;
compatibility Tier-1 indeed omits it. No silent support commitment.

### F-R2R-12 — Stale references & gate status: **PASS**
Gate report §3 codegen row (L81) now `EmitOutcome`/E0500s; §9 Task 13
→ diagnostics §4–5, Task 14 → §6 (verified against diagnostics doc
headings §4 Differential / §6 Security); AC-V1-5/V1-10 cite
`diagnostics-verification-and-security.md` §7/§6 by full name; testing
§4 (L45–46) shows G0R-D1 resolved, no "pending X-07" (grep clean in
living docs). Gate status synced: Gate report L3, ops plan v0.00 row
(L13), roadmap §5 R3 status (L76–78) all state R2 complete, R3 pending
re-review, v0.00 not accepted, Gate 1 unauthorized/unstarted —
accurate and mutually consistent.

### F-R2R-16 — R2 report accuracy & risk scores: **PASS**
Errata Addendum appended to R2 report (L65–95) with original text
intact above it; S-01 clarified as core `java.lang` stdlib there (and
matches acceptance S-01 row content). Register R3 reconciliation
(L55–67) append-only; R-05 → Low (documentary denominator risk),
R-12 → Low-Medium, with rationale; original rows preserved (L14, L21).

### Additional check F-R2R-14: **PASS**
AC-V1-2: exactly 10% passes, exceed = strictly greater; normalized
cases on their own line, excluded from both numerator and denominator;
diagnostics §4 mirrors the >10% review rule. Wording consistent.

## 3. Cross-document consistency

Verified consistent after R3: DAG unchanged and acyclic (matrix);
exception hybrid (G0R-D4) referenced uniformly; diagnostic ownership
E02xx semantic / E0400s compatibility aligns pipeline §3 with
diagnostics §1; L-04/L-07 acceptance rows match IR rules 9–10;
StringBuffer classification matches inventory absence; gate-status
statements agree across Gate report/ops plan/roadmap. No scope change
detected: switch expressions were already listed as included in Gate
report §11 (pre-R3 text); R3 aligned acceptance/IR to that existing
scope rather than expanding it. S-02 collective reading is a
clarification of the existing group-denominator design, not a
threshold change (AC-V1-13 per-method coverage unchanged).

## 4. New issues discovered

- **N1 (Medium):** switch-expression block arms unrepresentable
  (see F-R2R-06) — `result: IrExpr` excludes block+`yield` arms;
  AST Stmt lacks `yield`. Fix is sketch-level: arm :=
  `expr(IrExpr) | block(IrStmt[])` with terminal yield, AST `yield` stmt.
- **N2 (Low):** `IrMember` omits explicit constructor variant vs rule 9
  wording (implicit via `IrMethod{kind: ctor}` — state it).
- **N3 (Low):** S-01 "each ≥3" ambiguity (per-class vs group) — mirror
  the S-02 collective clarification for S-01.
- **N4 (Low, cosmetic):** pipeline §4 still says "emitted runtime shim
  crate"; Gate report §10 still says "Gate 0-R closes…" (historical
  within a living doc). Neither misleads on substance.

## 5. Limitations and unverified claims

This review verifies documentation text only. It cannot verify: any
implementation (none exists), test/benchmark results (none claimed),
tree-sitter behavior (OD-01), memory-model feasibility (OD-02 prototype
pending), or that sketch-level IR additions (switch arms, erasure
fields) will prove sufficient at schema freeze (Gate 5). The R3
report's "PASS" self-assessment for F-R2R-06 is **not** endorsed here
for block arms (N1). Historical-file integrity is evidenced by size +
section re-reads, not hashes of pre-R3 copies (none were recorded).

## 6. Final verdict: **ACCEPT WITH CONDITIONS**

Six of seven blockers fully corrected (F-R2R-01, 04, 07, 10, 12, 16,
plus check 14); F-R2R-06 is substantively corrected except N1.
Conditions (documentation-scale, no redesign): (1) represent block-form
switch arms + AST `yield` (N1/N3-AST); (2) state ctor-in-IrMember (N2)
and S-01 denominator (N3). These may be discharged by a Gate 0-R4
errata note or carried as explicit schema-freeze tasks at Gate 5 with
owner waiver — either is acceptable; silently leaving N1 is not.
Subject to that, the Gate 0 documentation set is internally consistent,
measurable, and preserves history. This review does not accept Gate 0
on the owner's behalf and does not authorize Gate 1.

*Review complete. Read-only honored: sole new file is this report.
Project remains v0.00 pending owner decision.*
