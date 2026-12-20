# GATE-0-R4_CORRECTION_PROPOSAL_R2 — Java.TO.Rust v0.00

**Status: REVISED PROPOSAL ONLY.** Documentation-planning deliverable.
No existing document was modified to produce it; nothing here is
implemented or authorized. Gate 1 remains unauthorized.
Tags: **[Verified]** = read directly in current documents (cited);
**[Java fact]** = Java language semantics; **[Proposal-R2]** = proposed
future text in this revision.

## 0. Revision history & references

| Rev | Document | SHA-256 (verified this session) |
|---|---|---|
| Original proposal | `docs/architecture/GATE-0-R4_CORRECTION_PROPOSAL.md` | `408E10BB…FCC0644` (matches supplied hash) |
| Independent review | `docs/architecture/GATE-0-R4_INDEPENDENT_PROPOSAL_REVIEW.md` | `C0884F40…8A6` (recomputed, matches review delivery) |
| **This revision (R2)** | `docs/architecture/GATE-0-R4_CORRECTION_PROPOSAL_R2.md` | computed at delivery (reported by producer) |

This R2 supersedes only the *details* of the original proposal's §1.4
schema sketch: it incorporates review requirements R-N1-1…R-N1-6 (review
L31–70) and minor R-N1-7 (L71–74), the N2 wording qualification (review
L94–99), and confirms N3 (review §4). Original proposal file untouched.

## 1. N1 — Switch representation (revised)

### 1.1 Verified current state
AST Expr has `switch_expr` with no arm shape and Stmt has no `yield`
(IR doc L38–40); IR `switch_expr` arms are `{labels: IrExpr[],
result: IrExpr}` (L102) — no block arms, no `default`, no enum labels;
IR statement switch has no arm fields (L90). Rule 10 presupposes block
arms + yield (L183–195). Acceptance L-07 includes arrow switch
expressions with `yield`, constant/enum labels (L25).

### 1.2 Revised schema [Proposal-R2]

```text
# AST (§2) — SwitchArm shared by statement & expression switches
Stmt: … | switch{selector, form: colon|arrow, arms: SwitchArm[]} | yield{value: Expr} | …
Expr: … | switch_expr{selector, arms: SwitchArm[]} | …        # arrow only (no form field)
SwitchSuperArm{ labels: SwitchLabel[], body: ColonBody{stmts[]}      # colon: stmt switch only
                                       | ArrowExpr{expr}
                                       | ArrowBlock{stmts[]}         # may contain yield
                                       | ArrowThrow{expr} }
SwitchLabel = ConstLabel{expr} | EnumConstLabel{name} | DefaultLabel

# IR (§4)
switch{selector, form: colon|arrow, arms: IrSwitchArm[]}      # form at SWITCH level only
switch_expr{selector, arms: IrSwitchArm[]}                    # arrow implied
IrSwitchArm{ labels: IrSwitchLabel[], body: IrSwitchBody }
IrSwitchBody = Colon(IrStmt[]) | Expr(IrExpr) | Block(IrStmt[]) | Throw(IrExpr)
IrSwitchLabel = Const(IrExpr) | EnumConst{enum: TypeRef, name: String} | Default
```

Incorporations: **R-N1-1** label union (Default explicit; enum labels
are names resolved by `semantic` to `EnumConst{enum,name}`, never
general `IrExpr`s; `Const` restricted to compile-time constant
expressions by semantic validation). **R-N1-3** `form` lives on the
switch (statement) only — arms carry no form, homogeneity is enforced
by construction + semantic check; expression switches have no colon
form at all. AST `yield` added (was missing).

### 1.3 Lowering & semantic rules [Proposal-R2] (rule 10 replacement text sketch)
1. **R-N1-2 selector temp:** lowering allocates a fresh typed
   `selector_slot` (slot flag per its `IrType`) per switch node —
   nested switches get distinct slots — evaluates the selector exactly
   once into it, matching reads only the slot. Null selector (String/
   enum types): checked access before matching, via the G0R-D4
   catchable-scope rule (checked `Result` return inside catchable
   scopes, panic only where uncatchable).
