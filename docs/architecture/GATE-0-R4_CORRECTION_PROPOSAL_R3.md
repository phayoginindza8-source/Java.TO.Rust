# GATE-0-R4_CORRECTION_PROPOSAL_R3 — Java.TO.Rust v0.00

**Status: REVISED PROPOSAL ONLY.** Documentation-planning deliverable.
No existing document was modified; nothing is implemented or authorized.
Gate 1 remains unauthorized. Tags: **[Verified]** current text (cited);
**[Java fact]** language semantics; **[Proposal-R3]** new/changed text
proposed by this revision.

## 0. Revision history & references

| Rev | Document | SHA-256 (recomputed this session) |
|---|---|---|
| Proposal v1 | `GATE-0-R4_CORRECTION_PROPOSAL.md` | `408E10BB…FCC0644` |
| Proposal review | `GATE-0-R4_INDEPENDENT_PROPOSAL_REVIEW.md` | `C0884F40…8A6` |
| Proposal R2 | `GATE-0-R4_CORRECTION_PROPOSAL_R2.md` | `43F23D65…E264` |
| R2 independent review | `GATE-0-R4_R2_INDEPENDENT_REVIEW.md` | `D365CA27BAE9185F24ED91E750334B0F6F8C0A91A96D23FE519573CD10250CF6` |
| **This revision (R3)** | `GATE-0-R4_CORRECTION_PROPOSAL_R3.md` | computed at delivery (producer-reported) |

R3 supersedes R2 §1.2–1.3 *details only*, incorporating review
conditions A–E below. Everything accepted in R2 (R-N1-1…R-N1-7 schema
and rules, N2, N3) is preserved verbatim in substance; R3 additions are
marked. All predecessor files untouched.

## 1. Incorporated conditions

### A. String switch equality (condition a)
**[Proposal-R3]** Rule 10 gains an explicit matching-operator table —
matching is never IR identity (`==` on references, IR rule 3):
| Label kind | Comparison against selector temp |
|---|---|
| `Const` integral/char | value equality at selector type |
| `Const` String | **`equals` value equality** (String is final; receiver is the null-checked selector temp) |
| `EnumConst` | ordinal/identity equality (equivalent for enums) |
| `Default` | matches iff no other label matches |
Hash-based dispatch is deferred to benchmarking/optimization (any
future hash bucketing must still confirm with `equals`); v1 lowering
is a linear if/else equality chain. This forecloses identity-opcode
mis-lowering of String labels.

### B. PatternLabel placeholder (condition b)
**[Proposal-R3]** AST label union gains exactly one diagnostic variant:
```text
SwitchLabel = ConstLabel{expr} | EnumConstLabel{name} | DefaultLabel
            | PatternLabel{pattern: Unsupported, guard?: Expr}   # NEW (AST only)
```
`semantic` diagnoses any `PatternLabel` (incl. guarded forms)
`JTR-E0200s`; its module is incomplete and never reaches IR as
complete — the IR label union deliberately gains **no** pattern
variant (preemption, mirroring records). Pattern-switch support is
**not** enabled; v1 scope and the unsupported-feature policy are
unchanged. The AST placeholder exists solely so pattern labels parse
to a structured diagnostic instead of a parse failure or misclassification
as constant expressions.

### C. Rust result-slot initialization (condition c)
**[Proposal-R3]** Two lowering shapes, no `unsafe`, no observable cost:
1. *All arms `Expr`/`Throw` (no blocks):* translator emits a Rust
   if/else **expression** directly — no slot exists at all.
2. *Any `Block` arm:* translator allocates `result_slot: Option<T> =
   None` (T = switch expression type), assignments become
   `result_slot = Some(v)`, and the post-chain read unwraps. The
   unwrap-unreachable/`None` path is **dead by proof**:
   `semantic`'s definite-completion + exhaustiveness validation
   (R-N1-7) guarantees every non-abrupt path assigns before the read,
   and abrupt paths (throw/return/break/continue) never reach it.
   The option discriminant is the only overhead and is expected to be
   optimized away for Copy scalars; reference types pay one tag check
   per switch expression. Initialization is thus a compile-time
   proof artifact, never observable behavior. (Discriminant-free
   direct-expression lowering for block arms remains a Gate 6
   optimization candidate, measured — not assumed.)

### D. Typographical correction (condition d)
`SwitchSuperArm` (R2 proposal L39 sketch) → **`SwitchArm`** in all
proposed schema text (AST + IR names identical). No other occurrences
exist in living docs (verified by grep in R2 review §2d).

### E. Yield inside finally (condition e)
**[Proposal-R3]** Rule 10 gains an explicit paragraph:
- *Targeting:* a `try`/`finally` inside a switch-expression arm block
  does not create a switch context; a `yield` in its `finally` targets
  the same innermost enclosing switch expression (R-N1-4 stack
  unchanged by try/finally nesting). Yield in a finally inside a
  *statement* switch arm remains illegal (`E02xx`).
