# Java.TO.Rust — Crate Responsibility Matrix (Task 1)

One crate per pipeline stage, plus one foundation crate (`jtr_model`,
Gate 0-R Correction 1: eight stage crates unchanged, foundation added to
break the cycles found in audit F-CRIT-01). Dependencies point in one
direction only (`cli` is composition root at the top, `jtr_model` at the
bottom); nothing depends on `cli`. A dependency from a lower crate to a
higher one is an architecture defect. Signatures below are
*specification-level* (illustrative Rust types), not implementation.

## 1. Matrix

| Crate | Owns (single responsibility) | Inputs | Outputs | Must NOT do | Depends on |
|---|---|---|---|---|---|
| `jtr_model` | Foundation types ONLY: `Span/FileId/NodeId`, `Diagnostic`+codes, nominal `JavaTypeRef`/type-use descriptors, `BuildModel`, subset-catalog & stdlib-catalog *schemas*, `ProjectContext`, cap defaults | — | types used by all stages | any logic, I/O, parsing | (leaf) |
| `cli` | Argument parsing, orchestration, **project discovery + path policy** (walk, confinement, caps), output layout, exit codes; composes catalogs/`ProjectContext` and passes them down | argv, config file | exit status; invokes stages in order | contain translation logic | all stage crates (composition root only) |
| `java_parser` | Java text → source-faithful AST; spans; parse diagnostics; error recovery | source text per file | `JavaAst` (per file) + diagnostics | resolve names, know types, know Rust | `jtr_model` (+ parser engine) |
| `semantic` | Whole-program name resolution, type checking (subset), symbol tables, definite-assignment checks, overload resolution, catch-scope annotation (for OD-04 hybrid, types §7.1), subset enforcement | all file ASTs + stdlib catalog (schema: `jtr_model`; contents composed by `cli`) + `ProjectContext` (encoding, Java version, modules) | resolved/typed AST; resolved-type/signature index keyed by node id | emit Rust, decide memory model, parse build files | `java_parser`, `jtr_model` |
| `java_ir` | Versioned IR schema (§4 foundations); lowering from resolved AST; desugaring; IR serialization for tests/debug dumps | resolved AST | `IrModule` documents (schema-versioned); incomplete modules flagged, never silently partial | Java source syntax, Rust syntax, I/O policy | `semantic`, `jtr_model` |
| `compatibility` | Java stdlib/API mapping tables (contents); subset-catalog contents; **manifest parsing** (pom.xml safe-XML, Gradle static scan → `BuildModel`); dependency mapping decisions; `java_compat` sources (real workspace crate, vendored at generation) | IR type references; manifest files | `BuildModel`; mapping decisions + diagnostics; shim source set (version-stamped) | parse **Java**, type-check, generate project files | `jtr_model`, `java_ir` |
| `translator` | IR → Rust-oriented IR: ownership/memory-model application (OD-02), exception threading (OD-04), dispatch-table + inheritance lowering, generics instantiation strategy | `IrModule`s (complete only) + mapping decisions | `RustIrModule`s + diagnostics | emit text; re-parse Java; consult manifests directly | `jtr_model`, `java_ir`, `compatibility` |
| `rust_codegen` | Rust-oriented IR → `syn` ASTs → formatted `.rs`; Cargo workspace/project generation; vendoring `java_compat` sources | `RustIrModule`s, shim requirements | file tree under output dir + diagnostics | decide semantics; **execute anything (never)** | `jtr_model`, `translator`, `compatibility` (shim sources) |
| `verifier` | `cargo check` (all modules) + `cargo build` (binary targets) of generated project copy; optional sandboxed differential runs vs Java oracle; report aggregation. Owns its config types | generated project (+ Java sources/toolchain if opted in) | structured verification report | modify generated code; run without opt-in when executing untrusted code | `jtr_model`, `rust_codegen` (layout knowledge only) |

## 2. Interface contracts (specification-level)

