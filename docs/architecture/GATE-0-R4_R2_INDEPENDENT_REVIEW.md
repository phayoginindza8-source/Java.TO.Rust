# GATE-0-R4_R2_INDEPENDENT_REVIEW — Java.TO.Rust v0.00

Independent read-only review of `GATE-0-R4_CORRECTION_PROPOSAL_R2.md`.
Proposal SHA-256 verified this session:
`43F23D653C0559D9EEBF844400BBB4C58CC329BAA9DA0B0ED955A052A952E264`
(matches supplied hash). No reviewed document was modified; this
review authorizes nothing.

## 1. Files inspected

R2 proposal (full, L1–187); original proposal + prior review (hashes
re-verified); underlying evidence re-read directly:
`java-parsing-ast-and-ir.md` §2 (L28–42), §4 sketch (L65–112), rules
9–10 (L159–195); `translation-pipeline.md` §§1–3;
`acceptance-criteria.md` §1/AC-V1-1b (S-rows L30–37, AC L113);
`type-construct-and-memory-mapping.md` §7.1–7.2 (L185–229: finally
duplication, abrupt completions); `gate-0-architecture-report.md` §11.
Tags: **[Verified]** current text · **[Java fact]** language
semantics · **[Gap]** deficiency in proposal-as-written.

## 2. N1 — Switch representation: **PASS WITH REQUIRED CLARIFICATIONS**

Verified incorporated: shared `IrSwitchBody` union (Colon/Expr/Block/
Throw, proposal L49); AST `yield` added (L37); switch-level `form`,
arms form-free (L46–47, incorp. text L56–59); unified arms for stmt/
expr contexts with colon restricted to statements (L39 comment,
L83–85 constraints).

Per-requirement verdicts:
- **R-N1-1 labels — PASS.** `Const(IrExpr) | EnumConst{enum,name} |
  Default` (L50) encodes default explicitly and enum labels as
  resolved names, never general expressions; const restriction to
  compile-time constants stated (L55–56). Example (L103–105) now
  encodable end-to-end (EnumConst A/B, Default→Throw, Block+yield).
- **R-N1-2 selector temp — PASS.** Fresh typed slot per switch node,
  evaluated once, matching reads slot only, distinct slots nested
  (L62–68); null check via G0R-D4 catchable-scope rule (correctly
  scoped to reference selector types String/enum).
- **R-N1-3 switch-level form — PASS.** Form on statement switch only;
  expression switches formless-arrow; homogeneity by construction
  (L46–47, L56–59). Mixed colon/arrow unrepresentable.
- **R-N1-4 yield targeting — PASS.** Innermost-switch-context stack;
  valid only if innermost is an expression switch; intervening
  statement switch illegal; loop/try nesting doesn't retarget (L73–78).
- **R-N1-5 abrupt-completion lowering — PASS.** Assign-then-unwind
  like `return` through crossed finallys (L79–85), finally's own
  abrupt completion (incl. yield) wins — consistent with types §7.1
  finally-duplication model. Plain-goto non-conformance stated.
- **R-N1-6 distinct completions — PASS.** return/break/continue keep
  Java targets; break cannot target a switch expression; none
  rewritten to yield (L86–91); statement-switch arrow-block break
  exits switch (no result slot) — correct.
- **R-N1-7 completion validation — PASS.** Block arms must not
  complete normally; unreachable-after-yield/throw diagnosed;
  exhaustiveness + duplicate-label/default validation (L92–100).
  Additional folded-in gaps (duplicate const folding, constant-label
  restriction) verified present at L124–127.

**Residual gaps (clarification-level, same edit scope):**
(a) *String matching operator unstated in lowering rules.* Proposal
§4-OQ3 mentions `equals` only as a performance alternative; nothing in
§1.3 forbids an identity-opcode lowering for String labels — IR
distinguishes identity vs value equality (IR rule 3), so the R4 text
must state String labels match by **value equality (`equals`)**, enum
by ordinal/identity, integral by value. (String is final, so equals
chain is observationally exact; hash-table dispatch is performance-only.)
(b) *AST pattern labels have no placeholder.* `SwitchLabel` (L43) has
no pattern variant, yet pattern labels must parse far enough to
diagnose `E02xx`; add `PatternLabel{unsupported}` AST variant (IR side
never receives it — semantic preempts, mirroring records).
(c) *Result-slot initialization* for generated Rust (slot must be
initialized before the arm chain; unreachable-on-exhaustive-paths
sentinel is a translator detail) — one sentence in rule 10 prevents a
Gate 6 rediscovery. (d) Editorial: AST sketch names the arm type
`SwitchSuperArm` (L39) vs `SwitchArm` everywhere else — fix to
`SwitchArm` in R4 text.

