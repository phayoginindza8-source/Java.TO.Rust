# GATE-0-R4_CORRECTION_PROPOSAL — Java.TO.Rust v0.00

**Status: PROPOSAL ONLY.** Read-only investigation deliverable. No existing
document was modified to produce this file; no correction is applied or
authorized by it. Gate 1 remains unauthorized. Evidence tags:
**[Verified]** = read directly in current documents (path + lines cited).
**[Proposal]** = recommended future text, not current fact.
**[Java fact]** = Java language semantics (JLS-level), stated for design.

Outbox convention (verified): prior independent review lives at
`docs/architecture/GATE-0-R3_INDEPENDENT_REVIEW.md`; this proposal sits
beside it under the requested exact filename.

## 1. N1 — Switch block representation (Medium)

### 1.1 Evidence (verified)
- AST Expr includes `switch_expr (v1 arrow-form only)` (IR doc L38);
  AST Stmt (L39–40) is `block | if | … | switch | …` with **no `yield`
  node** and no arm-shape definition for either `switch` or
  `switch_expr`.
- IR Stmt (L90) has `switch{arrow|colon} | yield{value} | …` — but the
  statement-switch sketch carries no arm fields at all.
- IR Expr (L102): `switch_expr{selector, arms: [{labels: IrExpr[],
  result: IrExpr}]}` — arms can only hold a single expression.
