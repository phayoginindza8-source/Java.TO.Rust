# Java.TO.Rust — Gate 0 Architecture Report

Status: Gate 0 through Gate 0-R3 errata (investigation and documentation only — no implementation; Gate 0-R2 complete, Gate 0-R3 corrections applied pending independent re-review; v0.00 NOT formally accepted; Gate 1 unauthorized and unstarted)
Scope: architecture and technical specification for v1 (Functional Build)
and v2 (Finished Build)

## 1. Purpose and release definitions

- **v1 — Functional Build.** A usable Java-to-Rust transpiler that parses a
  *clearly defined, progressively expanding* Java subset, semantically
  analyzes it, translates it, and emits compilable Rust projects. v1
  succeeds by being correct and predictable *inside its declared subset*
  and by reporting everything outside that subset precisely — not by
  pretending to cover all of Java.
- **v2 — Finished Build.** A mature conversion system: broad Java
  compatibility, an expanded standard-library compatibility layer,
  large-project support (multi-module builds, build-file handling), and
  comprehensive behavioral (differential) verification.

The single most important architectural decision is that the v1 subset is a
first-class, versioned artifact (`SUBSET` catalog, see
`docs/specifications/acceptance-criteria.md`). Every stage of the pipeline
either handles a construct, translates it with documented semantic
adjustments, or rejects it with a structured diagnostic. Silent
approximation is treated as a defect.

## 2. Governing principles

1. **Subset honesty over coverage theatre.** A transpiler that silently
   mistranslates 5% of programs is worse than one that rejects 5% with a
   precise diagnostic. Unsupported-feature reporting (Task 12) is a core
   pipeline output, not an afterthought.
2. **Java semantics first, Rust idiom second.** Where Java and Rust
   semantics conflict (integer overflow, string encoding, identity,
   checked exceptions), v1 preserves *observable Java behavior* using
   explicit runtime operations (e.g. `wrapping_add`), even when the Rust
   is less idiomatic. Idiomatic restructuring is a v2 concern, gated by
   differential tests proving behavior is unchanged.
3. **Stratified translation.** Source-faithful AST → typed, resolved,
   desugared IR → Rust AST (`syn`). No stage jumps directly from Java text
   to Rust text; each stratification is independently testable and
   snapshot-able. This is what makes a *stable, versioned* IR (Task 4)
   possible and makes debugging translation bugs tractable.
4. **Generated code must be boring.** The `rust_codegen` crate emits
   `syn` ASTs, not string templates, so output is always syntactically
   valid Rust (modulo type errors the verifier then catches). Generated
   projects must compile with no manual edits — operationalized
   (Gate 0-R, X-07) as `cargo check` on all modules plus `cargo build`
   on binary targets (AC-V1-3); that is a v1 acceptance criterion, not
   an aspiration.
5. **Untrusted input by default.** A Java project being translated is
   adversarial input: it is parsed as data, never executed, and its build
   files are never run (Task 14). Differential testing executes Java and
   Rust programs only inside an explicitly opted-in, sandboxed harness.
6. **Offline reproducibility.** Generated Rust projects must build without
   network access beyond a pinned, vendored compatibility runtime.
   Translation itself must never fetch dependencies.

## 3. Pipeline overview (Task 2)

```text
Java sources ─► discovery ─► java_parser ─► semantic ─► java_ir (lowering)
                                                              │
Gradle/Maven manifests ───────────────► compatibility       ▼
                                              translator ─► rust_codegen ─► Cargo project
                                                              │
                                          verifier ◄──────────┘
                                     (cargo check + differential tests)
```

Stage contracts (details in `translation-pipeline.md`):

