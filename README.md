# Java.TO.Rust

A Java-to-Rust transpiler for the frozen v1 subset (catalog L-01…L-11 /
S-01…S-08). It parses Java 21 sources, resolves them semantically,
lowers to a typed IR, and emits a Cargo project whose runtime behaviour
matches the Java originals on the frozen corpus.

## Status

v1.0 candidate. Gate 1 frozen corpus (135 cases) verifies end-to-end:

- 120 positive-tier cases (basic/classes/collections): translate clean,
  generated Rust builds, stdout matches `java` execution exactly.
- 15 advanced-tier cases: diagnosed (never silently passed).
- 4 golden examples in `examples/` (java → expected_rust pairs).

## Pipeline

`jtr_model → java_parser → semantic → java_ir → compatibility →
translator → rust_codegen → verifier`, with `cli` as composition root.
`java_compat` is a real workspace crate vendored into every generated
project (single-file runtime: collections, strings with UTF-16 view
semantics, math, `Random`, throwables, printing).

Memory model (OD-02 selected under the DEC-01 lexicographic rubric):
concrete objects are `Rc<Struct>` with per-field `RefCell`s; supertype
values are `Rc<dyn Trait>`. See
`docs/development/gate-1-od02-spike-report.md`.

## Usage

```sh
cargo build --release -p cli
java-to-rust <INPUT_DIR_OR_FILE> -o <OUTPUT_DIR> [--verify] [--verify-differential] [--strict] [--force]
```

- Exit codes: 0 success · 1 diagnostics · 2 strict-unsupported ·
  3 usage/IO · 4 verification failure.
- Generated projects are detached (`[workspace]`), edition 2021,
  depend only on the vendored `java_compat`.
- Unsupported constructs (lambdas, records, anonymous/inner classes,
  JPMS, `? super`, switch patterns, `finalize`, streams, reflection,
  incomplete imports, …) produce precise `JTR-E0xxx` diagnostics —
  never silent miscompilation.

## Layout

- `crates/` — the eight pipeline crates + `cli` + `java_compat`.
- `tests/` — frozen corpus + `corpus-manifest.json` (SHA-256 pinned).
- `examples/` — golden Java/Rust pairs.
- `spikes/` — Gate 1 spike prototypes and sweep harnesses.
- `docs/` — specifications, Gate 0/1 records, decisions.

## Verification

See `docs/development/gate-1-exit-package.md` for the Gate 1 exit
evidence (corpus freeze, spike reports, decision consistency, hash
integrity).
