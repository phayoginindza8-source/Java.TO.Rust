# Java.TO.Rust v0.00 — Gate 0-R2 Revision Report

Authority: documentation-only correction. Source:
`docs/architecture/independent-gate-0-r-review.md` §9 (six blockers).
Plan: `gate-0-r2-correction-plan.md`. Gate 1 NOT authorized by this report;
no new model selections; no measurements invented.

## 1. Six-item verification matrix

| # | Review finding | Correction applied (evidence) | Verified |
|---|---|---|---|
| 1 | F-R2-01 IR sketch (a)–(f) + generic dispatch | `java-parsing-ast-and-ir.md` §4: (a) `assign/compound_assign/inc_dec{place}` added; (b) `local_decl` stmt added; (c) `call{receiver: Option<Box<IrExpr>>}` added; (d) `call.type_args[]` added; (e) `IrEnumConst{name,args?,body?}` added (body → v1 `unsupported`); (f) param `annotations[]` added. New rule 9: erased-slot generic-method dispatch (bridges adapt erased↔generic; no live type params in tables), record/annotation semantic pre-emption of lowering, parser-normalized text blocks, `volatile` v1 diagnosis. Mirrored in types §4.9 | Yes — text present, cross-consistent with types §4.9 |
| 2 | F-R2-02 S-groups undefined | `acceptance-criteria.md` §1: S-01…S-08 defined as table rows (core lang / wrappers+Math+System / framework interfaces / ArrayList / HashMap+HashSet / Arrays+Collections / Objects+Optional / Random), each ≥3 differential cases; AC-V1-1b now counts against this table | Yes |
| 3 | F-R2-03 Tier-1 inventory | §1.3: `append×8` (was ×7); framework interfaces fully enumerated (`Collection/List/Map/Set/Iterator.remove` **supported** on ArrayList/HashSet/HashMap iterators; `getOrDefault/subList/toArray/bulk-ops` explicitly excluded-diagnosed); `lastIndexOf` added to ArrayList; `Arrays` forms explicitly the only supported forms | Yes |
| 4 | F-R2-09 stale sweep | Matrix §2 rule 1 (internal-error wording aligned) + rule 3 ("data + templates"→"data + vendored runtime sources"); types §3 null (G0R-D4 wording) + §6 table A-row split A1-leak/A2-v2; Gate report §5 covariant row (store-check stance) + §6 code-fence dangling fragment removed. Post-edit grep: remaining hits only in historical review/plan texts and retirement notes | Yes |
| 5 | F-R2-07 vendoring mechanics | `compatibility…md` §2 new paragraph: explicit embedded manifest (paths+hashes, CI drift check), self-contained vendored `Cargo.toml` (no workspace inheritance), `JAVA_COMPAT_VERSION` stamp + lockfile mirror, regenerate-to-upgrade rule | Yes |
| 6 | F-R2-05 normalization share | AC-V1-2: registry reviewed at Gate 7 exit; >10% of non-SKIP cases pre-registered-normalized blocks clean pass without published waiver naming excess; normalized always separate line. Mirrored in `diagnostics…md` §4 | Yes |

## 2. Files changed