| Stage | Input | Output | Failure mode |
|---|---|---|---|
| Discovery (`cli`) + manifest parse (`compatibility`) | project dir | ordered source list; `BuildModel`/`ProjectContext` | unreadable paths → diagnostic; unparseable manifest → diagnostic, scan fallback |
| `java_parser` | file text | source-faithful AST + spans | parse diagnostics, partial AST (file excluded) |
| `semantic` | ASTs (whole program) + catalog + `ProjectContext` | resolved/typed AST, symbol tables, catch scopes | resolution/type diagnostics |
| `java_ir` | resolved AST | versioned IR (desugared, typed); per-module complete/incomplete outcomes | lowering diagnostics on incomplete modules (X-02 resolution: not an internal error) |
| `compatibility` | IR type/stdlib references, `BuildModel` | mapping decisions, runtime-shim requirements | unsupported-feature diagnostics |
| `translator` | IR + mappings | Rust-oriented IR (ownership/lifetimes decided) | unsupported-feature diagnostics |
| `rust_codegen` | Rust-oriented IR | `.rs` files + `Cargo.toml` workspace (`EmitOutcome{project, diagnostics}`) | `JTR-E0500s` diagnostics; internal error only on invariant violation (matrix §1–2) |
| `verifier` | generated project (+ Java oracle, opt-in) | compile/differential report | reported, not fatal to translation |

Load-bearing reasoning: semantic analysis and compatibility *must* be
whole-program stages. Java overload resolution, package visibility, and
generic bounds cannot be decided file-by-file, and stdlib mapping decisions
affect translation (e.g. `String` → `String` vs UTF-16 backing, Task 5/9).
A per-file text transform would silently get all three wrong.

## 4. Major recommendations and their reasoning

### 4.1 Parser: evaluate `tree-sitter-java`, keep a custom-parser fallback (OD-01)

`tree-sitter-java` gives incremental, error-tolerant concrete syntax trees
with byte spans "for free", which directly serves diagnostics and error
recovery (Tasks 3, 12). The cost: we must write and maintain an adapter
from CST to our own AST, and CST shapes may shift across grammar versions
(pinned, so acceptable). A hand-written recursive-descent parser gives
full control but is the largest single work item in v1 and historically
where transpiler projects stall. **Recommendation:** Gate 1 runs a timed
spike — parse the Gate 1 corpus with `tree-sitter-java` + adapter; adopt
it if adapter bugs are localized, otherwise fall back to custom parsing.
Alternatives rejected for v1: JavaParser/ANTLR-generated parsers, because
they require a JVM or a heavy generation step inside a Rust toolchain —
the transpiler must remain a single self-contained Rust binary (Principle 6,
Task 14).

### 4.2 IR: one versioned, typed IR between semantic analysis and translation (OD-12)

`java_ir` defines IR schema v1: every node carries a `Span`, a resolved
type, and a schema version field at the document root. Desugaring
(for-each, try-with-resources, string concatenation, boxing) happens
*before* or *during* lowering into IR, so `translator` reasons about a
small, closed node set. Reasoning: without this boundary, every backend
decision (memory model, exception style) leaks backward into the parser
and semantic stages, and golden testing becomes impossible. The IR is an
internal contract, but it is *versioned and serialized for tests* because
snapshot tests on IR are the cheapest regression net we have (Task 4).

### 4.3 Memory model: arena-style heap is the leading candidate; Rc is the fallback (OD-02)

Java programs are graphs: aliasing, cycles, identity-sensitive `==`,
mutual references, and escaping references are normal. Rust ownership
cannot represent this directly. Two candidate models (full analysis in
`type-construct-and-memory-mapping.md` §6; audit detail in
`memory-model-feasibility-review.md`):

- **Typed arena / heap indices** (`ObjectId` into a slab owned by a
  `Heap`/`Runtime` context). Handles cycles, identity, and mutation
  uniformly; costs: every method signature gains heap access, generated
  code is visibly unidiomatic, borrow friction at call sites.
- **`Rc<RefCell<T>>` wrappers.** Generated code resembles Java structure
  most closely and identity is `Rc::ptr_eq`; costs: cycles leak (Java GC
  would collect them), `RefCell` borrow panics replace Java's
  always-consistent heap, no `Send`/`Sync` story for v2 threads.

**Recommendation (Gate 0-R expanded cases):** prototype *both* against
cyclic graph, shared-mutable alias, reentrant mutation, virtual dispatch
through supertype/interface references, covariant array store,
unbounded-allocation loop, and exception cause cycles; decide on
differential pass rate by case class, spurious-panic count, and
signature pollution. Leak-model memory divergence is a declared known
limitation with a measuring corpus case (AC-V1-14). This is the
highest-risk open decision in the project and is deliberately *not*
assumed here.

### 4.4 Exceptions: checked exceptions become `Result` with a boxed Java-exception type (OD-04)

