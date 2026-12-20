# Java.TO.Rust — Bug Management Specification (Audit 6B)

Permanent lifecycle: **Reported → Triaged → Reproduced → Investigated →
Assigned → Fixed → Regression Tested → Verified → Closed.**
State names are exact; a bug record lists its full state history.

## 1. IDs and registry

- IDs: `JTR-BUG-0001`, zero-padded, sequential, **never reused or
  renumbered**; duplicates link to the canonical ID, never delete.
- Permanent registry (created at v0.01 as `docs/development/bug-registry.md`;
  schema fixed here so tooling can be built against it):

| Field | Content |
|---|---|
| ID / Title | `JTR-BUG-####`; one-line symptom |
| State + history | current state; dated transitions with actor |
| Severity / Priority | §2 (independent axes) |
| Component | §3 vocabulary |
| Found in / Fixed in | translator version + commit; generated-project compat version if relevant |
| Reproduction | §4 minimal case (or "n/a — crash/fuzz:id") |
| Expected vs actual | Java-semantics expectation; translator/generated behavior; diagnostic code (`JTR-E####`) if any |
| Root cause | §5 (required before Fixed) |
| Fix | commit/PR ref; files touched |
| Regression test | test ID(s) that fail without the fix (§6) |
| Related | F-/OD-/R-/FEAT-/DEBT-IDs; known-issue link if user-visible |

Known-issues list: a *view* over the registry (open bugs with user-visible
impact + accepted limitations), regenerated per milestone — never a
separate hand-kept list that can drift from the registry.

## 2. Severity vs priority

Severity (impact on correctness/safety): **S1 Critical** — wrong-code
generation, crash on valid input, security-boundary breach, silent
mistranslation. **S2 Major** — valid subset construct rejected or
misdiagnosed; generated project fails to build. **S3 Minor** — wrong
diagnostic quality, suboptimal-but-valid output, doc-vs-behavior drift.
**S4 Trivial** — cosmetic.
Priority (scheduling): **P1** fix now (blocks milestone/release);
**P2** next milestone; **P3** scheduled when capacity allows;
**P4** backlog. Defaults: S1⇒P1, S2⇒P1/P2 by milestone blockage — always
recorded explicitly; severity is re-triaged if new evidence appears.

## 3. Component vocabulary

`parser`, `ast`, `semantic`, `ir-lowering`, `ir-schema`, `compatibility`
(+ sub: `compat-runtime` for generated `java_compat`), `translator`,
`codegen`, `cargo-gen`, `verifier`, `cli`, `diagnostics`, `docs`,
`build/manifest`, `tests/corpus`, `foundation` (`jtr_model`: spans,
diagnostics types, `BuildModel`, catalog schemas — Gate 0-R). One primary
component; secondary tags allowed. (Maps 1:1 to crates plus cross-cutting
concerns.)

## 4. Reproduction requirements

A bug may leave Triaged only with either (a) a **minimal reproduction**:
smallest Java input (file(s) + build files if needed), translator
invocation/flags, expected Java-observable behavior, actual behavior
(output/diagnostic/exit code), versions — reduced until removing any part
makes it vanish; or (b) a **fuzz/crash artifact** (seed + input file +
environment) for robustness bugs. Differential bugs must state the
normalization status: is this case pre-registered-normalized (then it is
probably *not* a bug — re-triage) or must it match exactly? Bugs reported
without reproduction stay in Triaged with the missing information named;
they do not silently age out.

## 5. Root cause

Required before state Fixed: one paragraph naming the mechanism
(which stage, which rule was wrong/missing, why tests missed it).
"Fixed the symptom" entries are bounced back to Investigated.
Root causes feed the risk register (`architecture-risk-register.md`) and,
recurring (>1), a DEBT record.

## 6. Fix verification and regression tests

**No bug closes without a regression test** that fails on the pre-fix
build and passes after: unit, golden (AST/IR/Rust), differential case,
or fuzz-replay — cheapest level that actually captures the mechanism,
named in the registry. Fixed → Regression Tested requires that test
merged; → Verified requires an independent check (reviewer or CI run of
the named test + related suite); → Closed only then. Fix verification
for differential bugs must show Java-oracle agreement, not merely
"translator no longer errors".

## 7. Reopening

A verified-fixed bug that recurs reopens **with the same ID**:
Closed → Investigated, history appended (never rewritten), severity
re-triaged (recurrence raises priority one band by default), and a new
regression test required if the old one didn't catch the recurrence —
plus a root-cause addendum explaining why the first fix was incomplete.
Duplicate reports merge into the canonical ID with reporter credit kept
in history.

## 8. Triage discipline

Every Report gets an initial triage (component, provisional severity,
reproduction sufficiency) before the milestone record that contains the
discovery is closed; S1s are triaged immediately. No response-time
numbers are promised in v0.00 — operational targets are set at v0.01 once
the registry exists (avoiding invented commitments is deliberate).
