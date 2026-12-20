# GATE-0-R4_R3_INDEPENDENT_REVIEW — Java.TO.Rust v0.00

Independent read-only review of `GATE-0-R4_CORRECTION_PROPOSAL_R3.md`.
Proposal SHA-256 recomputed and verified:
`3AC2B79F62335CB69A0155FB345535446F7BCD31A39CF8B64A32D180FE52603B`
(matches supplied hash). No reviewed file was modified.

## 1. Files inspected

R3 proposal (full, L1–159); predecessors (original proposal, R2
proposal, both reviews — hashes verified: `408E10BB…`, `C0884F40…`,
`43F23D65…`, `D365CA27…`); underlying living docs re-read directly:
`java-parsing-ast-and-ir.md` §2/§4/rules 3,9,10, `translation-pipeline.md`
§§1–3, `acceptance-criteria.md` §1 + AC-V1-1b/2/12/13,
`type-construct-and-memory-mapping.md` §7.1–7.2. External authority
consulted for yield semantics: JLS §14.21 (yield target definition)
and §14.11.3 (switch execution/abrupt completion) via Oracle specs —
cited as **[JLS]** below, distinguished from project text.

## 2. Findings per requirement

### R-N1-1 labels: **PASS.** `Const | EnumConst{enum,name} | Default`
(R3 L50) with compile-time-constant restriction (L55–56) and duplicate
diagnosis (L97–98) covers default mid-list, enum-exhaustive, and
constant-fold duplicates. Const labels still typed as `IrExpr` at
sketch level — acceptable because semantic validation (constancy +
assignment-compatibility to selector type) is stated; no general
expressions can reach lowering in complete modules.

### R-N1-2 selector temp / null: **PASS.** Fresh typed slot per switch,
evaluated once, matching reads slot only (L62–68); null check via
G0R-D4 (catchable scopes get checked `Result` return — correct, since
selector-null NPE is otherwise observable by enclosing catches).
Primitive selectors correctly skip the check.

### R-N1-3 switch-level form: **PASS.** `form` only on statement
switch; expression switches arrow-implied; mixed forms
unrepresentable (L46–59). Colon bodies in expression context remain
semantic-diagnosed (preserved R2 constraint).

### R-N1-4 yield targeting: **FAIL as written — correction required (C1).**
R3 (L73–78) states target = "innermost enclosing switch context" and
that a nested *statement* switch makes yield illegal. **[JLS §14.21]**
defines the target as "the innermost enclosing **switch expression**",
with error only if no such target exists or a method/constructor/
initializer/lambda boundary intervenes; **[JLS §14.11.3]** switch-
statement execution explicitly propagates abrupt-yield completions to
the general switch-expression rule. Yield inside a statement switch
nested in an outer expression-switch block therefore **targets the
outer expression** (crossing the statement switch), contrary to R3.
Schema impact: none (yield node + context stack already adequate);
semantic rule text must be corrected: target = innermost enclosing
switch *expression*, crossing statement switches/loops/tries; illegal
only with no such target or a listed boundary intervening. Add corpus
case: yield inside nested statement switch (inside outer expr block)
produces the outer value. This is the review's one substantive
correction; it does not change any schema variant.

### R-N1-5 abrupt-completion lowering: **PASS.** Assign-then-unwind
like `return` through crossed finallys (L79–85) matches the existing
finally-duplication model (types §7.1: finally executes on abrupt
paths, its own abrupt completion supersedes). Nested finally copies
terminate by try-nesting depth (each duplication consumes one level;
a yield inside a copied finally assigns + unwinds without
re-expanding that level). Loop crossing is ordinary abrupt unwind.

### R-N1-6 distinct completions: **PASS.** break (loops/statement
switches/labeled only, never switch expressions), continue (loops),
return (method) kept distinct from yield (L86–91) — matches JLS
break/continue targeting rules.

### R-N1-7 completion validation: **PASS.** Definite-completion +
unreachable-after-yield/throw + exhaustiveness + duplicate labels
(L92–100); sealed selectors require `default` in v1 given pattern
exclusion — stated, scope-consistent.

## 3. Condition-specific verification (A–E)