Java's checked-exception discipline has no Rust analogue, but `Result`
propagation is the closest structural equivalent and it composes with
`?`. Gate 0-R adopts the hybrid (X-04/X-05 resolution; audit types §7.1):
`semantic` annotates catchable scopes; declared/caught exceptions travel
the `Result` channel; VM-thrown unchecked exceptions panic *only* where
not catchable, and become explicit checked returns inside catch scopes —
the rule is: if Java code can observe the difference, panic is forbidden.
`try-with-resources` is normatively IR explicit-close with suppressed-
exception bookkeeping; a `Drop` lowering is permitted later only where it
provably preserves close-order and suppression semantics. The remaining
OD-04 sub-decision (boxed `dyn` vs per-hierarchy enum) stays open.

### 4.5 Code generation: build `syn` trees, format with `prettyplease` (Task 11)

String templating is faster to write and is the classic source of
invalid-output bugs (escaping, precedence, missing commas) that only
surface in the verifier. Generating `syn` ASTs makes invalid syntax
unrepresentable; formatting is then deterministic. Cost: more verbose
generator code. Acceptable for v1; revisit only if profiling shows pain.

### 4.6 Standard library: a shipped compatibility runtime, tiered (Task 9)

Generated projects depend on a `java_compat` runtime crate maintained as a
real, compilable/tested workspace crate and *vendored* into generated
projects at generation time (Gate 0-R, F-HIGH-03; OD-07 closed) — never
fetched from the network at build time (Principle 6), version-stamped. Coverage is tiered:
Tier 1 (`java.lang` basics, `StringBuilder`, core collections,
`System.out`) is required for v1; Tier 2–3 are v2. Every mapped API carries
a fidelity note (e.g. `HashMap` iteration order is unspecified in both
languages but *differs* — differential tests must not depend on it).

### 4.7 Build files: parse Maven now, Gradle incrementally, never execute either (OD-06)

`pom.xml` is declarative XML and can be parsed safely (with DTDs/external
entities disabled — see Task 14). Gradle build scripts are *programs*;
executing them to learn dependencies means running untrusted code.
v1/Gradle: support the common declarative subset by static parsing plus an
explicit user-supplied mapping file; full Gradle fidelity is a v2 item
with a sandboxed-execution design review. Multi-module Maven reactors map
to Cargo workspaces (Task 10).

## 5. Hard semantic mismatches (summary; detail in specifications)

| Java | Rust | v1 stance |
|---|---|---|
| 32/64-bit wrap-on-overflow ints | panic (debug) / wrap (release) | explicit `wrapping_*` ops — observable parity |
| `char` = UTF-16 code unit; `String` = UTF-16 | `char` = scalar; `String` = UTF-8 | OD-03 backing still open; Gate 0-R fixes index semantics: all Tier-1 index APIs operate on a UTF-16 view (types §2); surrogate-splitting results are a declared v1 limitation |
| Reference identity `==`, GC cycles | ownership, `Drop` | OD-02 memory model; identity via heap id / `ptr_eq` |
| Checked exceptions | `Result`/panic | OD-04; propagation threaded through signatures |
| Interface + single class inheritance, virtual dispatch | traits, no inheritance | trait per interface; class hierarchy via composition + delegation traits (Task 6) |
| Erased generics, wildcards, covariant arrays | monomorphized generics, invariant `Vec` | bounds extracted at semantic stage; covariant arrays via `JavaArray` + runtime store check (`ArrayStoreException`), diagnosed where unsound (types §2) |
| `synchronized`, monitors, `wait/notify` | `Mutex`/`Arc`, no monitor semantics | **excluded from v1 subset**; diagnostic + v2 design |
| Reflection, classloaders, finalizers, weak refs | none | **unsupported** (v1+v2: diagnostic only, except a narrow v2 reflection subset — OD in roadmap) |

## 6. Crate shape (summary; detail in `crate-responsibility-matrix.md`)

Eight stage crates + foundation crate `jtr_model`, one-way dependency
DAG, no cycles (Gate 0-R Correction 1; `cli` is composition root and
nothing depends on it — the two cycles in the original text, audit
X-01/F-CRIT-01, are removed):

```text
jtr_model ─► java_parser ─► semantic ─► java_ir ─► compatibility ─► translator ─► rust_codegen ─► verifier
cli ─► all of the above (composition only)
                                                                                     
```

