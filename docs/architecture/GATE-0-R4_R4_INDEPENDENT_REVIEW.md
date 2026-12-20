# GATE-0-R4_R4_INDEPENDENT_REVIEW — Java.TO.Rust v0.00

**Review type:** strictly read-only independent audit of the actual Gate 0-R4 implementation.  
**Verdict:** **PASS WITH CONDITIONS**  
**Date:** 2026-12-20

This review evaluates the implementation itself, not the implementation report's
self-assessment. No implementation file was modified during this audit.

## 1. Exact files inspected

| Purpose | Exact path |
|---|---|
| R4 implementation report | `docs/development/gate-0-r4-revision-report.md` |
| R3 correction proposal | `docs/architecture/GATE-0-R4_CORRECTION_PROPOSAL_R3.md` |
| R3 independent review | `docs/architecture/GATE-0-R4_R3_INDEPENDENT_REVIEW.md` |
| AST/IR specification | `docs/specifications/java-parsing-ast-and-ir.md` |
| Acceptance criteria | `docs/specifications/acceptance-criteria.md` |
| R3 report plus R4 addendum | `docs/development/gate-0-r3-revision-report.md` |

Additional read-only checks:

- Root `Cargo.toml`
- Historical R2/R3/other R4 proposal and review files for stale-text and scope checks
- Project top-level inventory and `.swarm/` inventory
- Content searches for `SwitchSuperArm`, R4 references, stale yield targeting,
  and R4 implementation scope

## 2. Verified SHA-256 hashes

| File | Verified hash | Finding |
|---|---|---|
| R4 implementation report | `FCAA2D6316B65AFE11B6C157285632B15CBDB6858D55D6EE46593CDD4183856F` | Matches current report and report-delivery hash |
| R3 proposal | `3AC2B79F62335CB69A0155FB345535446F7BCD31A39CF8B64A32D180FE52603B` | Independently matches proposal, R3 report, R4 report, and prior review |
| R3 independent review | `EA0FFDEC412A5F6C818F6ECEEA0804B00E5C149B9C18272DE435E18F8CF01DFE` | Independently matches review, R3 report, and R4 report |
| AST/IR implementation target | `BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158` | Matches R4 report's post-edit hash |
| Acceptance implementation target | `09A66902B2A10D5FAD6A3BAEC1FF2ADEECFBF1BB88E22CE01643C4A75B32BBC3` | Matches R4 report's post-edit hash |
| R3 report/current file | `55E45720956CAFDB66E23DECB810ECEFFA354B341D8B49E8D0B53A19179C48DD` | Matches R4 report's post-edit hash |
| R3 report reconstructed pre-R4 bytes | `BDEEDC35BBB4E145C3279EDB66498036B4BF53DF373F1C4AC9566A67EB9E72B6` | Independently proves append-only reconstruction |
| Empty root `Cargo.toml` | `E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855` | Independently verifies no manifest content change |

The R4 report records pre-edit hashes of `88DA35BD56430172D7B27C329A9B071F67BE4EDE2FDBD20B6DC4F16ADD7722D9`
for the IR file and `01A7F4370C71F6943C2BF0D1A86DA9D4BB3FE762A69FCBFAA057FC818B9610EB`
for acceptance. This workspace has no Git repository or saved pre-edit
snapshot, so those two pre-edit values could not be reconstructed
independently. Their post-edit values and the report's claims are verified.

The R3 pre-edit reconstruction is exact: removing the append marker and
separator from the current R3 report, ending immediately before
`## Gate 0-R4 Addendum`, reproduces the recorded pre-edit SHA-256 exactly.
Thus the R3 historical text is confirmed append-only.

## 3. Requirement-by-requirement findings