- **A String equality: PASS.** Matching-operator table (R3 L29–34):
  String via `equals`, explicitly never identity opcode (IR rule 3
  distinction cited); hash dispatch deferred with equals-confirmation
  preserved for any future bucketing. **[JLS §14.11.3]** defines String
  switch equality via `equals` — proposal conforms exactly.
- **B PatternLabel: PASS.** AST-only placeholder with guard retention
  (L43–53); semantic `E02xx` + incomplete module preempts IR (mirrors
  records pipeline rule) — unsupported patterns cannot silently enter
  IR, and v1 scope is unchanged. (Guard retention beyond span/diagnostic
  text is parser-adapter detail, Gate 3.)
- **C Result slot: PASS with characterization note.** Direct
  if/else-expression lowering avoids slots for Expr/Throw-only
  switches (Throw diverging in expression position depends on OD-04's
  eventual error shape — translator detail, non-blocking). Block-arm
  `Option<T>` slot (L59–71): every non-abrupt path assigns by
  semantic proof (definite completion + exhaustiveness), abrupt paths
  (throw/return/break/continue/yield-to-outer) never reach the read —
  initialization guarantee holds *conditional on the semantic
  validator*, which is already a v1 requirement; the unwrap is dead
  code by that proof, and any validator bug surfaces as differential
  failure, not silent wrong value. Overhead claim ("expected optimized
  away for Copy scalars; one tag check otherwise") is appropriately
  hedged and measurable at Gate 6 — accepted as characterization, not
  as proven fact.
- **D Typo: PASS.** `SwitchArm` used uniformly in R3 proposed text;
  grep confirms remaining `SwitchSuperArm` hits only in historical
  proposal/review files.
- **E Yield-in-finally: PASS with legality note.** Targeting through
  finally (L80–84), precedence (finally abrupt completion supersedes
  pending, payload discarded/replaced; normal finally resumes pending
  with assigned slot standing, L85–91), and recursion termination
  (L92–95) all match JLS abrupt-completion execution for try-finally
  **[JLS §14.20.2/§14.21]** — no finally-specific yield prohibition
  exists in §14.21 (errors are only: no target, intervening
  method/ctor/initializer/lambda, void expression). The five Gate 5
  corpus cases (L96–101) appropriately include yield-in-finally
  variants as oracle-confirmed tests; if any variant proved illegal
  against `javac`, it converts to an expected-diagnostic case without
  schema change. Recorded as required corpus work, not a blocker.

## 4. N2: **PASS.** `IrMethod.kind == ctor` retained with generic
comment; enum-body sentence corrected (no constructors in enum-
constant bodies); initializer variant adopted consistently. No
threshold/scope effect (bodied constants diagnose in v1 regardless).

## 5. N3: **PASS.** S-01 collective wording mirrors S-02; AC-V1-1b
group denominator, AC-V1-13 per-method coverage, S-05 per-class
exception, and all thresholds verified unchanged against acceptance
text. No acceptance regression.

## 6. Regression & consistency

No contradictions found between R3 and pipeline (step 4 references
simply defer to rule 10), diagnostics ownership (E02xx semantic for
pattern/duplicate/completion validations), types §7.1 finally model,
or acceptance L-07/L-04. Proposed scope (§4 of R3) is exact and
minimal; the C1 targeting fix alters only rule text inside that same
IR-doc edit. Deferred items (enum ordinal encoding choice, String
hash dispatch, guard retention detail) remain correctly deferred to
Gate 5/benchmark stages and do not compromise the schema.

## 7. Final verdict: **ACCEPT WITH CONDITIONS**

The R3 proposal is semantically correct and minimal **except** the
yield-targeting rule (C1, §2 R-N1-4), which misstates Java semantics
for yields crossing intervening statement switches. **Condition C1
(required, text-only):** replace innermost-switch-context targeting
with JLS innermost-enclosing-switch-*expression* targeting (crossing
statement switches/loops/tries; illegal only absent such a target or
across method/constructor/initializer/lambda boundaries), and add the
nested-statement-switch yield corpus case to the E list. With C1
folded into the authorized R4 edit (same file, same scope), the
proposal is sufficient to authorize Gate 0-R4 execution as scoped.
This review authorizes nothing and accepts no gate on the owner's
behalf.

*Review complete (read-only honored; sole new file is this report).
Project remains v0.00 pending owner decision.*