- IR rule 10 (L183–195): block-form arms exist ("block arms assign via
  their `yield`", L186–190), desugaring to result slot + if/else.
- Acceptance L-07 (acceptance L25): "arrow switch expressions with
  `yield` (constant/enum labels)" is in v1 scope; patterns/guards
  diagnose (rule 10, L185–186). Gate report §11 lists switch
  expressions among included Java 21 features (pre-R3 text).

### 1.2 Root cause [Verified]
`yield` **[Java fact]** appears only inside block-form arrow arms
(`case 2 -> { …; yield v; }`). The R3-corrected sketch added
`switch_expr` with expression-only arms and an IR `yield` statement,
but never added (a) block arms to the arm union, nor (b) `yield` to the
AST statement inventory. Result: the one construct that makes `yield`
usable is unrepresentable, while rule 10's prose assumes it. Root cause =
arm body was modeled after expression arms only; statement-switch arms
were never sketched at all.

### 1.3 Semantics the representation must preserve [Java fact]
1. Arrow arms come in three body forms: expression, block (must complete
   with `yield` or abrupt completion), and `throw`. Colon arms are
   statement groups with fall-through (statement switches only).
2. `yield v` exits the enclosing switch expression with value `v`; it
   may appear nested in statements inside the block (including inside
   `try` — intervening `finally` blocks execute). It cannot cross a
   method/lambda boundary (lambdas excluded v1 regardless).
3. Expression switches must be exhaustive (all enum constants, or
   `default`); statement switches need not be (no match = no-op).
4. Selector `null` throws NPE before matching. String selectors match
   by `equals`; enum selectors by identity/ordinal.
5. Arrow arms never fall through; `break` in a statement-switch arrow
   block exits the switch.

### 1.4 Proposal [Proposal] — minimal unified arm union
Add one shared arm definition; reuse existing `yield` IR node; add no
new top-level constructs:

```text
# AST additions (§2)
Stmt: … | yield{value: Expr} | …                       # was missing
SwitchArm{ labels[], form: colon|arrow,
           body: ColonBody{stmts[]}                    # statement switch only
               | ArrowExpr{expr}
               | ArrowBlock{stmts[]}                   # stmts may contain yield
               | ArrowThrow{expr} }

# IR changes (§4)
switch_expr{selector, arms: IrSwitchArm[]}              # result: IrExpr → body below
switch{selector, arms: IrSwitchArm[], form: colon|arrow}  # arms field added
IrSwitchArm{ labels: IrExpr[], body: IrSwitchBody }
IrSwitchBody = Colon(IrStmt[]) | Expr(IrExpr) | Block(IrStmt[]) | Throw(IrExpr)
```

Lowering (rule 10 amendment): `Expr` arm → `result_slot = expr`;
`Block` arm → inline block, `yield{v}` → `result_slot = v` + jump to
switch end (routed through the same finally-duplication machinery as
`return`/`break`, so crossed `finally` blocks execute); `Throw` arm →
`throw expr`; `Colon` arms keep sequential fall-through lowering.
Semantic constraints (already implied, now explicit): colon arms only
in statement context; expression switches exhaustive or `E02xx`;
pattern/guard labels diagnose (unchanged); null selector → checked
access per G0R-D4 (catchable-scope `Result`).

**Before/after example.** Java:
`int f(int x){ return switch(x){ case 1 -> 10; case 2 -> { int t=x+1; yield t; } default -> throw new IllegalStateException(); }; }`
- Before: arm 2 unrepresentable (`result` must be one IrExpr; block stmts + yield have no home).
- After: arms = `[Expr(10), Block([local_decl t, yield(t)]), Throw(new …)]`; lowering assigns result slot per arm, yield in block assigns + exits.

### 1.5 Compatibility & rejected alternative
Scope unchanged: L-07 already includes arrow switch expressions with
`yield`; patterns/guards remain diagnosed; sealed-type switches in v1
therefore need `default` (pattern labels excluded) — stated, not new.
Alternative considered and rejected: diagnose block arms (keep
expression-only arms) — that would make L-07's "with `yield`" vacuous
(yield exists only in blocks), contradicting frozen acceptance scope.

## 2. N2 — Constructor membership in IrMember

### 2.1 Evidence (verified)
`IrMember = field(IrField) | method(IrMethod) | nested_type(IrTypeDecl)`
(IR doc L77). `IrMethod.kind` already includes `ctor` (L81). Rule 9
(L169) describes enum bodies as containing "fields/methods/
constructors/nested types". Constructors are therefore representable
*only implicitly* as `method(IrMethod{kind: ctor})`.

### 2.2 Root cause & determination
Root cause: R3 defined the union from `IrTypeDecl`'s field/method split
and carried constructors inside `IrMethod` (correct for normal classes),
then described enum bodies in prose including constructors without
restating the encoding. **Determination: implicit representation is
sufficient** — no information loss (signature, `explicit_ctor_call`,
body all live on `IrMethod`); an explicit `ctor(...)` variant would
duplicate the kind discriminator. What is missing is one clarifying
comment, not schema. **[Proposal]** amend L77 comment to:
`method(IrMethod) // incl. constructors (IrMethod.kind == ctor)`, and
rule 9 already agrees. (Related minor gap found: enum-body initializer
blocks are also class-body members; the L77 comment says "initializer
members" but the union has no initializer variant — **[Proposal]**
either add `initializer{is_static, body: IrStmt[]}` to the union (one
variant, future-proof) or narrow the comment. Since bodied constants
diagnose in v1 either way, this is completeness-only; recommended:
add the variant in the same one-line edit.)

## 3. N3 — S-01 denominator

### 3.1 Evidence (verified)
Acceptance L30: S-01 `Object,String,StringBuilder,CharSequence` —
"each ≥3 differential cases". S-02 (L31) was clarified in R3 to
group-collective ≥3; S-05 (L34) explicitly per-class ("each" for
HashMap/HashSet); S-03/04/06/07/08 are unqualified group ≥3.
AC-V1-1b (L113): "every stdlib group … ≥3 differential cases".
§1 preamble (L14): each included feature ≥3 cases — S-01 is one row.

### 3.2 Root cause & proposed minimal wording [Proposal]
Root cause: "each" was carried over from the pre-grouping prose; for
S-01 it ambiguously reads per-type (incl. `CharSequence`, an interface
exercisable only via String/StringBuilder — per-type counting would
double-count or be unsatisfiable as stated). The pre-existing design
(AC-V1-1b group wording + §1 row-as-feature) already implies
group-collective, mirroring S-02. Proposed replacement (one line):
`S-01 | stdlib: Object, String, StringBuilder, CharSequence (§1.3) —
**≥3 differential cases for the group collectively** (per-method
coverage is AC-V1-13's denominator)`. Thresholds and scope unchanged:
group minimum stays 3; nothing per-class is added or removed;
AC-V1-13 (per-method) still applies to every §1.3 method.

## 4. Impact on existing documents [Proposal]

| File | Change if R4 authorized |
|---|---|
| `docs/specifications/java-parsing-ast-and-ir.md` | §2: AST `yield` stmt + `SwitchArm` sketch; §4: `IrSwitchBody` union, `switch_expr` arms → `body`, stmt `switch` arms field, `IrMember` ctor comment (+ optional initializer variant); rule 10: block-arm/yield lowering sentence |
| `docs/specifications/acceptance-criteria.md` | L30 S-01 row wording only (N3). L-07 unchanged |
| `docs/development/gate-0-r3-revision-report.md` | Append-only R4 errata addendum (following established pattern; history untouched) |
| `docs/specifications/type-construct-and-memory-mapping.md` | *Optional sync:* §7.2 add "yield in switch blocks (IR rule 10)" watch-point phrase — not strictly required for consistency |
| All other docs (pipeline, Gate report, matrix, compat, diagnostics, roadmap, ops, testing, benchmarking, historical reviews) | **No change required** — pipeline step 4 already references IR rule 10; acceptance L-07 already includes the feature |

## 5. Regression risks
IR golden churn confined to switch-bearing cases (none exist yet —
corpus freezes at Gate 1, schema at Gate 5, so cost is near zero now and
grows later: another reason to fix at R4 rather than Gate 5). Lowering
risk concentrates in `yield` crossing `finally` (mitigation: corpus
case with yield-in-try/finally arm required by AC-V1-12-style suite).
Semantic risk: exhaustiveness over sealed types without pattern labels
(must diagnose or require `default` — stated above). N3 wording risk:
readers could misread collective as weakening — mitigated by citing
AC-V1-13 as the unaffected per-method denominator in the same line.

## 6. Additional findings
None beyond N1–N3 scope. Checked and clean: pipeline/rule-10 switch
references agree; L-07 text matches proposal; `IrMember` initializer
gap noted within N2 (§2.2) as the only adjacent item. No silent scope
change is proposed anywhere above.

## 7. Exact modification list if the owner authorizes Gate 0-R4
Required edits: (1) `java-parsing-ast-and-ir.md` §2/§4/rules 9–10;
(2) `acceptance-criteria.md` L30; (3) append-only addendum to
`gate-0-r3-revision-report.md`; (4) this proposal's successor revision
report (new file, following R2/R3 pattern). Optional: types §7.2 phrase.
Everything else untouched. Gate 1 remains unauthorized regardless.

*Proposal complete. No documents were modified in producing it.*
