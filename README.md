# Java.TO.Rust

A Java-to-Rust transpiler written in Rust. It parses supported Java source
code, performs semantic analysis, lowers it into an intermediate
representation, and generates Rust projects. It targets the frozen v1
subset (catalog L-01…L-11 / S-01…S-08 in
`docs/specifications/acceptance-criteria.md`); unsupported constructs
produce diagnostics rather than silent miscompilation.

## Project Status

**Work in Progress (WIP) — experimental, not production-ready.** Do not
rely on it for complete Java compatibility.

The project has completed substantial v1 development, including a frozen
test corpus, differential verification, runtime compatibility work, and
multiple architecture decisions. However, important limitations remain:

- Java exception propagation is incomplete (R4): exceptions thrown
  through called methods are not reliably caught by callers, and several
  `finally` paths are broken. The exception differential suite
  (`crates/cli/tests/exceptions_differential.rs`) currently reports
  **6 passed, 12 failed out of 18**; the 12 failures are this outstanding
  propagation/`finally` limitation.
- The `UnboundedLoop` translation case remains unresolved. Latest
  recorded corpus results: 120 successful positive-tier cases and this
  1 known failure (`run_corpus`: ok=120 fail=1; differential:
  pass=120 fail=1).
- User-defined throwable types do not yet receive the full inherited
  `Throwable` behaviour (`getMessage()`/`toString()`) that builtin
  exception types get; nullable `String` values are modelled only at
  direct `getMessage()` use sites (concatenation, printing, null
  comparisons) — assigning a null message to a `String` variable reads
  as an empty string.
- Some Java runtime behaviours and language constructs are not fully
  supported; see `docs/STATUS.md` for the current known gaps.

Historical Gate 1 results include 120 successful positive-tier corpus
cases, 15 advanced diagnostic cases, and 4 golden examples. These are
historical evidence, not a guarantee that the current working tree
passes every test.

## Build and Usage

Prerequisites: a Rust toolchain (`cargo`) and, for differential/corpus
checks, a JDK (`javac`/`java`) on `PATH`.

```sh
cargo build --release -p cli
java-to-rust <INPUT_DIR_OR_FILE> -o <OUTPUT_DIR> [--verify] [--verify-differential] [--strict] [--force] [--java-assertions]
```

- Exit codes: 0 success · 1 diagnostics · 2 strict-unsupported ·
  3 usage/IO · 4 verification failure.
- Generated projects are detached (`[workspace]`), edition 2021, and
  depend only on the vendored `java_compat` runtime, which is emitted
  with its MIT license notice (`java_compat/LICENSE`).

## Tests

```sh
cargo test --workspace --lib
cargo test -p cli --test exceptions_differential
```

The exception differential suite is currently expected to report
**6 passed, 12 failed** (see limitations above); the failures are known
and tracked, not hidden. Corpus and spike harnesses live in `spikes/`
(PowerShell, Windows) and `tests/` (frozen corpus with
`corpus-manifest.json`); see `docs/STATUS.md` and
`docs/development/gate-1-exit-package.md` for recorded evidence.

## Layout

- `crates/` — the pipeline crates (`jtr_model`, `java_parser`,
  `semantic`, `java_ir`, `compatibility`, `translator`, `rust_codegen`,
  `verifier`), composed by `cli`, plus the vendored `java_compat`
  runtime crate.
- `tests/` — frozen corpus + `corpus-manifest.json`.
- `examples/` — golden Java/Rust pairs.
- `spikes/` — Gate 1 spike prototypes and sweep harnesses.
- `docs/` — specifications, architecture/Gate records, decisions, and
  the v2 draft plan (`docs/V2-PLAN.md`).

## License

MIT — see [LICENSE](LICENSE) (`Java.TO.Rust contributors`). The
`java_compat` runtime copied into generated projects carries the same
MIT notice.

## Contributing

Contributions, bug reports, and technical feedback are welcome. When
reporting a bug, please include the minimal Java source that reproduces
it, the exact CLI command you ran, and the expected vs. actual
stdout/exit code.
