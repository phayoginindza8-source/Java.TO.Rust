# Java.TO.Rust v0.00 — Independent Gate 0-R Review

Authority: read-only independent review (this report is the sole new file;
no existing document was modified). Baseline: v0.00 after Gate 0-R.
Gate 1 is **not** authorized by this review. No OD is closed here without
evidence; no test results or capabilities are claimed — none exist.

## 1. Overall verdict: **ACCEPT WITH CONDITIONS**

The Gate 0-R revision genuinely fixes the audit's structural problems:
the dependency graph is acyclic as written, crate ownership is assigned,
interfaces carry diagnostics, the memory-model framing is honest, and v1
acceptance denominators are frozen and countable. That is sufficient to
accept the *architecture* at v0.00 — but four localized defects (below)
mean the revision report overstates its own completeness in places, and
formal acceptance should be conditioned on a small Gate 0-R2 documentation
patch (no redesign, no new decisions of substance). **Recommended
sequence: apply R2 conditions (§9) → expedited re-check of changed lines →
formal v0.00 acceptance → only then authorize Gate 1.**

Findings: Critical 0 · High 4 · Medium 5 · Low 4. (High = must fix before
formal acceptance; none requires architectural change.)

## 2. Correction-by-correction verification (audit §9 items 1–5)

| # | Verdict | Evidence |
|---|---|---|
| 1 DAG/signatures/owners | **Verified**, 2 stale snippets remain (F-R2-09) | Matrix §1–3: `jtr_model` leaf, verifier owns config, semantic no longer depends on compatibility, uniform `*Outcome` structs, `ProjectContext` threaded, discovery/manifest/catalog owners named |
| 2 IR foundations | **Partially verified** (F-R2-01 High) | IR §4 adds signature ids, bounds/erasure, `IrStmt`, arrays, initializers, modifiers, permits, outer refs, annotations, sentinel lifecycle rule 7 — but basic expression/statement forms still missing (see §4) |
| 3 Memory framing | **Verified as framing** (selection rightly deferred) | Types §6 A1/B recommendation + expanded cases; dispatch tables §4.9; leak limitation + AC-V1-14. Residual stale table row / null text (F-R2-09) |
| 4 AC denominators | **Partially verified** (F-R2-02/03 High) | Acceptance §1/§1.3/§1.4/§2: frozen minimums, inventory, caps in diagnostics §6, G0R-D1 — but S-groups undefined and inventory has defects (§6) |
| 5 `java_compat` real crate | **Verified as ownership decision**, vendoring mechanics unspecified (F-R2-07 Medium) | Compat §2 + matrix §3: real workspace crate, vendored version-stamped; no embedding mechanism (include manifest / workspace-exclusion) specified |

Revision-report accuracy (requirement 10): files-changed list is accurate
(sizes/untouched claims spot-verified: benchmarking 4876 B and testing
4731 B unchanged; bug spec grew only by the vocabulary line; audit docs
grew only by appended dispositions). Two overclaims: §6 "IR foundations
cover declared v1 catalog" (F-R2-01) and §5 cross-reference validation,
which missed the stale snippets in F-R2-09. X-01…X-12 resolutions are
otherwise real (spot-checked in matrix, diagnostics §1, types §4.3/§7.1).

## 3. Architecture and dependency assessment

**DAG: acyclic as written.** `jtr_model` (leaf) → parser → semantic →
java_ir → compatibility → translator → rust_codegen → verifier; `cli`
depends downward on all, nothing depends on `cli`. Both original cycles
are gone: verifier config types live in verifier (matrix §1), and the
stdlib catalog is split into schema (`jtr_model`) vs contents
(`compatibility`, composed by `cli` and passed to `semantic`) — the
correct cut. Remaining ownership nits: matrix §2 rule 1 still says "only
`rust_codegen` failures are unrecoverable internal errors" while
`EmitOutcome` carries diagnostics (either wording or codegen contract
needs one-line alignment); rule 3 still says "data + templates" after
Correction 5 (F-R2-09, Low). `compatibility` depending on `java_ir` while
owning manifest parsing is acceptable (manifest types live in
`jtr_model`); ensure the XML/Gradle scanner is quarantined in
`compatibility::manifest` so its dependency weight never leaks upward.
Independent testability is good: every stage is a pure function of
outcome-carrying inputs except `cli` discovery and `verifier` execution.

## 4. IR and Java 21 compatibility assessment

