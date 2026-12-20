# Java.TO.Rust v0.00 — Independent Architecture Audit

Status: v0.00 audit (documentation review only). Gate 1 has **not** started
and must not start without explicit authorization. Nothing here claims any
decision is implemented; no test results or measurements are asserted —
none exist yet.

Evidence tags: **[Gate 0 fact]** = stated in an existing Gate 0 document
(path + section cited). **[Audit finding]** = conclusion drawn from those
facts. **[Recommendation]** = proposed correction. **[Unresolved]** = open
decision (OD-series, `docs/development/roadmap-and-unresolved-decisions.md` §3).

## 1. Overall assessment

**Verdict: directionally sound, not yet implementable as specified.**
The staged pipeline (parse → analyze → lower → map → translate → generate →
verify), subset-honesty principle, and security stance are coherent and
defensible. However, the crate dependency graph as written contains cycles,
the IR sketch cannot represent several constructs that the v1 catalog
claims to support, the memory-model choice is framed more narrowly than
the underlying problem, and one acceptance tier (Tier-1 stdlib) has no
method-level denominator. These are documentation defects fixable at
v0.00 — which is exactly what an audit at this stage is for. **Gate 0
should be conditionally accepted pending a revision pass addressing the
Critical findings (§8); Gate 1 spikes should not begin on the unrevised text.**

Strengths (verified in Gate 0 text): stage separation rationale
(`crate-responsibility-matrix.md` §4); diagnostics-as-core-output
(`gate-0-architecture-report.md` §2.1); no-execution security boundary
(`diagnostics-verification-and-security.md` §6); OD honesty — 12 open
decisions explicitly logged instead of buried (`roadmap…md` §3).

## 2. AUDIT 1 — Eight-crate architecture

### 2.1 Separation and overlap

**[Finding F-HIGH-01] `compatibility`'s manifest role is ownerless.**
Matrix row for `compatibility` (`crate-responsibility-matrix.md` §1) lists
inputs "IR type references; manifest model" — i.e. an already-parsed model —
and "Must NOT do: parse Java". But `compatibility-and-build-systems.md` §5
assigns pom/Gradle extraction to nobody in particular, and the pipeline's
MAP stage (`translation-pipeline.md` §1 step 5) consumes "manifest → Cargo
model". No crate owns pom.xml parsing, Gradle static scanning, or project
discovery (pipeline step 1, `translation-pipeline.md` §2 "Discovery"), while
`cli` "Must NOT contain translation logic" (matrix §1) and discovery needs
security policy (path confinement, caps — `diagnostics…md` §6).
**[Recommendation]** Assign explicitly: `cli` owns file discovery and path
policy (orchestration, not translation); `compatibility` owns manifest
*parsing* (XML/scanning — not Java parsing, so no rule violated) producing
a `BuildModel` type defined in the foundation crate (§2.3).

**[Finding F-MED-01] Boundary wording collides.** `rust_codegen` "Must NOT
shell out (except via verifier contract)" (matrix §1) vs. matrix §2 rule 4
"`verifier` is the only crate permitted to execute anything" and pipeline
§2 "Generate is pure". **Recommendation:** delete the parenthetical; codegen
never executes.

**[Finding F-MED-02] `semantic` needs manifest facts it may not read.**
Matrix §1: semantic "Must NOT parse build files" — correct — but pipeline
Discovery needs `-encoding` and Java version *from the manifest*
(`translation-pipeline.md` §2) and semantic must gate features by Java
version (`compatibility…md` §7). No interface carries `BuildModel` facts
(encoding, source version, module list) into `semantic`. **Recommendation:**
`cli` composes a `ProjectContext { BuildModel }` and passes it to
`semantic::analyze` (signature change, §2.4).

### 2.2 Dependency graph: two cycles as written **[Critical F-CRIT-01]**

1. **`verifier → cli`.** Matrix §1 verifier row: "Depends on: `rust_codegen`,
   `cli` via config types only". But `cli` "Depends on: all" (same table),
   and Gate report §6 + matrix intro claim a one-way DAG. `cli → verifier →
   cli` is a cycle. Config types must live in `verifier` (downward for `cli`),
   never the reverse.