**Edited:** `java-parsing-ast-and-ir.md` (§4+rule 9),
`type-construct-and-memory-mapping.md` (§3, §4.9, §6 table + perf metrics),
`acceptance-criteria.md` (§1 S-table, §1.3 inventory, AC-V1-2),
`compatibility-and-build-systems.md` (§2 vendoring),
`diagnostics-verification-and-security.md` (§4 mirror sentence),
`crate-responsibility-matrix.md` (§2 rules 1/3),
`gate-0-architecture-report.md` (§5 row, §6 fragment),
`roadmap-and-unresolved-decisions.md` (Gate 1 perf-baseline phrase).
**Append-only:** `gate-0-r-revision-report.md` (Gate 0-R2 addendum; Gate 0-R
text unchanged), `architecture-risk-register.md` (R2 remaining-risk update).
**Created:** `gate-0-r2-correction-plan.md`, this report.
**Untouched:** independent audit & review, benchmarking/testing specs,
bug/engineering specs, all source dirs, `.swarm\`.

## 3. Performance-baseline preservation (explicit, no values invented)

The four measurements are recorded as **required Gate 1 prototype outputs**
in `type-construct…md` §6 and `roadmap…md` Gate 1 exit evidence:
(1) string UTF-16 helper allocations per operation; (2) dispatch-table
overhead on supertype-call cases; (3) generic-method dispatch performance
(erased slot + bridge cost); (4) reentrancy panic rates. They feed the
OD-02 decision record; no numbers exist yet and none are claimed.

## 4. Unresolved issues (explicit, unchanged by R2)

OD-01 parser (Gate 1 spike) · OD-02 memory A1 vs B (Gate 1 prototype incl.
§3 measurements) · OD-03 String backing (semantics frozen) · OD-04 error-type
shape (Gate 5) · OD-06 Gradle scope (Gate 1) / eval (v2.2) · OD-08 array
storage detail (Gate 5) · OD-09 overflow ratification (Gate 1) · OD-10 compat
threading (Gate 6) · OD-12 IR serialization (Gate 2) · split-package policy
(freeze Gate 1) · concrete Rust MSRV (v0.01) · enum-constant bodies,
`? super`, records: diagnosed v1 (by design, not oversights).
Remaining risks: see updated register note (R-01/R-08/R-09/R-10 Medium,
documentation risks Low pending expedited re-check).

## 5. Recommendation

Expedited re-check of the six changed areas by an independent reviewer;
on pass, formally accept v0.00. This report does not authorize Gate 1.

*Gate 0-R2 complete. Java.TO.Rust remains v0.00 pending formal acceptance.*

---

## Gate 0-R3 Errata Addendum (appended; R2 text above unchanged)

Independent Gate 0-R2 review found items this report missed or stated
incompletely. Corrections (Gate 0-R3, documentation only):

- **Missed stale references:** Gate report `rust_codegen` "internal error
  only" (now EmitOutcome/E0500s); Gate report §9 Task 13/14 section refs;
  acceptance AC-V1-5/AC-V1-10 malformed/ambiguous citations; testing
  strategy "pending X-07" (resolved by G0R-D1). All corrected in place.
- **StringBuffer ambiguity:** types §2 implied support; now explicitly
  **excluded-diagnosed in v1** (absent from frozen inventory).
- **Increment/decrement:** IR now `inc_dec{place, op: inc|dec, pre}` and
  AST inventory includes assign/compound/inc-dec explicitly.
- **Enum constant bodies:** corrected from `IrStmt[]` to class-body
  `IrMember[]`; bodied constants are semantically diagnosed (incomplete
  module), never an `IrExpr` in member position.
- **Pipeline/IR sync:** semantic preemption of records + annotation types
  documented in pipeline (Analyze/Lower/§3); `switch_expr` + `yield`
  represented in IR with result-slot lowering (IR rule 10); `erasure`
  fields added to `IrField`/`IrMethod` sketches.
- **Acceptance wording:** AC-V1-1b now cites the §1 S-01…S-08 rows;
  S-02 ≥3 clarified as group-collective; `Math.random`/`currentTimeMillis`
  nondeterministic-excluded while seeded `Random` (S-08) stays
  differential-eligible; exactly-10% normalization boundary stated.
- **S-01 description:** refers to core `java.lang` standard-library
  functionality (Object/String/StringBuilder/CharSequence), not "core lang".
- **Gate status:** living docs now state R2 complete + R3 errata pending
  independent re-review; v0.00 not formally accepted; Gate 1 unauthorized.

Detail: `gate-0-r3-revision-report.md` §§1–3. This addendum supersedes
the corresponding R2 statements where they conflict; R2 history preserved.