**Partial (F-R2-01, High).** Present and correct: signature identity,
bounds/erasure/bridges, try/catch, switch forms, arrays, initializers,
modifiers, permits, annotations, slot flags, type-ids, sentinel
lifecycle, span units/provenance, reader-rejection versioning, reserved
`unsupported{feature}`.
Still missing from the §4 sketch for constructs the catalog *includes*:
**(a) assignment expressions** (plain/compound) and increment/decrement —
`IrExpr` has no assignment node, yet L-06 includes compound assignment;
**(b) local variable declaration statements** — no decl node in `IrStmt`;
**(c) call receiver shape** — `call{target: SignatureId, invocation}`
carries no receiver expression field, so `obj.m()`, `Type.m()`,
`super.m()` cannot be represented as sketched; **(d) call-site type
arguments** for generic methods (SignatureId has only `type_param_count`);
**(e) enum-constant bodies** (constants with class bodies) — `enum_constants[]`
is untyped; **(f)** annotation placement on parameters is in the AST
sketch but absent from IR param shape. Also unspecified: generic-method
dispatch through §4.9 tables (erased slot works only if the table entry
signature is fully erased — state it), `IrTypeDecl.kind` has no
record/annotation home (acceptable *if* semantic diagnosis reliably
pre-empts lowering — pipeline must say so), text-block literal form
(content already stripped by parser — state it), `volatile` field
semantics under the concurrency exclusion (diagnose or ignore?).
Java 21 baseline itself is coherent (Gate report §11): newest included =
sealed/patterns/switch-exprs/text-blocks; post-21 → unsupported nodes.
Fixing (a)–(f) is a sketch-completion patch, not a redesign — hence
condition, not rejection.

## 5. Memory architecture assessment

Framing is now honest and complete enough to prototype: A1 vs B with the
right expanded cases (types §6), A2 correctly deferred for root-
enumeration reasons, dispatch tables and `JavaArray` identity specified,
leak divergence declared + AC-V1-14. **No candidate is selected here.**
Two residual items: the §6 criteria table still describes generic "A" as
"collected by slab reclamation/GC-lite" (pre-split text contradicting the
A1 leak recommendation two paragraphs later), and §3 null text still
conditions the `Result` channel on an OD-04 choice that G0R-D4 already
made (F-R2-09). Substantive open risks for the prototype, now testable:
generic-method dispatch (§4), B's reentrant-borrow discipline (translator
extraction rules not yet written — required design artifact if B wins),
and string-helper allocation cost (UTF-16 views must not materialize a
`Vec<u16>` per call — add as a Gate 1 prototype metric; see §8).

## 6. Acceptance criteria, benchmarks, limits assessment

Framework verified: frozen denominators, exact-code diagnostics,
pre-registered normalization, G0R-D1 check+build, frozen caps
(diagnostics §6), fuzz budgets, determinism + semantic suites added.
**Defects (F-R2-02 High, F-R2-03 High):**
- **S-01…08 stdlib groups are never defined.** Acceptance §1 and AC-V1-1b
  reference them; §1.3 is an unnumbered bullet list (~17 groups). The
  "≥3 differential cases per group" denominator is therefore uncountable.
  Fix: number the §1.3 bullets as S-01… or delete S-references and count
  per-bullet.
- **Inventory defects:** `StringBuilder.append×7` lists 8 overloads;
  framework interfaces defer to "core ops as inventoried per impl" —
  not method-level for `Collection/List/Map/Set` themselves (e.g.
  `Map.getOrDefault`, `List.subList` status unstated); `Iterator.remove?*`
  footnote ambiguity; `Arrays` covers only `int[]/Object[]` forms
  (defensible if intended — say so explicitly). AC-V1-13's 100% is only
  as measurable as this list.
Benchmarks: specification untouched and coherent (separate translator vs
generated-program metrics; thresholds still [PROPOSED] pending first
baseline — correct, no invented numbers). AC-V2 † items remain proposed
by design. Resource caps are frozen values now; note per-file node cap
2M at 8 MiB is the binding constraint in practice — fine, but Gate 3
should record which cap fires first on corpus files (informational).
AC-V1-2 residual gaming surface: normalization is pre-registered, but
nothing caps how much a case may normalize; add "normalization registry
reviewed at Gate 7 exit; >agreed share of corpus normalized = waiver"
as a condition-level reporting rule (Medium, F-R2-05).

## 7. Outstanding OD classification