- *Precedence:* when the try body completes (normally or abruptly —
  including by `yield`), the finally block executes; if the finally
  itself completes abruptly (yield/return/break/continue/throw), that
  completion **supersedes** the pending one (a pending yield's payload
  is discarded; a finally-`yield` payload replaces it). If the finally
  completes normally, the pending completion resumes (result slot
  already assigned stands).
- *Lowering:* finally-duplication (existing machinery, types §7.1)
  copies the finally onto the yield path exactly once per try level;
  a yield inside that copy assigns and unwinds without re-expanding
  itself — recursion terminates by try-nesting depth.
- *Gate 5 corpus requirement (recorded):* AC-V1-12 suite gains five
  named cases — (i) yield in try body, finally normal (value stands);
  (ii) finally yields, overriding try-body yield; (iii) finally throws
  overriding pending yield; (iv) yield only in finally on normal try
  completion; (v) yield crossing loop+try/finally. Recorded in exact
  scope §4 below; thresholds unchanged.

## 2. Preserved design (unchanged from R2, re-verified)
Label union + const restriction; selector temp single-eval + G0R-D4
null check; switch-level `form`; yield targeting stack; yield as
payload-carrying abrupt completion; distinct break/continue/return
targets; definite-completion/unreachable/duplicate validation;
exhaustiveness (sealed selectors need `default` in v1); N2 (ctor via
`IrMethod.kind`, enum-body sentence corrected, initializer variant);
N3 (S-01 group-collective wording, AC-V1-13 untouched, S-05 exception
untouched). No threshold, scope, or decision changes.

## 3. Technical re-verification (reasoning only; nothing implemented)
| Case | R3 handling |
|---|---|
| Stmt colon fall-through, mid `default`, no-match | Colon bodies in order; Default positioned; no-match no-op |
| Stmt arrow expr/block/throw | No fall-through; block break exits switch; return/continue preserved |
| Expr arrow expr arms | Direct if/else expression (no slot) or slot assign; exhaustive checked |
| Expr block arms + yield | Block body; target stack; abrupt-completion unwind (R-N1-5) |
| Throw arms | Propagate; no result contribution |
| Default/enum labels | Explicit variants; duplicates diagnose |
| String labels | **equals value equality (A)**; null selector checked first |
| Pattern labels | AST placeholder → `E02xx`, IR never receives (B) |
| Nested switches | Fresh selector/result slots; innermost targeting |
| Nested try/finally, yield in/crossing finally | Precedence rules (E); duplication terminates by nesting depth |
| Exceptions | Selector/arm/finally propagation; finally abrupt completion overrides yield |
| Return/break/continue/yield | Four distinct completions, never merged (R-N1-6) |
| Result-slot reads | Option-slot dead-unreachable path proven by semantic validation (C) |
| N2/N3 | Unchanged from R2 (verified PASS in prior review) |

## 4. Exact proposed modification scope if R4 authorized
(1) `java-parsing-ast-and-ir.md`: §2 AST `yield`/`SwitchArm`(D)/
`SwitchLabel` incl. `PatternLabel`(B); §4 label+body unions,
switch-level `form`, arms on statement switch; rules 9–10 rewrite
incl. matching-operator table (A), selector/result-slot rules (C),
yield-in-finally paragraph (E), `IrMember` comment + initializer
variant + enum-body sentence (N2). (2) `acceptance-criteria.md`:
L30 (N3) + AC-V1-12 five-case enumeration (E). (3) Append-only addendum
to `gate-0-r3-revision-report.md`. (4) New Gate 0-R4 revision report.
Optional: types §7.2 yield watch-point phrase. All else untouched.

## 5. Regression analysis & remaining questions
Regression: schema-golden churn confined to future switch cases (none
exist; freeze is Gate 5); semantic validators (target stack, definite
completion, duplicate labels) are the only complexity growth; Option-
slot overhead is bounded and measurable (Gate 1 baseline list already
preserved). **Remaining questions (non-blocking):** RQ1 enum ordinal
vs name-resolved-at-lowering — decide at Gate 5 freeze (either fits
schema); RQ2 String hash-dispatch — benchmark-stage optimization only;
RQ3 `PatternLabel.guard` expression retention detail for parser
adapter — diagnostic fidelity only, Gate 3. No new ODs.

## 6. Self-assessment
Conditions A–E incorporated at schema precision; all R-N1-1…7, N2, N3
preserved; verification table re-checked case-by-case by reasoning
(no implementation exists to test). Ready for owner decision on
authorizing Gate 0-R4 exactly as scoped in §4.

*Proposal R3 complete. No existing documents were modified.*
