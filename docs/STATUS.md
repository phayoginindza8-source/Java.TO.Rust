# Project Status — Java.TO.Rust

Last updated: 2026-12-26 (verified against commit `c5788aa` on branch `master`)

## 1. Current State

- **Repository state**: Branch `master` at commit `c5788aa` (`java-to-rust: v1.0 finalization - complete acceptance evidence, leak case, and freeze`), with local uncommitted changes in `.gitignore`, `AGENTS.md`, `CLAUDE.md`, and this `docs/STATUS.md`.
- **Architecture**: 10-crate Cargo workspace (`edition = "2021"`, `resolver = "2"`):
  `jtr_model` → `java_parser` → `semantic` → `java_ir` → `compatibility` → `translator` → `rust_codegen` → `verifier`, composed by `cli`, plus the vendored `java_compat` runtime crate.
- **Memory model & runtime**: Concrete Java objects lower to `Rc<Struct>` with per-field `RefCell`s and supertypes/interfaces to `Rc<dyn Trait>`; `java_compat` provides collections (`JavaArray`, `JavaArrayList`, `JavaHashMap`, `JavaHashSet`), UTF-16-indexed `String` helpers, `JavaStringBuilder`, `JavaRandom`, math, and throwable/printing helpers.
- **`codebase-memory` index** (`C-Users-Cthe-PC-Documents-ChatGPT-Java.TO.Rust`): `ready` (`2480` nodes, `7270` edges; `151` Java, `17` Rust, and `14` TOML files indexed; `0` partial/unusable/skipped files; `27` directories and `18` files excluded by design via `.gitignore` / ignore rules).

## 2. What Has Been Verified

### Verified directly in this session
- **Workspace unit tests (`cargo test --workspace`)**: **20 passed, 0 failed** (0 doc-tests):
  - `compatibility`: 5 passed
  - `java_compat`: 6 passed
  - `java_parser`: 3 passed
  - `jtr_model`: 2 passed
  - `rust_codegen`: 2 passed
  - `verifier`: 2 passed
  - `cli`, `java_ir`, `semantic`, `translator`: 0 unit tests each
- **Corpus manifest & source hashes (`spikes/verify_manifest.ps1`)**: **Passed** — `tests/corpus-manifest.json` SHA-256 `60fe3f222cf34c92f6c4a44140878b59580f96c3b495076909d57fb1b502a2ce`, `135/135` corpus cases matched (`ok=135 bad=0`).
- **End-to-end CLI differential check (`examples/java/Hello.java`)**:
  - With an **absolute** input path and `--verify-differential` (output in temp dir): **Passed** (`stdout match (18 bytes)`, exit code `0`).
  - With a **relative** input path (`examples/java/Hello.java --verify-differential`): **Failed** (exit code `4`, see Known Gaps).

### Recorded on disk from prior runs (not re-executed in this session)
- `docs/development/gate-1-exit-package.md` and `spikes/` logs record:
  - `spikes/diff_corpus.log`: `differential(stdout): pass=120 fail=0`
  - `spikes/adv_out.txt`: `advanced: diagnostic=15 silent-pass=0`
  - `spikes/examples_out.txt`: `examples: pass=4 fail=0`

## 3. Known Gaps & Issues

1. **Relative input path bug in `--verify-differential`**:
   - `crates/verifier/src/lib.rs` (`differential_one`) invokes `javac` with `current_dir(gen_dir)` using the uncanonicalized `java_file` path from `crates/cli/src/main.rs`. Passing a relative path (e.g., `examples/java/Hello.java`) fails with `javac failed: error: file not found` and exit code `4`.
2. **Missing unit test coverage in core pipeline crates**:
   - `cli`, `java_ir`, `semantic`, and `translator` currently have **0** unit tests in `cargo test --workspace`.
3. **Compiler and Cargo manifest warnings**:
   - Workspace builds emit warnings for unused workspace fields (`Cargo.toml` `version`/`license`), unused dependencies (`cli` → `serde`, `verifier` → `rust_codegen`), unused variables/imports/mutability (`java_parser`, `semantic`, `java_ir`, `rust_codegen`), non-snake-case `JOptionVoid` (`semantic`), and 13 dead-code/unused warnings in `translator`.
4. **Suites not re-verified on current HEAD (`c5788aa`)**:
   - Full 120-case positive corpus (`spikes/run_corpus.ps1`, `spikes/diff_corpus.ps1`), 15-case advanced tier (`spikes/check_advanced.ps1`), 5-case fidelity suite (`spikes/run_fidelity.ps1`, including `TryCrossing.java`), 4-example suite (`spikes/run_examples.ps1`), determinism check (`spikes/check_determinism.ps1`), and multi-module Maven spike (`spikes/check_maven.bat` on `spikes/maven_multi`) were not run in this session.
5. **Documented & code-level runtime/subset limitations**:
   - Reference cycles in `Rc`/`RefCell` objects leak (`tests/collections/UnboundedLoop.java`, AC-V1-14).
   - `java_compat::substring_utf16` panics if a substring boundary splits a UTF-16 surrogate pair (`crates/compatibility/java_compat/src/lib.rs`).
   - `docs/development/gate-1-exit-package.md` still mentions `JTR-E0503` for try-crossing `return`/`break`/`continue`, whereas `crates/translator/src/lib.rs` (updated in `c5788aa`) no longer emits `JTR-E0503` and implements try-crossing lowering (unverified at runtime here).
6. **Code graph / indexing gaps (`codebase-memory`)**:
   - `40` files (17 Rust, 23 Java) have unresolved call edges in the graph (mostly Rust stdlib/trait methods).
   - `spikes/maven_multi` (`Module1Main.java`, `Module2Helper.java`), `spikes/fidelity-out/probe_cast*.java`, and `spikes/` test scripts (`check_determinism.ps1`, `check_maven.bat`) are excluded from indexing by `.gitignore`.

## 4. Next Steps

1. **Fix `--verify-differential` relative-path handling** in `crates/cli/src/main.rs` / `crates/verifier/src/lib.rs` by canonicalizing `java_file` before running `javac`, and add a unit/integration test for it.
2. **Re-run all verification suites on HEAD `c5788aa`** (`run_corpus.ps1`, `diff_corpus.ps1`, `check_advanced.ps1`, `run_fidelity.ps1`, `run_examples.ps1`, `check_determinism.ps1`, `check_maven.bat`) and update `docs/development/gate-1-exit-package.md` if needed so docs match current code.
3. **Add unit tests** to `semantic`, `java_ir`, `translator`, and `cli`.
4. **Clean up build warnings** (`Cargo.toml` unused fields, unused crate dependencies, and dead-code/unused warnings across `java_parser`, `semantic`, `java_ir`, `translator`, `rust_codegen`).
5. **Review working tree changes** (`.gitignore`, `AGENTS.md`, `CLAUDE.md`, `docs/STATUS.md`) before committing.