2. **`semantic ↔ compatibility` via the stdlib catalog.** Matrix §3:
   catalog *data* owned by `compatibility`, "Consumed by: `semantic`
   (signatures)"; matrix §2 `semantic::analyze(&[JavaAst], &StdlibCatalog)`.
   So `semantic → compatibility`. But compatibility "Depends on: `java_ir`
   (type-ref types only)" and `java_ir` depends on `semantic` (matrix §1).
   Cycle: `semantic → compatibility → java_ir → semantic`.

Root cause **[Finding]**: shared foundational types (spans, diagnostics,
node ids, Java type references, catalog *schema*, `BuildModel`) have no
home that is below all consumers. Matrix §3 places `Span`/`Diagnostic` in
`java_parser` "re-exported via `java_ir`" — making the parser a god-leaf
every stage must transitively depend on, and doing nothing for
`JavaType` ("owned by `semantic`", matrix §3) which `compatibility` needs.

### 2.3 Recommended correction: one foundation crate (9 physical crates)

**[Recommendation]** Add a foundation crate (working name `jtr_model`)
containing only types: `Span/FileId/NodeId`, `Diagnostic` + codes,
nominal `JavaTypeRef`/type-use descriptors, `BuildModel`, subset-catalog
*schema*, `ProjectContext`. It depends on nothing internal. Compat table
*contents* stay in `compatibility` (depending on `jtr_model` + `java_ir`
schema types); `semantic` depends on the catalog *schema* in `jtr_model`,
receives populated catalog data from `cli` composition. Revised DAG:

```text
jtr_model ─► java_parser ─► semantic ─► java_ir ─► compatibility ─► translator ─► rust_codegen ─► verifier
    ▲            ▲             ▲           ▲             ▲               ▲              ▲
    └────────────┴─────────────┴───────────┴─────────────┴───────────────┴──────────────┘
cli ─► all of the above (composition root ONLY; nothing depends on cli)
```

Audit-1 answers: (1) separation is good except manifest/discovery/catalog
ownership above; (2) overlaps at codegen/verifier execution wording and
catalog; (3) DAG is clean *only after* F-CRIT-01 fix; (4) cycles are
latent in text, would be compile errors in Rust if coded literally —
detectable early, cheap now, expensive after Gate 2; (5) interfaces are
insufficient (§2.4); (6) missing pieces: foundation types, discovery/manifest
owner, subset-catalog owner, and a *real* (compilable, testable)
`java_compat` source tree rather than string templates (§2.5); (7) independent
testing is well supported by stage purity *except* verifier/`cli` I/O and
manifest parsing, which need fixture-based tests.

### 2.4 Interface defects **[High F-HIGH-02]**

