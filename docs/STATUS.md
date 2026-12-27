# Project Status — Java.TO.Rust

Last updated: 2026-12-27 (verified against commit `34d6b7f` on branch `master`)

## 1. Current State

- **Repository state**: Branch `master` at commit `34d6b7f` (`Require matching exit codes in differential verification`). At the start of the 2026-12-27 verification session there were **no modified tracked files**; the untracked files were leftovers from a previous agent session that hit a rate limit: `spikes/adv_out.txt`, `spikes/binary_out/`, `spikes/binary_run.txt`, `spikes/binary_strict.txt`, `spikes/check_determinism.ps1`, `spikes/check_maven.bat`, `spikes/cli_help.txt`, `spikes/det1/`, `spikes/det2/`, `spikes/diffo.txt`, `spikes/examples_out.txt`, `spikes/identity_out/`, `spikes/maven_multi/`, `spikes/maven_run.txt`, `spikes/trycrossing_out/`, `spikes/unbounded_out/`, `spikes/unbounded_run.txt`, `translated-output/`. (`spikes/check_determinism.ps1` and `spikes/check_maven.bat` are new untracked scripts from that session.) This `docs/STATUS.md` update is itself uncommitted — per session instructions, nothing was committed. Currently also uncommitted: modifications to `spikes/diff_corpus.ps1`, `spikes/run_fidelity.ps1`, and `spikes/run_examples.ps1` (exit-code checking added — see §2).
- **Architecture**: 10-crate Cargo workspace (`edition = "2021"`, `resolver = "2"`):
  `jtr_model` → `java_parser` → `semantic` → `java_ir` → `compatibility` → `translator` → `rust_codegen` → `verifier`, composed by `cli`, plus the vendored `java_compat` runtime crate. (Unchanged since `c5788aa`: `git diff c5788aa..34d6b7f` touches only `crates/verifier/src/lib.rs`, `AGENTS.md`, `CLAUDE.md`, `docs/STATUS.md`.)