| OD | Status after Gate 0-R | Blocks |
|---|---|---|
| OD-01 parser | Open — Gate 1 spike subject | Gate 1 exit, Gate 3 |
| OD-02 memory A1 vs B | Open — prototype subject, cases/metrics defined | Gate 1 exit, Gate 6 |
| OD-03 String backing | Semantics frozen; backing open | Gate 1 exit (compat helpers) |
| OD-04 error-type shape | Narrowed by G0R-D4; shape open | Gate 5/6 signatures |
| OD-05 inheritance shape | **Closed by G0R-D3** — accepted as documented spec decision (implementation evidence not expected at v0.00) | — (generic-dispatch detail → F-R2-01) |
| OD-06 Gradle scope/eval | Open; static-only v1 accepted as boundary | Gate 1 scope freeze; eval v2.2 |
| OD-07 java_compat distribution | **Closed by G0R-D2** — accepted; vendoring mechanics remain (F-R2-07) | Gate 2 design detail |
| OD-08 array storage | Wrapper decided; Vec vs Box open | Gate 5 |
| OD-09 overflow | Recommendation stands (always-wrapping); ratification trivial at Gate 1 kickoff | IR annotations Gate 5 |
| OD-10 compat exception threading | Open; constrained by G0R-D4 hybrid | Gate 6 Tier-1 rows |
| OD-11 concurrency | Decided (excluded v1) — **verified closed** | v2.3 revisit only |
| OD-12 IR serialization | Open, RON recommended | Gate 2 goldens |
| Split-package policy (non-OD) | Open, flagged in revision report §4 | Freeze Gate 1, before Gate 4 visibility semantics |

## 8. Performance & feature improvement opportunities

**Essential foundations (Gate 1 must measure/decide, else rework):**
string UTF-16 helper allocation behavior; dispatch-table cost on
supertype-call corpus; reentrant-mutation panic rate (B) / heap-borrow
friction count (A1); generated-code size. Prototype metrics should
include these explicitly. **Later milestones (explicitly deferrable):**
compiler optimization (escape→Box locals, null-check elimination via
flow, final/sealed devirtualization, direct-call inlining heuristics);
runtime efficiency (`Cow` string views, arena chunking, generated
`release` profile/LTO guidance); compatibility breadth (Tier-2 stdlib,
records, pattern switch, `Optional.map`, `.class` narrow reflection);
debugging/diagnostics (Java↔Rust source maps, `--explain` per code,
LSP adapter over existing spans, panic→Java-frame mapping in compat);
tooling (watch/incremental cache on content hash, parallel translation,
JUnit test translation v1.1+, external compat-row data format/plugins);
concurrency (monitor objects + scoped threads, v2.3 track behind OD-11
revisit); testing infra (corpus generators, fuzz-minimization artifacts
feeding JTR-BUG, benchmark hardware pinning). None of these is a v1.00
acceptance dependency; the early-vs-late split in readiness §4 remains
the right map.

## 9. Gate 1 blockers & formal acceptance recommendation

**Blockers to Gate 1 authorization (all documentation-scale):**
F-R2-01 complete IR sketch items (a)–(f) + generic-dispatch statement;
F-R2-02 define/renumber S-groups; F-R2-03 inventory corrections
(append count, interface op lists, Arrays scope statement);
F-R2-09 stale-snippet sweep (matrix §2 rules 1/3, types §3/§6-table,
Gate report §5 covariant row + §6 dangling fragment at line 213);
F-R2-07 vendoring mechanics paragraph (compat §2);
F-R2-05 normalization-share reporting rule (one line in AC-V1-2).
**Not blockers:** OD-01/02/03/06/09 spikes and decisions are Gate 1's
*subject matter*; OD-04/08/10/12 are gated later by design; split-package
policy is a Gate 1 deliverable, not a precondition.
**Recommendation: ACCEPT WITH CONDITIONS.** Apply the R2 patch above,
re-check changed lines only (expedited), then formally accept v0.00 and
authorize Gate 1. Rejecting would be disproportionate: no cycles remain,
no scope explosion, denominators are countable once F-R2-02/03 are fixed,
and every Critical audit finding is substantively resolved. Clean ACCEPT
is not warranted while the revision report overclaims IR completeness
(F-R2-01) — conditions protect exactly that claim.

*Review complete. Read-only honored: no existing file modified. Gate 1
not authorized by this review. Java.TO.Rust remains v0.00.*