2. Result slot (expression switches only): fresh slot of the
   switch expression's semantic type; `Expr` arm assigns it; `Throw`
   arm throws (no assignment, no common-type contribution);
   `Block` arm inlines its statements.
3. **R-N1-4 yield targeting:** `semantic` maintains a switch-context
   stack; `yield` is valid iff the innermost enclosing switch context
   is a switch *expression* in the same method (loops/tries don't
   change the target; a nested *statement* switch makes yield illegal
   even inside an outer expression switch's block; nested expression
   switch captures its own yields). Violations: `JTR-E0200s`.
4. **R-N1-5 yield as payload-carrying abrupt completion:** lowering
   `yield{v}` = evaluate `v` once → assign result slot → unwind every
   crossed construct exactly like `return` (crossed `finally` blocks
   execute via existing duplication machinery; a finally that itself
   completes abruptly — throw/return/break/yield — wins, discarding
   the assigned value accordingly) → jump to switch end. Plain goto
   without unwinding is explicitly non-conforming.
5. **R-N1-6 distinct completions preserved:** `return` → method exit;
   unlabeled `break` → innermost loop or *statement* switch (a switch
   expression is not a break target; no eligible target = diagnostic);
   `continue` → innermost loop; labeled break/continue → their labels.
   None is rewritten to `yield`/result assignment. In statement-switch
   arrow blocks, `break` exits the switch (no result slot exists).
6. **R-N1-7 completion validation (semantic):** expression-switch block
   arms must not complete normally (must yield/throw/return/break/
   continue on all paths); unreachable statements after `yield`/
   `throw` diagnose as `javac` does. Exhaustiveness: expression
   switches exhaustive (all enum constants, or `default`) else
   `E02xx`; statement switches need not be. Duplicate constant labels,
   duplicate enum labels, and multiple `default`s diagnose. Sealed
   supertype selectors without pattern labels (v1-excluded) therefore
   require `default` — unchanged scope statement.

### 1.4 Before/after examples
Java: `int f(E e,int x){ return switch(e){ case A -> 1; case B -> { int t=x+1; yield t; } default -> throw new IllegalStateException(); }; }`
- **Before (current IR):** `default` unencodable; block arm unrepresentable.
- **After (R2):** `switch_expr{selector_slot=e, arms:[{labels:[EnumConst{E,A}], body:Expr(1)}, {labels:[EnumConst{E,B}], body:Block([local_decl t, yield(t)])}, {labels:[Default], body:Throw(new …)}]}`; lowering: eval selector once → null-check → match enum identity/ordinal → assign/execute arm → yield assigns result then unwinds.

Statement colon example: `switch(s){ case 1: a(); default: b(); case 2: c(); break; }` — R2: `form: colon`, arms `Colon` bodies in source order, fall-through incl. through mid-list `default`, `break` exits switch; no-match without `default` = no-op. Nested case: `yield` inside a statement switch nested in an expression-switch block → `E02xx` (R-N1-4), while `yield` directly in the outer block inside `try/finally` → finally runs, then result propagates (R-N1-5).

### 1.5 Technical verification (by reasoning against §1.3 rules; nothing implemented)
| Case | Handling in R2 design |
|---|---|
| Stmt colon fall-through / mid default / no-match | Colon bodies sequential; Default is positioned label; no-match no-op |
| Stmt arrow expr/block/throw | No fall-through; block `break` exits switch; return/continue preserved (R-N1-6) |
| Expr arrow expr arm | result-slot assignment; exhaustiveness checked |
| Expr block arm + yield | Block body + R-N1-4 targeting + R-N1-5 unwind; normal completion diagnosed (R-N1-7) |
| Throw arms (both forms) | Throw body; propagates as exception; no result contribution |
| Default / enum labels | Explicit union variants (R-N1-1); duplicates diagnosed |
| Nested switches | Independent selector/result slots; yield binds innermost expr switch |
| Nested try/finally + yield | Abrupt-completion unwind executes crossed finallys first (§1.3.4) |
| Exceptions (selector/arm/finally) | Selector/arm exceptions propagate; finally abrupt completion overrides yield value |
| Return/break/continue in arms | Distinct targets preserved (R-N1-6) |
| Yield propagation | Payload assigned before unwinding; nested loops/tries crossed correctly |

