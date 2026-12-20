# Java.TO.Rust v0.00 — Gate 0-R4 Revision Report

Authorization: project-owner Gate 0-R4 (documentation-only correction).
Gate 1 is **not** authorized, not started. Gate 0 formal acceptance
remains pending independent review and owner decision.

## 1. Sources verified before editing
- Proposal R3 `GATE-0-R4_CORRECTION_PROPOSAL_R3.md` SHA-256
  `3AC2B79F62335CB69A0155FB345535446F7BCD31A39CF8B64A32D180FE52603B` — matches recorded value.
- Independent review `GATE-0-R4_R3_INDEPENDENT_REVIEW.md` SHA-256
  `EA0FFDEC412A5F6C818F6ECEEA0804B00E5C149B9C18272DE435E18F8CF01DFE` — matches recorded value.
- Target documents inspected in context; no material discrepancy from reviewed versions found.

## 2. Requirement-by-requirement implementation status
| Requirement | Status | Evidence (post-edit) |
|---|---|---|
| Shared arm union (colon/expr/block/throw) | Done | IR doc §2 `SwitchArm`, §4 `IrSwitchBody` |
| Label union: Const/EnumConst/Default + const restriction, duplicate/default validation | Done | IR doc §4 `IrSwitchLabel`; rule 10 label paragraph |
| Selector temp single-eval + null check (G0R-D4) | Done | Rule 10 *Selector* |
| Switch-level form, homogeneous arms, expr=arrow-only | Done | §2/§4 sketches; rule 10 opening |
| **C1 yield targeting** (innermost enclosing switch *expression*; crosses stmt switches/loops/tries; boundary = method/ctor/initializer/lambda; invalid if none) | Done | Rule 10 *Yield targeting (C1)*; grep+re-read verified sole targeting statement in living specs |
| Yield abrupt-completion lowering through finally duplication | Done | Rule 10 *Yield lowering* |
| Yield-in-finally targeting/precedence/termination + 5 corpus cases | Done | Rule 10 *Yield in finally*; AC-V1-12 enumeration |
| **C1 corpus case** (yield in nested stmt switch → outer expr value) | Done | AC-V1-12 final enumerated case `(Gate 0-R4/C1)` |
| String `equals` matching table; hash deferred | Done | Rule 10 *Matching operators* |
| PatternLabel AST placeholder, E02xx, no IR variant, scope unchanged | Done | §2 `SwitchLabel` AST line; §4 comment; rule 10 |
| Result slot: direct-expression vs `Option<T>`, definite-completion guarantee, no unsafe | Done | Rule 10 *Result slot* |
| Definite completion / unreachable / exhaustiveness | Done | Rule 10 *Completion validation* (closing paragraph) |
| break/continue/return preservation | Done | Rule 10 *Distinct completions* |
| `SwitchSuperArm`→`SwitchArm` | Done | §2/§4 sketches (grep: no occurrence in edited living docs) |
| N2 ctor discriminator + enum-body wording + initializer variant | Done | §4 `IrMember` line; rule 9 enum sentence |
| N3 S-01 collective wording (threshold/AC-V1-13/S-05 preserved) | Done | Acceptance L30 |

## 3. Files modified / created
**Modified:** `docs/specifications/java-parsing-ast-and-ir.md` (§2, §4,
rules 9–10) · `docs/specifications/acceptance-criteria.md` (L30,
AC-V1-12) · `docs/development/gate-0-r3-revision-report.md`
(append-only R4 addendum; R3 text preserved).
**Created:** this report (`docs/development/gate-0-r4-revision-report.md`).
**Untouched (hash-verified):** proposal R3, R3 independent review,
all other docs, all source dirs, root manifests (empty Cargo.toml
`E3B0C442…`), `.swarm\`.

## 4. Before/after SHA-256 (edited files)
| File | Before (pre-edit, recorded) | After |
|---|---|---|
| java-parsing-ast-and-ir.md | `88DA35BD56430172D7B27C329A9B071F67BE4EDE2FDBD20B6DC4F16ADD7722D9` | `BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158` |
| acceptance-criteria.md | `01A7F4370C71F6943C2BF0D1A86DA9D4BB3FE762A69FCBFAA057FC818B9610EB` | `09A66902B2A10D5FAD6A3BAEC1FF2ADEECFBF1BB88E22CE01643C4A75B32BBC3` |
| gate-0-r3-revision-report.md | `BDEEDC35BBB4E145C3279EDB66498036B4BF53DF373F1C4AC9566A67EB9E72B6` | `55E45720956CAFDB66E23DECB810ECEFFA354B341D8B49E8D0B53A19179C48DD` |
| this report | — (new) | hash reported by producer at delivery |

## 5. Scope-compliance audit & verification performed
Re-read every modified section in context; greps confirm: C1 targeting
consistent (sole targeting rule in living specs), `PatternLabel`
AST-only, String equals stated, `Option<T>` + dead-unwrap stated,
nested-statement-switch corpus case present in rule 10 + AC-V1-12.
Excluded files hash-checked unchanged (proposal/review above; Cargo
empty-file hash `E3B0C442…`). Optional types §7.2 phrase **not**
applied (avoided optional scope expansion per authorization §4).
No other files edited; no dependencies, manifests, source, or
`.swarm\` touched; no git operations (none present/performed).

## 6. Unresolved limitations (recorded, not silently weakened)
Enum ordinal encoding detail and `PatternLabel.guard` retention shape
are Gate 5/Gate 3 implementation details (schema slots exist);
String hash dispatch remains a benchmark-stage optimization;
Option-slot overhead is bounded and Gate 6-measurable. OD-01…OD-12
statuses unchanged by R4. Nothing above is claimed implemented or tested.

**GATE 0-R4 IMPLEMENTATION COMPLETE — READY FOR INDEPENDENT REVIEW**
Gate 1 remains unauthorized. Gate 0 formal acceptance remains pending
independent review and owner decision.
