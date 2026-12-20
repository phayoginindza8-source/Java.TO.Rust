# GATE-0-R4_INDEPENDENT_PROPOSAL_REVIEW — Java.TO.Rust v0.00

Independent read-only review of `GATE-0-R4_CORRECTION_PROPOSAL.md`
(SHA-256 verified: `408E10BB…FCC0644`, matches the supplied hash).
No reviewed document was modified. This review authorizes nothing.

## 1. Files inspected

Proposal (full read) plus underlying evidence re-read directly:
`java-parsing-ast-and-ir.md` §§2/4/rules 9–10 (AST L28–42, IR sketch
L65–112, rules L150–195), `translation-pipeline.md` §§1–3,
`acceptance-criteria.md` §1 (L17–38) + AC-V1-1b (L113),
`type-construct-and-memory-mapping.md` §7.1–7.2 (exceptions/finally
model), `gate-0-architecture-report.md` §11 (switch expressions
pre-existing in scope). Greps: `switch_expr|yield|IrMember|S-01`,
constructor-kind references. Tags: **[Verified]** current text;
**[Java fact]** language semantics; **[Gap]** proposal deficiency.

## 2. N1 technical & semantic assessment — direction correct, details incomplete

**What is sound [Verified]:** a single shared arm union reused by
statement and expression switches is the minimal correct shape;
`Colon | Expr | Block | Throw` covers all four Java arm body forms
**[Java fact]**; block arms + AST `yield` close exactly the R3 gap;
result-slot lowering matches existing IR rule 10; colon fall-through
stays statement-only; patterns/guards stay diagnosed (no scope growth —
L-07 already included arrow switch expressions with `yield`).

**Required corrections to the proposal text before/with R4 execution:**