Additional gaps found during this check (incorporated above, same edit):
duplicate-label and multiple-default validation; constant-expression
restriction for `Const` labels; block-arm definite-completion +
unreachable-after-yield validation. No further schema variants needed;
`yield` inside a crossed `finally` is representable (same statement
node) and its precedence follows abrupt-completion rules — recorded as
an outstanding verification corpus case (§4), not a schema gap.

## 2. N2 — Constructor membership (revised wording)

[Verified] `IrMethod.kind` includes `ctor` (IR doc L81); `IrMember`
union (L77) omits it. [Proposal-R2] retain discriminator; amend the
union comment to `method(IrMethod) // incl. constructors where legal
(IrMethod.kind == ctor)` **and** amend rule 9's enum-body sentence to
drop "constructors" for enum bodies specifically (enum-constant
anonymous-subclass bodies do not declare constructors **[Java fact]**;
review L94–96). Adopt proposal's optional `initializer{is_static,
body: IrStmt[]}` variant in the same line for union completeness
(bodied constants diagnose in v1 regardless).

## 3. N3 — S-01 denominator (incorporated as approved)

[Proposal-R2] replace acceptance L30 suffix with S-02's clarified form:
`— **≥3 differential cases for the group collectively** (per-method
coverage is AC-V1-13's denominator)`. Preserved: minimum stays 3
(group), AC-V1-13 per-method coverage unchanged, S-05 per-class
exception untouched, AC-V1-1b already group-worded (no edit needed).

## 4. Regression analysis & outstanding questions

Regression: IR golden churn confined to future switch cases (none
exist yet; schema freeze is Gate 5) — near-zero cost now, growing
later. Semantic complexity added: yield-target stack, definite-
completion, duplicate-label checks (all `semantic` E02xx validations,
no new crates/ODs). Lowering risk remains yield-through-finally
correctness — representation supports it; proof is Gate 5 corpus work.
**Outstanding questions (non-blocking for R4 authorization):**
OQ1 yield-inside-crossed-finally corpus case must be in AC-V1-12 suite
at Gate 5; OQ2 enum-label encoding (`EnumConst{name}` + semantic
ordinal resolution) vs ordinal baked in IR — either fits sketch,
decide at schema freeze; OQ3 String-switch matching via repeated
`equals` vs tables — performance detail for benchmark spec, not schema.

## 5. Exact proposed modification scope if R4 authorized
(1) `java-parsing-ast-and-ir.md`: §2 AST `yield`+`SwitchArm`+label
union; §4 `IrSwitchLabel`/`IrSwitchBody`, switch-level `form`, arms on
statement switch; rules 9–10 rewrite (label validation, selector temp,
yield targeting/abrupt completion, distinct break/continue/return,
completion validation); `IrMember` comment + initializer variant +
rule-9 enum sentence. (2) `acceptance-criteria.md` L30 only.
(3) Append-only R4 addendum to `gate-0-r3-revision-report.md`.
(4) New Gate 0-R4 revision report. Optional: types §7.2 yield
watch-point phrase. All else untouched.

## 6. Self-assessment
All six R-N1 requirements and R-N1-7 are incorporated above with
schema-level precision; N2/N3 carry the review's qualifications; three
additional validation gaps were found and folded into the same edit
scope (§1.5). The design remains minimal (one arm union, one label
union, no new top-level kinds, no scope change). **Not** claimed:
implementation, tests, or empirical verification — none exist.
Ready for owner decision on authorizing Gate 0-R4 as scoped in §5.

*Proposal R2 complete. No existing documents were modified.*
