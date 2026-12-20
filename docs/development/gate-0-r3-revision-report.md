# Java.TO.Rust v0.00 — Gate 0-R3 Revision Report

Authorization: Gate 0-R3 documentation-only errata (project owner).
Plan (created before edits): `gate-0-r3-correction-plan.md`.
Gate 1 NOT authorized, not started. No OD closed, no model selected.

## 1. Verification matrix

| Finding | Original issue | Corrected document/section | Verification performed | Result |
|---|---|---|---|---|
| F-R2R-01 | AST lacked assign/compound/inc-dec; IR `inc_dec` couldn't distinguish inc/dec | `java-parsing-ast-and-ir.md` §2 Expr (`inc_dec{op,prefix}`), §4 (`inc_dec{place, op: inc\|dec, pre}`), rule 9 prefix/postfix semantics | Re-read §2/§4/rule 9; grep `op: inc\|dec` (AST+IR present) | **PASS** |
| F-R2R-04 | Enum body typed `IrStmt[]`; unsupported IrExpr used in member position | IR doc §4 `IrEnumConst{body?: IrMember[]}` + `IrMember` definition; rule 9: bodied → semantic diagnosis, incomplete module, no IrExpr placeholder; acceptance L-04 plain-only note | Re-read §4/rule 9; grep `body?:` | **PASS** |
| F-R2R-06 | Pipeline/IR divergence: record+annotation preemption missing in pipeline; `switch_expr`/`yield` undefined; erasure fields absent from sketch | Pipeline §1 steps 3–4, §2 Lower, §3; IR §4 `switch_expr{selector,arms}`, `yield{value}` stmt, rule 10 (result-slot lowering, patterns diagnosed); `IrField.erasure` + `IrMethod.erasure{params,ret}`; acceptance L-07 switch expressions | Re-read pipeline + IR §4; grep `yield\|switch_expr\|erasure:` | **PASS** |
| F-R2R-07 | AC-V1-1b cited §1.3 for S-groups (actually §1 rows); S-02 collective-vs-per-class ambiguity; Random misclassified in S-02 row | Acceptance §1 S-02 row (collective ≥3; Math.random/currentTimeMillis nondeterministic-excluded; seeded Random=S-08 eligible), AC-V1-1b cites §1 S-rows | Re-read §1/AC table; grep S-02 | **PASS** |
| F-R2R-10 | StringBuffer implied supported-minus-threads | Types §2: StringBuilder supported; **StringBuffer excluded-diagnosed v1** (`JTR-E0400s`, absent from frozen inventory). Compat Tier-1 verified omitting it (no edit needed) | Grep StringBuffer (living docs: only types §2 classification + history) | **PASS** |
| F-R2R-12 | Stale refs: codegen failure mode; §9 Task13/14; AC-V1-5/10 citations; testing "pending X-07"; gate-status lines | Gate report §3 row, §9 rows, status line; acceptance AC-V1-5/V1-10 full citations; testing §4 (G0R-D1); ops plan v0.00 row + Gate 1 dependency; roadmap §5 R3 status | Targeted greps (remaining hits = historical texts / corrected wording); re-read sections | **PASS** |
| F-R2R-14 (check) | 10% boundary exactness + normalized pass-rate rule | AC-V1-2: "exactly 10% passes; exceed = strictly greater"; normalized separate line, never in denominator (already stated, retained) | Grep `10%` across acceptance+diagnostics | **PASS** |
| F-R2R-16 | R2 report missed items; R-05/R-12 scores | Append-only "Gate 0-R3 Errata Addendum" in `gate-0-r2-revision-report.md` (R2 text untouched); risk-register R3 reconciliation (R-05→Low documentary, R-12→Low-Medium; original rows preserved) | Re-read tails of both files | **PASS** |

No DEFERRED items from the seven findings. (ODs and split-package policy
remain open by roadmap design — not R3 blockers, not closed here.)

## 2. Files changed

**Created:** `gate-0-r3-correction-plan.md`, this report.
**Edited (living docs):** `java-parsing-ast-and-ir.md`,
`translation-pipeline.md`, `acceptance-criteria.md`,
`type-construct-and-memory-mapping.md`, `gate-0-architecture-report.md`,
`testing-and-quality-strategy.md`, `engineering-operations-plan.md`,
`roadmap-and-unresolved-decisions.md`.
**Append-only:** `gate-0-r2-revision-report.md` (Errata Addendum),
`architecture-risk-register.md` (R3 reconciliation).
**Verified unchanged:** independent audit (21240 B) and Gate 0-R review
(12975 B) historical reports, benchmarking spec (4876 B), root
`Cargo.toml`/`README.md` (0 B), `.swarm\`, all source dirs. No git
initialized (none present), no commits, no dependencies touched.
(No git repo exists in this workspace, so "diff" evidence = targeted
greps + section re-reads + size checks above, not a VCS diff.)

## 3. Handoff for independent Gate 0-R3 review (Antigravity)

Changed files are listed in §2. Each finding's correction is traceable
in §1 to document+section. Suggested re-check order: IR doc §4+rules
9–10 (F-R2R-01/04/06) → pipeline §1–3 sync → acceptance §1/AC-V1-1b/2/5/10
→ types §2 StringBuffer → stale-ref greps → addendum/register tails.
Gate 1 remains unauthorized; final v0.00 acceptance is the project
owner's decision after that review.

**Status: READY FOR INDEPENDENT REVIEW**

*Gate 0-R3 complete. Java.TO.Rust remains v0.00 pending independent
re-review and formal acceptance. Gate 1 not started.*

---

## Gate 0-R4 Addendum (appended; R3 text above unchanged)

Gate 0-R4 implemented the independently reviewed proposal
(`GATE-0-R4_CORRECTION_PROPOSAL_R3.md`, SHA-256 verified
`3AC2B79F…`) as conditioned by `GATE-0-R4_R3_INDEPENDENT_REVIEW.md`
(SHA-256 verified `EA0FFDEC…`), including mandatory correction **C1**:
`yield` targets the innermost enclosing switch *expression* (crossing
intervening statement switches/loops/tries; invalid only with no such
target or across a method/constructor/initializer/lambda boundary) —
with the nested-statement-switch corpus case recorded in AC-V1-12.
Applied: shared switch-arm/label unions with switch-level form,
selector temp + single-evaluation/null rules, String `equals` matching
table, AST `PatternLabel` diagnostic placeholder (no IR variant,
pattern support not enabled), result-slot direct-expression vs
`Option<T>` initialization with definite-completion guarantee,
yield-in-finally precedence + five corpus cases, `SwitchArm` typo fix,
`IrMember` constructor clarification, S-01 group-collective wording.
Detail, before/after hashes, and scope audit:
`gate-0-r4-revision-report.md`. Gate 1 remains unauthorized.