- **R-N1-1 (blocker-level detail): no `default`, no enum-label form.**
  `labels: IrExpr[]` (proposal L73) cannot encode `default` (no
  expression; empty-list convention never stated) and cannot encode
  enum labels, which in Java are unqualified constant names, not
  general expressions (proposal's own example at L88 uses `default`).
  **[Required]** label union: `Const(IrExpr) | EnumConst(ref/ordinal) |
  Default`, with semantic restriction to compile-time constants.
- **R-N1-2: selector single evaluation unstated.** Lowering (proposal
  L77–81) creates only a result slot; if the selector expression were
  re-evaluated per arm, side effects would duplicate **[Java fact]**.
  **[Required]** one typed selector temp slot, evaluated once, null-
  checked once (G0R-D4 catchable-scope rule applies).
- **R-N1-3: mixed colon/arrow must be prohibited at switch level.**
  Proposal puts `form` per arm (AST L64) *and* per switch (IR stmt,
  L72) — redundant, and per-arm form would license mixed switches,
  which Java forbids **[Java fact]**. **[Required]** form lives on the
  switch only; arms homogeneous.
- **R-N1-4: yield target resolution through nested constructs.**
  Proposal L46–49 says "enclosing switch expression" but never defines
  the intervening-statement-switch case: `yield` inside a nested
  *statement* switch inside an outer expression-switch block targets
  the inner statement switch and is illegal there **[Java fact]**.
  **[Required]** rule: target = innermost enclosing switch construct;
  valid only if it is an expression switch; nested loop/try nesting
  inside the block is fine (see R-N1-5).
- **R-N1-5: yield lowering vs. finally/loop crossing underspecified.**
  "Jump to switch end routed through finally-duplication" is right in
  principle (types §7.1 L209–210: finally executes on return/break/
  continue paths) but a plain goto is wrong when `yield` sits inside
  loops/tries within the block: it must behave as a payload-carrying
  abrupt completion (assign result, then unwind like `return` through
  every crossed `finally`). **[Required]** state that equivalence
  explicitly; corpus case: yield inside try/finally in a block arm.
- **R-N1-6: break/continue/return interactions unstated.** Inside a
  switch-expression block arm, unlabeled `break`/`continue` target an
  *outer* loop (or diagnose if none), `return` exits the method —
  none of them assigns the result slot **[Java fact]**. Proposal L54
  covers only break-exits-statement-switch. **[Required]** one
  sentence: these completions are not rewritten to yield; lowering
  keeps them as distinct abrupt completions.
- **R-N1-7 (minor):** block-arm completion validation (normal completion
  without yield/throw/abrupt = error) is implied at proposal L43–44 but
  lowering text should name it a `semantic` validation, incl.
  unreachable-after-yield handling.

With R-N1-1…6 incorporated (all within the same IR-doc edit the
proposal already lists), the representation covers the complete v1
switch scope: statement colon/arrow, expression arrow
expr/block/throw, nested switches (fresh result+selector slots per
switch expression), nested try/finally, and exception propagation
(selector/arm exceptions propagate; finally overrides preserved via
existing duplication machinery). No new top-level node kinds are needed
beyond the proposal's union — `Throw(IrExpr)` correctly needs no
common-type contribution **[Java fact]**.

## 3. N2 assessment — **PASS**

Verified: `IrMethod.kind` includes `ctor` (IR doc L81) and carries
signature, `explicit_ctor_call`, and body; `IrMember` (L77) omits a
ctor variant while rule 9 prose (L169) lists constructors for enum
bodies. The proposal's determination is correct: implicit encoding
loses nothing, an explicit `ctor(...)` variant would duplicate the
discriminator, and a one-line comment resolves the ambiguity. Two
minor notes: (a) strictly, an enum constant's anonymous-subclass body
cannot declare constructors in Java, so R4 edit should either keep the
comment generic (IrMember generally) or drop "constructors" from the
enum-body sentence — wording hygiene, not schema; (b) the proposal's
optional `initializer{…}` variant for the same union line is harmless
and future-proof. Either disposition is acceptable.

## 4. N3 assessment — **PASS**

Verified against acceptance text: S-01 (L30) "each ≥3" vs. S-02
collective clarification (L31), S-05's explicit per-class "each"
(L34), AC-V1-1b group-level wording (L113), and §1 row-as-feature
preamble (L14). The proposal's replacement sentence mirrors S-02
exactly (collective ≥3 + AC-V1-13 per-method denominator), changes no
threshold (group minimum was already 3 under AC-V1-1b), removes no
coverage (AC-V1-13 applies per-method to all §1.3 methods incl.
`CharSequence` ops via String/StringBuilder), and preserves S-05's
deliberate per-class exception. No scope change. The root-cause
reading (per-type counting for an interface-only entry is ill-defined)
is accurate.

## 5. Missing cases & architectural risks

Beyond R-N1 items: (a) sealed-type expression switches without
`default` — proposal correctly requires `default` in v1 (patterns
excluded), but R4 text should say semantic diagnoses non-exhaustive
sealed switches rather than emitting a fall-through **(covered by
R-N1-1 default encoding)**; (b) String-selector lowering via repeated
`equals` is fine but should be named (avoid hash-switchcodegen
assumptions); (c) proposal §6 "no additional findings" is slightly
overbroad given (a)/(b) are findings *about the proposal* — harmless,
corrected by this review. No architectural risk beyond golden churn
(proposal §5 assessment endorsed: near-zero cost pre-Gate-5); no new
OD, dependency, or scope arises from any item here.

## 6. Exact modification scope (if R4 authorized with conditions)

Identical to proposal §7, with R-N1 wording folded into the same edits:
(1) `java-parsing-ast-and-ir.md` — AST `yield`+`SwitchArm`, IR
`IrSwitchBody` + label union (R-N1-1) + switch-level `form` (R-N1-3),
selector temp + yield-as-abrupt-completion + yield-target rule
(R-N1-2/4/5/6) in rules 9–10, `IrMember` ctor comment (N2);
(2) `acceptance-criteria.md` L30 only (N3);
(3) append-only addendum to `gate-0-r3-revision-report.md`;
(4) new R4 revision report. Optional types §7.2 yield watch-point
phrase (proposal §4) endorsed as cheap consistency. Nothing else.

## 7. Final verdict: **ACCEPT WITH CONDITIONS**

The proposal is technically sound in direction, minimal, and
scope-faithful; N2 and N3 are fully resolved by it as written. N1's
union design is correct but incomplete in the six enumerated details
— none requires redesign, all fit inside the single IR-doc edit
already scoped. **Condition:** the authorized R4 edit must incorporate
R-N1-1…R-N1-6 (label union incl. default/enum, selector temp,
switch-level form, yield targeting, yield-as-abrupt-completion
lowering, break/continue/return non-rewrite). With those incorporated,
the proposal may be implemented at Gate 0-R4 as scoped. This review
accepts nothing on the owner's behalf and authorizes no gate.

*Review complete (read-only honored; sole new file is this report).
Project remains v0.00 pending owner decision on R4.*