```text
java_parser::parse_file(path, text) -> ParseOutcome { ast: Option<JavaAst>, diagnostics }  // None = file excluded
semantic::analyze(&[JavaAst], &StdlibCatalog, &ProjectContext) -> AnalysisOutcome { resolved, diagnostics }
java_ir::lower(&ResolvedProgram) -> LowerOutcome { modules, diagnostics }   // per-module partial; incomplete flagged
compatibility::manifest::parse(dir) -> ManifestOutcome { model: Option<BuildModel>, diagnostics }
compatibility::resolve(&BuildModel, &[IrTypeRef]) -> MappingOutcome { set, diagnostics }
translator::translate(&[IrModule], &MappingSet, &TargetOptions) -> TranslateOutcome { modules, diagnostics }
rust_codegen::emit(&[RustIrModule], &EmitOptions) -> EmitOutcome { project: Option<EmittedProject>, diagnostics }
verifier::verify(&EmittedProject, &VerifyOptions) -> VerifyOutcome { report, diagnostics }
cli::run(args) -> ExitCode   // 0 ok · 1 diagnostics-error · 2 unsupported-feature(strict) · 3 internal · 4 verify-failed
```

Uniform rule (Gate 0-R): every stage returns an outcome struct carrying
partial results *and* diagnostics; `Result<_, Vec<Diagnostic>>`
all-or-nothing signatures are retired (audit F-HIGH-02, X-02).

Contract rules:

1. **Diagnostics flow beside data, never instead of it.** Every stage
   returns partial results plus diagnostics where recovery is defined
   (Task 12); genuinely internal failures (including codegen invariant
   violations) surface as internal errors (exit 3), never as diagnostics
   masquerading as user errors.
2. **No stage re-reads another stage's raw input.** `semantic` receives
   ASTs, not files; `translator` receives IR + mappings, not ASTs. This is
   what keeps stages independently testable with golden files.
3. **`compatibility` is data + vendored runtime sources.** Its mapping tables are the
   single source of truth for "which Java API maps to what Rust". If a
   mapping is not in the table, the feature is unsupported by definition
   — there is no ad-hoc mapping in `translator`.
4. **`verifier` is the only crate permitted to execute anything**
   (cargo, and — under opt-in sandboxing — the Java oracle and generated
   binaries). `cli` coordinates; it never shells out directly.

## 3. Error/ownership of cross-cutting concerns

| Concern | Owner | Consumed by |
|---|---|---|
| `Span`, `Diagnostic`, codes, `FileId/NodeId` | `jtr_model` | all stages |
| Nominal type refs / `BuildModel` / catalog schemas / `ProjectContext` | `jtr_model` | `semantic`, `compatibility`, `cli` |
| Resolved Java types (semantic types) | `semantic` | `java_ir` (lowering input) |
| IR schema + versioning/migration | `java_ir` | `translator`, tests |
| Stdlib catalog & subset catalog *contents* | `compatibility` (composed/passed by `cli`) | `semantic` (via `jtr_model` schema), `translator` |
| Memory-model policy (OD-02) | `translator` (policy types in `java_ir`) | `rust_codegen` |
| `java_compat` crate (real, compilable workspace crate) | `compatibility` owns sources; `rust_codegen` vendors them version-stamped | generated projects; workspace tests |
| Exit codes / strictness policy | `cli` | — |
| Discovery, path confinement, cap enforcement at walk time | `cli` | `java_parser` (per-file caps also enforced there) |

## 4. Why eight stage crates (+ foundation) and not fewer

Each boundary above is a place where the *question being asked changes
kind*: syntax (parser) → meaning (semantic) → normalized meaning (IR) →
policy (compatibility/translator) → text (codegen) → evidence (verifier).
Merging any adjacent pair couples two kinds of change: e.g. parser-engine
swap (OD-01) must not touch translation; memory-model swap (OD-02) must
not touch parsing. The crate count is driven by those change axes, not by
a preference for granularity. The `jtr_model` foundation (Gate 0-R) is
not a stage split: it exists because catalog *schema*, spans, diagnostics,
and `BuildModel` are needed below both `semantic` and `compatibility`,
and placing them in either recreated the F-CRIT-01 cycles. A separate
runtime `diagnostics` logic crate remains unnecessary — types live in
`jtr_model`, codes are allocated per stage owner (diagnostics doc §1).