## 3. N2 — Constructors: **PASS**

Verified: `IrMethod.kind` includes `ctor` (IR doc L81) carrying
signature/`explicit_ctor_call`/body; proposal retains discriminator,
adds generic ctor comment, and — per review note (a) — drops
"constructors" from the enum-body sentence (enum-constant
anonymous-subclass bodies declare no constructors **[Java fact]**,
proposal L138–140). Optional `initializer{…}` variant (L140–142) is
harmless completeness. No schema change beyond comment/variant line.

## 4. N3 — S-01 denominator: **PASS**

Verified against acceptance: S-01 row (L30) replaced wording mirrors
S-02 collective form (L31) incl. AC-V1-13 denominator pointer;
AC-V1-1b (L113) already group-worded; §1 preamble row-as-feature
(L14) supports group reading; S-05 per-class "each" (L34) untouched
by proposal. Threshold unchanged (group ≥3); per-method AC-V1-13
unchanged; no scope change. Proposal §3 accurately states all three
preservations.

## 5. Outstanding-question classifications (proposal §4)

1. **Yield-in-finally — NON-BLOCKING, clarification required.**
   Representation is correct: `yield` is a statement node usable in a
   finally block lexically inside the arm; target stack still binds it
   to the enclosing expression switch; finally-duplication lowering
   terminates structurally (duplicated finally executes once per path,
   its yield reassigns + unwinds — no infinite regress), and
   abrupt-completion precedence (finally wins over pending try
   completion) is exactly proposal L82–84. But proposal only names
   *crossed* finally (OQ1 corpus case); R4 text should add one sentence
   legitimizing yield-*in*-finally + a Gate 5 corpus case
   (yield-in-finally overriding a try-arm yield). Not a schema gap.
2. **Enum ordinal encoding — CORRECTLY RESOLVED (deferred detail).**
   `EnumConst{enum: TypeRef, name}` is semantically complete: whole-
   program resolution maps (enum,name)→ordinal deterministically at
   lowering; baking ordinal into the sketch is unnecessary. Decide at
   schema freeze (Gate 5) as proposal OQ2 states.
3. **String-switch matching — NON-BLOCKING, clarification required.**
   Semantics must be equals-based (see §2a); repeated-`equals` chain
   (current de-facto proposal) is observably correct. Hash-dispatch
   optimization is correctly deferred to benchmarks (proposal OQ3).

## 6. Additional findings

- (b)/(c)/(d) in §2 above are the only new items; no contradictions
  with pipeline (step 4 references rule 10 generically — still
  accurate), diagnostics ownership (E02xx validations consistent), or
  acceptance scope (L-07 unchanged) were found. No silent scope
  change: block arms were already inside L-07's "with yield" scope.
- Proposal §1.5 table claim "nested loops/tries crossed correctly"
  is endorsed only under R-N1-5's unwind-equals-return reading
  (§1.3.4 of proposal) — R4 text should keep that equivalence
  sentence verbatim to avoid a future plain-goto misreading.

## 7. Exact correction scope (conditions folded into R4 execution)

Identical to proposal §5, plus within the same IR-doc edit:
(i) rule-10 sentence: String labels match by `equals` value equality
(enum by ordinal, integral by value); (ii) AST `PatternLabel`
placeholder variant (semantic-diagnosed, never lowered);
(iii) result-slot initialization note; (iv) `SwitchSuperArm`→
`SwitchArm` typo fix; (v) yield-in-finally legitimizing sentence +
corpus-case note. Acceptance edit: L30 only (unchanged). Addendum +
new R4 revision report as proposed. Nothing else.

## 8. Final verdict: **ACCEPT WITH CONDITIONS**

R-N1-1…7 are incorporated at schema precision; N2/N3 pass cleanly;
the design is minimal and internally consistent. Conditions are the
five one-sentence clarifications in §2/§7 — all inside the already-
scoped R4 edits, none altering architecture, scope, or thresholds.
With them folded in, the R4 proposal as revised may be executed when
the owner authorizes Gate 0-R4. This review authorizes nothing and
accepts no gate on the owner's behalf.

*Review complete (read-only honored; sole new file is this report).
Project remains v0.00 pending owner decision.*