From matrix §2 signatures vs. its own contract rule 1 ("partial results plus
diagnostics"):

- `java_ir::lower -> Result<Vec<IrModule>, Vec<Diagnostic>>` is
  all-or-nothing; contradicts rule 1, pipeline §2 ("Lower is total…or
  lowering has already emitted a diagnostic"), and Gate report §3 stage
  table ("internal error if unlowerable" — a third, different claim).
  **Recommendation:** `LowerOutcome { modules, diagnostics }`, partial
  lowering defined per-module.
- `compatibility::resolve(...) -> MappingSet` has *no diagnostics channel*,
  yet its matrix row promises "unsupported-API diagnostics data" and
  pipeline §2 MAP must emit them. Add diagnostics to the return.
- `parse_file -> { ast, diagnostics }` cannot express "file excluded"
  (pipeline §2: partial AST + excluded). Make `ast: Option<JavaAst>` or an
  explicit `Partial` marker.
- `translator::translate(...) -> Vec<…> + diagnostics` (informal `+`) and
  `rust_codegen::emit` (no diagnostics at all — but E0500s are owned by
  "translator/codegen", `diagnostics…md` §1) need uniform outcome structs.
- `semantic::analyze` lacks the `BuildModel` input (F-MED-02).

### 2.5 `java_compat` runtime testability **[High F-HIGH-03]**

Matrix §3: shim sources "emitted verbatim" by `compatibility`;
`compatibility…md` §2: "emitted from templates", "hand-reviewed library
code". String templates cannot be type-checked or unit-tested in the
translator workspace — defects surface only in generated projects (L1).
**[Recommendation]** Maintain `java_compat` as a real workspace crate
(compiled/tested in CI like any other), and have `rust_codegen` emit its
sources (vendoring at generation time). This also fixes version-skew:
generated projects stamp the compat source commit/version they embed.

### 2.6 Missing subsystem: subset catalog owner **[High F-HIGH-04]**

Gate report §1: the subset is "a first-class, versioned artifact
(`SUBSET` catalog)". No crate/file owns it; acceptance doc §1 lists it in
prose only. Enforcement is scattered (parser/lower/analyze/map per pipeline
§3). **Recommendation:** catalog as data (schema in `jtr_model`, contents
in `compatibility` alongside API tables), version-stamped, consumed by
semantic/IR/translator diagnostics (`feature?` field already exists in the
diagnostic model, `diagnostics…md` §1 — good foundation, currently unused).

## 3. AUDIT 2 — IR suitability (summary; detail in `ir-capability-gap-analysis.md`)

**[Critical F-CRIT-02]** The §4 IR sketch (`java-parsing-ast-and-ir.md`) is
a vocabulary list, not a schema capable of holding the v1 catalog
(`acceptance-criteria.md` §1). Missing foundations that v1 translation
*needs* (not v2 features): method/constructor **signature identity**
(overloads are mentioned only as `name` in `IrMethod`), **erasure +
synthetic bridge methods** for generics/inheritance dispatch, an explicit
**statement set** (try/catch/finally, switch forms, throw are absent;
"control-ir" is undefined), **array creation/access/length/clone** and
multi-dim partial-initialization semantics, **initializer ordering**
(instance/static blocks vs field initializers vs constructor chaining),
**modifiers beyond final/mutable** (visibility, static, abstract —
required by `type-construct…md` §4 strategy), **enum constants**,
**sealed permits**, **nested-type outer references**, and **annotations**
(whitelist `@Override` handling has no IR representation at all).
`IrType.error(diagnostic-only)` conflicts with pipeline §2 "No 'unknown
type' sentinel may reach `translator`" **[F-HIGH-05]** — the sentinel's
legal lifecycle is undefined.

Correctly *excluded* from v1 and needing only a reserved
unsupported/extension node so diagnosis is structured: lambdas, method
references, records, anonymous classes, pattern switch. Non-static inner
classes are **ambiguous in the catalog** — "classes" (`acceptance…md` §1)
neither includes nor excludes them; `JavaAst` sketch lists `nested_type`
member but IR has no outer-instance concept. **[Recommendation]** catalog
must state: v1 = top-level classes + `static` nested classes only;
non-static inner and anonymous classes diagnosed (see readiness doc).

## 4. AUDIT 3 — Memory-model feasibility (summary; detail in `memory-model-feasibility-review.md`)

**[Critical F-CRIT-03]** Gate 0 compares arena vs `Rc<RefCell>` fairly as
far as it goes (`type-construct…md` §6, Gate report §4.3), but omits the
decisive third option's hard problem and two mechanisms entirely:
(a) **tracing GC root enumeration** — precise collection needs every live
reference slot (locals, statics, fields, in-flight iterator/exception
state) registered as roots; nothing in Gate 0's IR/translator design marks
reference slots, and conservative stack scanning is unavailable under the
"no `unsafe` in generated code" rule (pipeline §6). (b) **Virtual dispatch
through erased heap handles**: an `ObjectId`/Rc-erased `Object` reference
cannot call trait methods without a generated dispatch table
(type-id → function pointers) or `dyn` objects; `type-construct…md` §4.3
"delegation traits" never says how `B`-as-`A` is invoked through an
`A`-typed variable. (c) **ArrayStoreException & array identity**: Java
arrays are identity-bearing objects; `Vec<T>` (types §2) loses identity,
covariant-store checks, and partial multi-dim rows (`null` sub-arrays).

**[Finding]** Leak-till-exit arena is a legitimate v1 candidate *only if*
its observable divergence (memory exhaustion on unbounded allocation loops,
where Java GC would continue) is declared a known limitation with a corpus
case measuring it — types §6 acknowledges the case must exist but no
acceptance criterion covers it. Rc cycles leak identically in kind.
**No selection is made by this audit**; OD-02 remains open, but the Gate 1
prototype case list must expand to: virtual dispatch through supertype
references, reentrant mutation during calls (`a.m(a.n())` patterns stress
`RefCell`), covariant array store, unbounded-allocation loop, exception
cause cycles. Cheap-now insurance **[Recommendation]**: IR annotates every
typed slot as reference-vs-value (one flag) so a future tracing collector
is not blocked by schema.

## 5. AUDIT 4 — v1 acceptance criteria (summary; detail in `v1-v2-readiness-assessment.md`)

**[High F-HIGH-06]** Criteria are individually testable in form, but three
denominators are undefined or gameable: AC-V1-1 percentages over an unfrozen
corpus with no minimum case/feature counts (90% of 10 trivial cases passes);
Tier-1 stdlib is package-level prose (`compatibility…md` §3) with no
method-level inventory, so "≥90% of collections cases" can pass while half
of Tier 1 is unimplemented; AC-V1-2's escape hatch ("failures must be
catalogued normalization cases") permits post-hoc reclassification of any
failure as normalization — normalization must be *pre-registered per case*
before runs. AC-V1-3 (`cargo check`) is weaker than Gate report §2.4 prose
("must compile with `cargo build`") — link/binary errors would pass
`check`. Missing criteria: deterministic re-run byte-identity (pipeline §5
promises it; no AC), initialization-order suite, identity/aliasing suite,
manifest/multi-module case, and limits (cap *values* are nowhere specified —
pipeline/diagnostics docs require caps but give no numbers, so AC-V1-10
"oversized-input rejected" has no threshold to test against).
Full per-criterion table in the readiness assessment.

## 6. AUDIT 5 — v2 scalability (summary)

Architecture *can* grow to v2 without redesign **iff** five cheap-now
decisions are taken at v0.00/v0.01 (detail in readiness doc): foundation
crate split (F-CRIT-01); IR extension/unsupported-node policy + signature
identity + erasure fields in schema v1 (F-CRIT-02); reference-slot flags
and runtime type-descriptor ids in IR (enables tracing GC / narrow
reflection later); package→module mapping policy for split packages across
Maven modules (classpath allows what JPMS forbids; Rust modules do not);
compat-table *schema* as versioned data (contents can grow; third-party
plugin API can wait). Decisions that safely wait: Gradle script evaluation
(OD-06, needs security design), tracing-GC algorithm, parallel/incremental
execution (but `NodeId` "stable per file, source order" — IR doc §2 — will
churn under edits; incremental caching keyed on it should not be built
until an id-stability policy exists), LSP/IDE mapping (span format is
adequate: byte ranges specified; line/col *units* unspecified — fix in
revision, cheap), plugin architecture.

## 7. Contradiction register (Gate 0 internal)

| ID | Contradiction | Locations |
|---|---|---|
| X-01 | DAG claimed vs. `verifier→cli` and `semantic→compatibility→java_ir→semantic` cycles | Gate report §6; matrix §1+§3 |
| X-02 | Lowering failure: "internal error" vs. `Result<_,Vec<_>>` vs. pipeline "total or diagnostic" | Gate report §3; matrix §2; pipeline §2 |
| X-03 | `IrType.error` sentinel vs. "no sentinel may reach translator" | IR doc §4 vs. pipeline §2 |
| X-04 | try-with-resources: "RAII Drop" (translator layer) vs. IR explicit-close desugaring | Gate report §4.4 vs. types §7.1 |
| X-05 | Unchecked exceptions: panic vs. Result vs. hybrid "if observable, must not panic" with no owner for catch-scope analysis | Gate report §4.4; types §7.1 |
| X-06 | Concurrency diagnostic promised as `JTR-E040x` at analyze; E0400s owned by compatibility, E0200s by semantic | pipeline §3 vs. diagnostics §1 |
| X-07 | `cargo build` (prose criterion) vs. `cargo check` (AC-V1-3) | Gate report §2.4 vs. acceptance §2 |
| X-08 | `String` index APIs "via UTF-16 view, or diagnosed if untenable" inside a normative v1 table (OD-03) | types §2 |
| X-09 | Records/annotations in AST sketch "(v2?)" vs. catalog: records excluded, annotations whitelist-only; IR has neither kind; `module-info` absent from AST sketch though compat §7 handles JPMS | IR doc §2; acceptance §1; compat §7 |
| X-10 | "cargo check always in --verify mode" (pipeline §1) vs. execution opt-in (§6 diagnostics) — compiling generated code executes build tooling; default-mode semantics ambiguous | pipeline §1; diagnostics §6 |
| X-11 | Stale §-references: Task 7→"types §7" (memory is §6); Task 8→"§8–9" (exceptions §7, concurrency §8, no §9); Task 11→compat "§9" (compat ends §8; content §7); Gate report §4.3 cites types §7 for memory | Gate report §9, §4.3 |
| X-12 | Inheritance lowering "flattened or embedded" undecided inside normative strategy text (OD-05 exists, but §4.3 reads as decided) | types §4.3 vs. roadmap OD-05 |

## 8. Findings by severity

- **Critical:** F-CRIT-01 dependency cycles; F-CRIT-02 IR cannot express
  v1 catalog (signatures, erasure/bridges, statements, initializers,
  modifiers, arrays); F-CRIT-03 memory-model frame omits tracing-root and
  dispatch-table mechanisms (OD-02 prototype scope).
- **High:** F-HIGH-01 manifest/discovery ownerless; F-HIGH-02 interface
  signatures drop diagnostics/partial results; F-HIGH-03 `java_compat`
  templates untestable; F-HIGH-04 subset catalog has no owner/home;
  F-HIGH-05 error-sentinel lifecycle undefined; F-HIGH-06 AC denominators
  (corpus minimums, Tier-1 method inventory, pre-registered normalization).
- **Medium:** F-MED-01 codegen execution wording; F-MED-02 `BuildModel`
  not threaded to semantic; X-06 diagnostic-code ownership; X-10 verify
  opt-in ambiguity; span column units unspecified; array identity/store
  checks; NodeId stability for future incremental work.
- **Low:** X-11 stale cross-references; X-12 flattened-or-embedded wording;
  compat §3 stray "(÷)" in `String.hashCode` note; IR `schema_version: u32`
  *and* "semver-ish pair" redundancy (IR doc §4).

## 9. Recommended corrections to Gate 0 (v0.00 revision pass — docs only)

1. Adopt `jtr_model` foundation crate + revised DAG (§2.3); fix all
   signatures to uniform outcome structs (§2.4); assign discovery/manifest/
   catalog owners (F-HIGH-01/04).
2. Expand IR §4 sketch to the essential-foundations list in
   `ir-capability-gap-analysis.md`; define error-sentinel lifecycle;
   clarify v1 inner/anonymous-class boundary in the catalog.
3. Expand OD-02 prototype cases (§4) and add the reference-slot-flag +
   type-descriptor-id IR insurance; declare leak-model divergence as a
   known limitation with a measuring corpus case.
4. Repair AC denominators per `v1-v2-readiness-assessment.md` (minimum
   corpus/feature counts, Tier-1 method inventory, pre-registered
   normalization, `cargo build` vs `check` decision, cap values, missing
   suites); fix X-01…X-12 contradictions and stale references.
5. Make `java_compat` a compilable workspace crate whose sources are
   vendored into generated projects (F-HIGH-03).

## 10. Recommended next gate

**Gate 0-R (v0.00 revision)** — documentation-only pass implementing §9,
then re-audit of changed sections. Only after acceptance of Gate 0-R
should Gate 1 (spikes: OD-01 parser, expanded OD-02 cases, OD-03) be
authorized. Minecraft remains a private long-term validation project,
outside all public-release criteria (v0.01–v0.09, v1.00, v2.00), per
release objectives — no AC or milestone below gates on it.

*Audit complete. Java.TO.Rust remains at v0.00. Gate 1 not started.*

---

## Gate 0-R Revision Record (appended; findings above unchanged)

Gate 0-R (documentation only) applied §9 corrections 1–5. Dispositions:
Correction 1 → `jtr_model` foundation + DAG, uniform outcomes, owners
assigned (matrix, pipeline, roadmap). Correction 2 → IR foundations +
sentinel lifecycle + catalog boundary (IR doc, acceptance §1). Correction
3 → A1/A2 split, dispatch tables, expanded OD-02 cases, leak limitation
(types doc, AC-V1-14). Correction 4 → frozen denominators, Tier-1
inventory, caps, G0R-D1 check+build (acceptance, diagnostics). Correction
5 → `java_compat` real workspace crate (compat §2; OD-07 closed).
Contradictions X-01…X-12 resolved per matrix in
`docs/development/gate-0-r-revision-report.md`. This audit text is
preserved as the historical record; independent re-review of the revised
sections is recommended before formal v0.00 acceptance. Gate 1 not started
by Gate 0-R.