Each crate owns exactly one stage contract from §3. `compatibility` is a
*policy/data* crate (mapping tables + runtime-shim sources) consumed by
`translator`/`rust_codegen`; it must not depend on parser or semantic
internals, only on IR-level type references — this keeps mapping tables
testable in isolation.

## 7. Verification stance (Tasks 13, 15)

Translation correctness claims are only as good as the differential
harness: compile and run the Java original and the generated Rust under
identical inputs, compare stdout/stderr/exit status/artifacts. v1
acceptance is defined over a *frozen corpus with a declared feature
catalog* (see `acceptance-criteria.md`), not over "Java" in the abstract.
Known nondeterminism (`HashMap` order, `Random` without seed, time,
identity hash codes) is catalogued and excluded or normalized in the
harness — pretending otherwise would produce flaky gates.

## 8. Security stance (Task 14)

The translator is a parser of untrusted code, full stop: no execution of
input Java, no execution of Maven/Gradle lifecycle code, no network.
Generated-code compilation and differential execution happen only in the
`verifier` under explicit opt-in flags, with resource limits, in a
sandbox/working-copy of the generated project. Parser-level resource caps
(file size, nesting depth, node count) are v1 requirements, because a
pathological input must produce a diagnostic, not an OOM/hang.

## 9. Traceability: Gate 0 tasks → documents

| Task | Where specified |
|---|---|
| 1 Crate responsibilities/interfaces | `crate-responsibility-matrix.md` |
| 2 Translation pipeline | `translation-pipeline.md`, §3 above |
| 3 Parsing & AST | `specifications/java-parsing-ast-and-ir.md` §1–3 |
| 4 Versioned IR | same doc §4–6 |
| 5 Type mapping | `specifications/type-construct-and-memory-mapping.md` §1–3 |
| 6 Classes/interfaces/inheritance/generics | same doc §4 |
| 7 Identity/GC/memory | same doc §5–6 |
| 8 Exceptions & control flow | same doc §7–8 |
| 9 Stdlib compatibility | `specifications/compatibility-and-build-systems.md` §1–4 |
| 10 Dependencies & build systems | same doc §5–8 |
| 11 Rust/Cargo generation | same doc §7 + `translation-pipeline.md` §6 |
| 12 Diagnostics & recovery | `specifications/diagnostics-verification-and-security.md` §1–3 |
| 13 Differential testing | same doc §4–5 |
| 14 Security boundaries | same doc §6 |
| 15 v1/v2 acceptance criteria | `specifications/acceptance-criteria.md` |
| Roadmap & unresolved decisions | `development/roadmap-and-unresolved-decisions.md` |

## 10. Non-goals for Gate 0

No code, no dependencies, no directory changes. Open decisions OD-01…OD-12
are carried explicitly in the roadmap document with decision gates; none
of them is silently assumed in the specifications — where a specification
needs a placeholder, it names the OD it depends on. (Gate 0-R closes
OD-05/OD-07 and narrows OD-04 — see roadmap §3.)

## 11. Language-version compatibility strategy (Gate 0-R)

- **Java:** the catalog is feature-based, not version-number-based
  (acceptance §1 feature IDs). Syntax baseline for grammar purposes is
  Java 21 LTS (sealed 17, pattern `instanceof` 16, switch expressions 14,
  text blocks 15 are the newest *included* features); post-21 constructs
  parse as extension/unsupported nodes and diagnose by feature ID, never
  by version guess. Per-project `--java-version` (from manifest) gates
  feature availability; newer JDKs extend the catalog only via FEAT
  process (engineering-operations §3), each with corpus + differential
  evidence. The parser grammar version is pinned per translator release
  and recorded in generated-code headers.
- **Rust:** generated projects target **edition 2021** and use no
  dependencies beyond the vendored `java_compat` crate, so generated code
  depends only on stable Rust features available in edition 2021.
  The translator itself declares a minimum supported Rust version
  (`rust-version` in its workspace manifests, ratified at v0.01) and is
  tested on that MSRV and on current stable; `prettyplease`/`syn`
  versions are pinned in the workspace lockfile so formatting is a
  function of translator version (AC-V1-9). Raising MSRV/edition is a
  major-version decision recorded in the changelog; generated projects
  stamp translator + compat + IR-schema versions so staleness is
  detectable without recompilation archaeology.
