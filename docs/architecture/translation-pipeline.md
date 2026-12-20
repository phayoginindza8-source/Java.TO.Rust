# Java.TO.Rust — Translation Pipeline Specification (Tasks 2, 11)

## 1. End-to-end flow

```text
1. DISCOVER   `cli` walks project root (caps: Task 14, values in
              diagnostics §6) → .java files; `compatibility::manifest`
              parses pom/Gradle → BuildModel (→ ProjectContext)
2. PARSE      per file: text → JavaAst + spans + parse diagnostics
3. ANALYZE    whole-program: packages/imports, symbol tables, overload
              resolution, type checking (subset), definite assignment,
              catch-scope annotation, subset-catalog enforcement;
              record & annotation-type declarations diagnose here
              (`JTR-E0200s`) — semantic preemption (Gate 0-R3, F-R2R-06)
4. LOWER      resolved AST → versioned IR (per-module outcomes);
              desugar (for-each, try-with-resources, string concat,
              boxing, multi-catch, switch expressions → result-slot
              if/else, IR doc rule 10)
5. MAP        stdlib/API refs → compatibility decisions; BuildModel →
              Cargo dependency model
6. TRANSLATE  IR → Rust-oriented IR: memory model (OD-02), Result
              threading (OD-04), dispatch/inheritance lowering (Task 6),
              generics strategy, async/thread exclusion enforcement
7. GENERATE   Rust-oriented IR → syn trees → formatted .rs files;
              Cargo.toml/workspace; java_compat runtime sources
8. VERIFY     only under explicit `--verify` (compiling generated code
              executes cargo build tooling, so it is opt-in execution —
              diagnostics §6, X-10 resolution): `cargo check` all modules
              + `cargo build` binary targets; differential runs under
              separate `--verify-differential` sandbox opt-in. Default
              translation never invokes cargo/java.
```

## 2. Stage rules

- **Discovery** is deterministic (sorted paths) and records *relative*
  paths only; symlink escapes and paths outside the root are rejected
  (Task 14). Encodings: Java sources are decoded per `javac` rules
  (UTF-8 assumed; `-encoding` from manifest if declared; `\uXXXX` escapes
  handled by the parser, since they are part of Java's translation phase).
- **Parse** never fails the whole translation for one file: a file with
  parse errors yields a partial AST, diagnostics, and is excluded from
  later stages while other files proceed (Task 12). Type references to
  excluded files become "unresolved" diagnostics downstream, not panics.
- **Analyze** is whole-program. Single-file analysis exists only as a
  test utility. Overload resolution uses Java's applicability/most-specific
  rules over the *subset* type system; ambiguous/widening cases Java would
  reject must produce `semantic` diagnostics — the translator never guesses.
- **Lower** is per-module total over the subset: a module is either fully
  typed and complete, or flagged *incomplete* with diagnostics.
  Modules whose declarations were semantically preempted (records,
  annotation types, bodied enum constants — IR doc rule 9) are
  incomplete by construction and never reach lowering as complete. The IR
  error sentinel may exist only inside incomplete modules (IR doc §4
  lifecycle); `translator` refuses incomplete modules with `JTR-E0500s`
  and never emits code for them. No sentinel reaches `translator` in
  complete modules.
- **Map** consults only the compatibility tables. An API/type absent from
  the tables ⇒ `UNSUPPORTED` diagnostic with the exact Java API name;
  mapping is never inferred from name similarity.
- **Translate** is where all OD-dependent policy lives (memory, exceptions,
  inheritance). It must be possible to re-run translate+generate with a
  different policy object without touching earlier stages — this property
  is what makes the OD-02 spike cheap.
- **Generate** is pure: Rust-oriented IR + options → file list. No
  timestamps or absolute paths in output (reproducibility; golden tests).
- **Verify** never writes into the *input* project; it operates on a copy
  of the generated project in a scratch/sandbox directory.

## 3. Subset enforcement points

The v1 Java subset (catalog in `acceptance-criteria.md`) is enforced at
the earliest stage that can decide it: syntax constructs at parse/lower,
type/API constructs at analyze/map, concurrency/reflection/records/
annotation types at analyze (`JTR-E0200s`, semantic-owned per diagnostics §1; unsupported
*library APIs* are `JTR-E0400s`, compatibility-owned). Features outside the subset
must each produce a diagnostic naming the feature — a construct that
"happens to work" through an unplanned path is a bug, because its
semantics were never specified or tested.

## 4. Outputs

```text
<output>/
├── Cargo.toml                  (workspace if multi-module, else package)
├── crates/<module>/            (one Cargo package per Java module/project)
│   ├── Cargo.toml
│   └── src/…                   (main.rs for apps with main(), lib.rs otherwise)
├── java_compat/                (emitted runtime shim crate, §compat doc)
└── java-to-rust-report.json    (diagnostics + unsupported-feature summary)
```

Package-vs-module naming: Java packages map to Rust *modules* inside a
crate, not crates. Maven modules/Gradle subprojects map to Cargo packages
in a workspace (compatibility doc §7).

## 5. Determinism and idempotence

Same input + same options ⇒ byte-identical output (sorted iteration
everywhere; no HashMap-order leakage into emission). Re-running into an
existing output directory requires `--force`-style confirmation in `cli`;
the translator never silently overwrites user files (project constraint,
and good generated-code hygiene).

## 6. Code generation rules (Task 11 detail)

- Emit via `syn` AST construction + `prettyplease`; no string templating
  of executable code (templating allowed only for `Cargo.toml`/README
  boilerplate, which is data-shaped).
- Name sanitization: Rust keywords, `r#` raw identifiers only where the
  *Java* name must be preserved in APIs; otherwise systematic renaming
  (`type` → `type_`) with a reported mapping table in the JSON report.
- Every generated file begins with a header comment: source Java file(s),
  IR schema version, translator version. No other commentary is generated.
- `unsafe` is forbidden in generated code in v1. If a future memory model
  needs it, that is a recorded OD with a security review (Task 14).