- **Memory model & runtime**: Concrete Java objects lower to `Rc<Struct>` with per-field `RefCell`s and supertypes/interfaces to `Rc<dyn Trait>`; `java_compat` provides collections (`JavaArray`, `JavaArrayList`, `JavaHashMap`, `JavaHashSet`), UTF-16-indexed `String` helpers, `JavaStringBuilder`, `JavaRandom`, math, and throwable/printing helpers.
- **`codebase-memory` index** (`C-Users-Cthe-PC-Documents-ChatGPT-Java.TO.Rust`, read 2026-12-27 via the server's `cli` mode — the MCP connector is not mounted in-session): `ready` (`4344` nodes, `12105` edges; `295` files indexed: `153` Java, `31` Rust, `28` TOML, `59` Markdown, `13` PowerShell, `8` JSON, `3` XML; `3` partial-parse files, `1` unusable file, `0` skipped; `22` directories and `8` files excluded by design via ignore rules; `52` files with unresolved call edges). Partial/unusable files: `spikes/check_determinism.ps1`, `spikes/maven_multi/module1/src/main/java/Module1Main.java`, `spikes/maven_multi/module2/src/main/java/Module2Helper.java` (both UTF-16), and `spikes/maven_multi/module2/module.xml` (UTF-16, whole file unusable). Index is git-watched and current as of this update.

## 2. What Has Been Verified

### Verified directly in the 2026-12-27 session (HEAD `34d6b7f`)
- **Workspace unit tests (`cargo test --workspace`)**: **24 passed, 0 failed** (0 doc-tests):
  - `compatibility`: 5 passed
  - `java_compat`: 6 passed
  - `java_parser`: 3 passed
  - `jtr_model`: 2 passed
  - `rust_codegen`: 2 passed
  - `verifier`: 6 passed (`differential_one_accepts_relative_paths`, `differential_rejects_same_output_different_exit_codes`, `differential_accepts_same_output_same_nonzero_exit_code`, `differential_rejects_missing_binary_start_failure`, `normalize_trims_only_trailing_newlines`, `verify_outcome_shape`)
  - `cli`, `java_ir`, `semantic`, `translator`: 0 unit tests each
- **Corpus manifest & source hashes (`spikes/verify_manifest.ps1`, re-run)**: **Passed** — `tests/corpus-manifest.json` SHA-256 `60fe3f222cf34c92f6c4a44140878b59580f96c3b495076909d57fb1b502a2ce`, `135/135` corpus cases matched (`ok=135 bad=0`). The manifest covers 40 basic + 40 classes + 40 collections + 15 advanced cases; `tests/collections/UnboundedLoop.java` (added in `c5788aa`) is **not** in the manifest.
- **Verification suite results (all seven run this session on `34d6b7f`)**
  - `spikes/run_corpus.ps1`: **ok=120 fail=1** — `UnboundedLoop` fails translation: `[JTR-E0201] unresolved field java.lang.Object.ref (0:6:50)`, CLI exit code `1`.
  - `spikes/diff_corpus.ps1`: **differential(stdout): pass=117 fail=4** (script updated this session to also require matching exit codes; build/start failures are FAILs). Failures: `EXITFAIL Basic26`, `Basic27`, `Basic28` (stdout matches but `java-exit=1` vs `rust-exit=101` — Java throws an uncaught `IllegalStateException`, the Rust translation panics), and `UnboundedLoop (build)` (generated Rust does not compile: `error[E0308]: mismatched types`, `error[E0609]: no field ref_ on type Rc<dyn Any>`, a consequence of the JTR-E0201 translation error).
  - `spikes/check_advanced.ps1`: **diagnostic=15 silent-pass=0** — all 15 advanced cases produce diagnostics as expected (negative tests).
  - `spikes/run_fidelity.ps1`: **pass=5 fail=0** — `Identity`, `InitOrder`, `NumericFidelity`, `SwitchYield`, `TryCrossing` all match Java stdout **and** exit code (script updated this session). `TryCrossing.java` now passes at runtime, so the try-crossing lowering is verified end-to-end (previously "unverified at runtime").
  - `spikes/run_examples.ps1`: **pass=4 fail=0** — `Collections`, `FlowControl`, `Hello`, `Shapes` match Java stdout **and** exit code (script updated this session).
  - **Exit-code check proof (temporary fixture, removed afterwards)**: a temporary `tests/basic/ZZTmpExit.java` (prints `same-output-line`, `System.exit(7)`) plus a hand-written Rust project `spikes/corpus-out/ZZTmpExit` (prints the same line, `std::process::exit(3)`) were run through the updated `diff_corpus.ps1`: it reported `EXITFAIL ZZTmpExit java-exit=7 rust-exit=3` with identical stdout, proving the new check catches same-output/different-exit-code cases. The fixture was then deleted; the counts above are from the clean re-run.
  - `spikes/check_determinism.ps1`: **DETERMINISM: FAIL** — but this is a **script defect**, not nondeterminism: the script requires `Directory.FullName` equality between `det1`/`det2` files, which can never match. A manual relative-path comparison shows 7 files in each tree, byte-identical except `java-to-rust-report.json`, whose `emitted_files` list embeds the output directory path (`det1` vs `det2`). The generated sources themselves are deterministic.
  - `spikes/check_maven.bat`: **cannot run correctly** — (a) the `.bat` has LF (Unix) instead of CRLF line endings, so `cmd.exe` misparses it; (b) both Java sources under `spikes/maven_multi` are UTF-16 LE while the CLI reads UTF-8 only → `cannot read ... Module1Main.java: stream did not contain valid UTF-8`, exit code `3`, no output produced; (c) `module2` has `module.xml` instead of `pom.xml`; (d) the bat's `find /c "/"` line resolves to GNU `find` (`D:\Git\usr\bin` precedes `C:\Windows\System32` in PATH) and recursively lists the entire C: drive, hanging the suite. The bat has no pass/fail assertions in any case — it only runs the CLI and prints listings.
- **Exit-code comparison classification (after this session's script updates)**: `diff_corpus.ps1`, `run_fidelity.ps1`, and `run_examples.ps1` now require **matching stdout AND matching numeric exit codes**; a build or start failure is a FAIL (`BUILDFAIL`/`FID-BUILDFAIL`/`EX-BUILDFAIL`, `STARTFAIL`/`FID-STARTFAIL`/`EX-STARTFAIL`). `run_corpus.ps1` and `check_advanced.ps1` still check only the CLI's own exit code (step success / diagnosis presence). `check_determinism.ps1` compares two CLI output trees byte-for-byte. `check_maven.bat` has no assertions. This now matches the exit-code semantics that HEAD `34d6b7f` added to `verifier::differential_one`.
- **Build warnings (`cargo build --workspace`)**: unused workspace fields (`Cargo.toml` `version`/`license`); unused dependencies (`cli` → `serde`, `verifier` → `rust_codegen`, `compatibility` → `java_ir`); unused variables/imports/mutability (`java_parser`, `semantic`, `java_ir`, `rust_codegen`); non-snake-case `JOptionVoid` (`semantic`); dead-code/unused warnings in `translator`.

### Recorded on disk from prior runs (not re-executed in this session)
- `docs/development/gate-1-exit-package.md` and `spikes/` logs record:
  - `spikes/diff_corpus.log`: `differential(stdout): pass=120 fail=0` (predates `UnboundedLoop.java` and the exit-code check; the current corpus has 121 cases and the updated suite on `34d6b7f` gives `pass=117 fail=4`)
  - `spikes/adv_out.txt`: `advanced: diagnostic=15 silent-pass=0` (reproduced this session)
  - `spikes/examples_out.txt`: `examples: pass=4 fail=0` (reproduced this session)
  - Untracked leftover `spikes/diffo.txt` also reads `pass=120 fail=0` (stale copy, same caveat)

## 3. Known Gaps & Issues

1. **`UnboundedLoop` (AC-V1-14 leak case) fails at HEAD `34d6b7f`**: translation fails with `[JTR-E0201] unresolved field java.lang.Object.ref`, and its generated project does not compile (`E0308`, `E0609`). It is the only failing case in `run_corpus.ps1`/`diff_corpus.ps1` and is not covered by the frozen corpus manifest.
2. **Uncaught-exception exit codes diverge (`Basic26`/`Basic27`/`Basic28`)**: these switch-expression cases take a `default -> throw` branch — Java exits `1` (uncaught `IllegalStateException` on stderr) while the Rust translation panics (exit `101` on stderr). Stdout matches (empty), but the new exit-code check in `diff_corpus.ps1` fails them (`EXITFAIL ... java-exit=1 rust-exit=101`). Aligning throw/panic exit codes needs a translator change (not made in this session).
3. **`spikes/check_determinism.ps1` is broken**: its file matching can never succeed (requires identical `Directory.FullName` across `det1`/`det2`); it also byte-compares `java-to-rust-report.json`, which embeds the output dir path. Generated sources are in fact deterministic.
4. **`spikes/check_maven.bat` cannot run**: LF line endings, UTF-16 Java sources in `spikes/maven_multi`, `module2/module.xml` misnamed (should be `pom.xml`), and a `find /c "/"` line that hits GNU `find` and recurses over the C: drive. It has no pass/fail logic regardless.
5. **Missing unit test coverage in core pipeline crates**: `cli`, `java_ir`, `semantic`, and `translator` currently have **0** unit tests in `cargo test --workspace`.
6. **Documented & code-level runtime/subset limitations**:
   - Reference cycles in `Rc`/`RefCell` objects leak (`tests/collections/UnboundedLoop.java`, AC-V1-14) — see gap 1: the case currently fails translation before it can exercise the leak.
   - `java_compat::substring_utf16` panics if a substring boundary splits a UTF-16 surrogate pair (`crates/compatibility/java_compat/src/lib.rs`).
   - `docs/development/gate-1-exit-package.md` still mentions `JTR-E0503` for try-crossing `return`/`break`/`continue`, whereas `crates/translator/src/lib.rs` no longer emits `JTR-E0503` and implements try-crossing lowering — now runtime-verified via `run_fidelity.ps1` (`TryCrossing` passes).
7. **Code graph / indexing notes (`codebase-memory`)**: `52` files have unresolved call edges (mostly Rust stdlib/trait methods and generated/leftover output trees). `spikes/` scripts and leftover output directories (`det1/`, `det2/`, `identity_out/`, `trycrossing_out/`, `unbounded_out/`, `binary_out/`, `translated-output/`) are now indexed because `.gitignore` no longer ignores all of `spikes/`; the UTF-16 files under `spikes/maven_multi` are partial/unusable in the index.
8. **Test runtime dependency**: the `verifier` differential tests shell out to `javac`, `java`, and `rustc`. `javac`/`java` (JDK) must be installed on PATH, and `rustc` must be available to build dummy comparison binaries. In this environment JDK 25 (Eclipse Adoptium) is on PATH.

## 4. Next Steps

1. **Fix `UnboundedLoop` translation** (`JTR-E0201` unresolved field `java.lang.Object.ref`) so the AC-V1-14 leak case translates, builds, and its differential can run; consider adding it to the corpus manifest.
2. **Fix `spikes/check_determinism.ps1`**: match files by relative path and exclude/normalize `java-to-rust-report.json` (its `emitted_files` embed the output dir).
3. **Fix `spikes/check_maven.bat`**: convert to CRLF, convert `spikes/maven_multi` sources to UTF-8, rename `module2/module.xml` → `pom.xml`, and avoid the GNU `find` PATH hijack; add real pass/fail assertions.
4. **Align uncaught-exception exit codes** (`Basic26`/`Basic27`/`Basic28`): Java exits `1` on an uncaught exception, Rust panics exit `101`; the translator would need to lower `throw` to a matching exit path instead of panicking.
5. **Add unit tests** to `semantic`, `java_ir`, `translator`, and `cli`.
6. **Clean up build warnings** (unused workspace fields, unused dependencies `cli` → `serde`, `verifier` → `rust_codegen`, `compatibility` → `java_ir`, and dead-code/unused warnings across `java_parser`, `semantic`, `java_ir`, `translator`, `rust_codegen`).
7. **Review working tree changes** (untracked `spikes/` leftovers, `translated-output/`, and this `docs/STATUS.md`) before committing.