| Requirement | Result | Evidence |
|---|---|---|
| Shared AST/IR switch-arm union | PASS | IR doc L39–46 for AST `SwitchArm`; L109–112 for IR `IrSwitchArm`/`IrSwitchBody` |
| Label union, constant restrictions, duplicate/default validation | PASS | IR doc L112 for IR labels; L195–203 for Const/EnumConst/Default restrictions and duplicate/default diagnosis |
| Switch-level form; expression switches arrow-only | PASS | IR doc L195–197; AST/IR forms at L41 and L97 |
| Fresh typed selector temp, exactly one evaluation | PASS | IR doc L208–212 |
| G0R-D4 null check for reference selectors | PASS | IR doc L211–212 |
| String matching by `equals`, not identity | PASS | IR doc L213–217; proposal R3 condition A at L29–34 |
| Enum/const/default matching semantics | PASS | IR doc L213–215 |
| Hash dispatch deferred | PASS | IR doc L216–217 |
| AST-only `PatternLabel` placeholder | PASS | IR doc L45–46 and L204–207; no IR pattern variant at L112–113 |
| Pattern semantic `E02xx` and unsupported scope | PASS | IR doc L204–207 |
| Direct-expression lowering for Expr/Throw-only arms | PASS | IR doc L218–220 |
| `Option<T>` block-arm result slot and dead-read proof | PASS | IR doc L218–224 |
| No unsafe initialization | PASS | IR doc L218–224 |
| Definite completion/exhaustiveness/unreachable validation | PASS | IR doc L256–260 |
| Yield lowering: evaluate once, assign, unwind with finally machinery | PASS | IR doc L233–235 |
| Distinct break/continue/return targets | PASS | IR doc L252–255 |
| Yield-in-finally targeting and precedence | PASS | IR doc L237–245 |
| Finally duplication terminates by try depth | PASS | IR doc L245–246 |
| Five named yield/finally corpus cases | PASS | IR doc L247–250; acceptance L124 |
| C1 nested statement-switch corpus case | PASS | IR doc L249–250; acceptance L124 |
| `SwitchSuperArm` correction | PASS | No `SwitchSuperArm` occurrence in living docs; historical proposal/review occurrences remain only as history |
| N2 `IrMember` constructor clarification and initializer variant | PASS | IR doc L83; enum-body correction at L179–183 and L195–200 |
| S-01 collective wording preserved with per-method denominator | PASS | Acceptance L30 and AC-V1-13 L125 |
| AC-V1-12 enumerated cases | PASS | Acceptance L124 |
| R3 historical report preserved; R4 addendum appended | PASS | R3 report L56–74; reconstructed pre-R4 SHA-256 matches |

## 4. C1 semantic assessment

**PASS.** The implemented rule states:

- The target is the innermost enclosing switch expression.
- Intervening statement switches, loops, and try constructs do not block lookup.
- A method, constructor, initializer, or lambda boundary stops lookup.
- No eligible target causes `JTR-E0200s`.

This is implemented at `docs/specifications/java-parsing-ast-and-ir.md` L228–231.
The matching nested-statement-switch semantics are present in the corpus
requirements at L249–250 and `docs/specifications/acceptance-criteria.md`
L124. This directly removes the R3 defect identified in the prior independent
review and is semantically consistent with the Java `yield` target rule.

No stale implementation rule using “innermost enclosing switch context” was found
in the living IR or acceptance documents.

## 5. Scope-compliance assessment

The R4 implementation report identifies exactly four content changes:
three living documents plus the R4 report. The implementation also appends
to the R3 report.

Verified:

- Proposal R3 hash is unchanged.
- R3 independent-review hash is unchanged.
- Root `Cargo.toml` remains empty (`E3B0C442…`).
- No `src/` directory exists in this workspace.
- No source or manifest content is listed or referenced by the R4 edit.
- No change to `.swarm/` implementation content was identified.
- `.swarm/shell-audit.jsonl` contains command audit data, not an implementation
  edit; this audit did not alter it.
- R4 references occur only in the intended living specifications/reports and
  historical R4 proposal/review documents.

Limitation: because the workspace is not a Git repository and no pre-edit
inventory was supplied, a byte-for-byte “no unauthorized file changed” diff
cannot be reconstructed for every project file. The positive checks above are
independent, but exhaustive diff provenance is not available.

## 6. Defects and unresolved issues

No R4 implementation defect was found in the audited implementation text.

Open items remain correctly deferred and are not silently weakened:

- Enum ordinal encoding remains for the Gate 5 freeze, IR doc L179–183 and
  R4 report L64–68.
- `PatternLabel.guard` retention remains a parser-adapter detail for Gate 3.
- String hash dispatch remains benchmark-stage, with `equals` confirmation.
- `Option<T>` overhead remains measured at Gate 6 rather than claimed as proven.
- Bodied enum constants and guards remain outside the implemented v1 scope.

These are proposal-accepted deferred details, not Gate 0-R4 acceptance defects.

## 7. Final verdict

**PASS WITH CONDITIONS**

The implementation satisfies the R3 proposal and C1 correction in scope:
switch IR and labels, selector lowering, String equality, PatternLabel
preemption, result-slot initialization, yield targeting and abrupt completion,
finally precedence, C1 corpus coverage, AC-V1-12, S-01, N2, and append-only
R3 history are all present. The audit found no implementation contradiction
or unauthorized implementation/manifest/source change.

Conditions:

1. Pre-edit IR and acceptance hashes cannot be independently reconstructed
   without a baseline or Git history; only the recorded values and verified
   post-edit hashes are available.
2. Exhaustive no-diff provenance is unavailable for the same reason.
3. Gate 5 corpus cases are specification requirements, not executed oracle
   evidence, until their implementation phase.

Gate 1 remains unauthorized and has not begun. Gate 0 formal acceptance
remains pending the owner's decision.
