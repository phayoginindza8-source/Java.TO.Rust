# Java.TO.Rust — Diagnostics, Verification, and Security (Tasks 12–14)

## 1. Diagnostics model (Task 12)

```text
Diagnostic { code: "JTR-E####" | "JTR-W####" | "JTR-I####",
             severity: error|warning|info, span?, message,
             related: [spans], feature?: subset-catalog id }
```

Code ranges (owned here, allocated by stage owners):

| Range | Owner | Examples |
|---|---|---|
| E0100s | `java_parser` | malformed syntax, encoding errors |
| E0200s | `semantic` | unresolved symbol, type mismatch, ambiguous overload, definite-assignment, **concurrency/reflection/records/non-static-inner/anonymous constructs (X-06)** |
| E0300s | `java_ir` lower | construct cannot lower within subset (incomplete-module flag) |
| E0400s | `compatibility` | unsupported library API/dependency, unmappable manifest item |
| E0500s | `translator/codegen` | unsupported construct under chosen policy (OD-02/04) |
| E0600s | `verifier` | generated project fails cargo check; differential mismatch |
| W#### | any | warnings: raw type, fall-through switch, return-in-finally, naming sanitization |

Rules: codes are stable once published (never repurposed); messages name
the Java construct and the subset catalog entry; every error diagnostic
makes `cli` exit non-zero, warnings do not (unless `--strict`).

## 2. Error recovery

- Parse: tree-sitter error nodes (or sync-point recovery in fallback
  parser) → partial AST; file excluded from later stages; other files
  proceed. Cap on diagnostics per file (default 50) to avoid cascades.
- Semantic: error-type propagation — a failed resolution yields a poison
  type that suppresses downstream noise but still blocks lowering for
  affected declarations. No speculative "guess the intended type".
- Translation (Gate 0-R, X-02/X-03): lowering is per-module. Incomplete
  modules (error sentinel present, diagnostics attached) are **never
  emitted**; complete modules in the same project still emit, with
  exclusions listed in the report. `--strict` promotes any error to
  whole-translation failure (no output). Stubs that fail compilation are
  forbidden in all modes. `translator` refuses incomplete modules with
  `JTR-E0500s` — the sentinel lifecycle is defined in IR doc §4 rule 7.

## 3. Unsupported-feature reporting

Machine-readable `java-to-rust-report.json` (pipeline doc §4): per-feature
counts, per-file lists with spans, compat rows consulted, sanitization
name mappings, manifest items ignored. Human console summary mirrors it.
This report is the input to subset-expansion prioritization: v1.x features
are chosen by report frequency in real corpora, not by enthusiasm.

## 4. Differential testing design (Task 13)

```text
for each corpus case:
  javac/java (oracle, if toolchain present) ── run ──► stdout/stderr/exit/artifacts
  java-to-rust ──► cargo build ── run same inputs ──► same channels
  compare with per-case normalization rules → PASS / FAIL(diff) / SKIP(no oracle)
```

- Oracle execution is opt-in (`--verify-differential`) and sandboxed
  (§6): the *Java program itself* is untrusted code execution.
- Inputs: stdin fixtures + argv per case; working directory is a fresh
  temp dir per run (side-effect files compared after).
- Normalization/exclusion catalog (**Gate 0-R: pre-registered per case in
  its corpus manifest before first run; post-hoc reclassification of a
  failure as "normalization" is prohibited** — audit F-HIGH-06):
  HashMap-order-sensitive output, unseeded `Random`, wall-clock, identity
  hash codes, absolute paths, stack-trace formats, platform line endings.
  A case that needs normalization says why in its manifest. Registry
  reviewed at Gate 7 exit; normalized share >10% of non-SKIP cases blocks
  clean AC-V1-2 pass without waiver (acceptance AC-V1-2, Gate 0-R2).
- Scale tiers: `tests/basic` (language), `tests/classes` (OO/generics),
  `tests/collections` (Tier-1 stdlib), `tests/advanced` (v2 features,
  expected-diagnostic cases). Plus `examples/` golden pairs.
- Golden Rust snapshots: expected generated trees for `examples/` cases,
  diffed in CI (formatting pinned by `prettyplease` version).

## 5. Verification levels

| Level | Check | cost | Gate |
|---|---|---|---|
| L0 | IR golden snapshots | ms | every commit |
| L1 | `cargo check` (all zero-diagnostic modules) + `cargo build` (binary targets) — G0R-D1, X-07 | s–min | CI |
| L2 | build + run differential (seeded corpus) | min | CI nightly / release |
| L3 | large/real-world project smoke (external corpora, licensed) | h | per release |

`verifier` reports L1/L2 with the same diagnostic codes (E0600s); a
generated project that fails `cargo check` is a translator bug by
definition (acceptance criteria AC-V1-3).

## 6. Security boundaries (Task 14)

Threat model: input Java project (sources, manifests, jars, weird filenames)
is fully adversarial; generated Rust is semi-trusted (our output, but must
still be compiled sandboxed because a translator bug could emit hostile
build scripts — build.rs is *never* generated in v1).

| Boundary | Rule |
|---|---|
| Parsing | text-only; size/node/depth caps; no entity-expansion in XML; `javac`-style unicode-escape handling bounded; no execution of annotations/processors |
| Manifests | parsed, never executed; Maven/Gradle lifecycle & plugins ignored; dynamic Gradle ⇒ diagnostic |
| Paths | confined to project root; `..`/absolute/symlink escapes rejected (ZipSlip class); output dir must not overlap input |
| Execution | only `verifier`, only opt-in (`--verify`), subprocess with timeout + memory caps, temp working copies, no network namespace assumption documented; Java oracle runs with `-cp` restricted to case dir |
| Dependencies | translator fetches nothing; generated project depends only on path-local `java_compat`; no `build.rs` emission; pinned `Cargo.lock` emitted |
| Output | generated `.rs` contains no `unsafe` (v1); file writes confined to output dir; overwrite requires explicit flag |
| Secrets | env vars read only for toolchain discovery in `verifier`; nothing from input project is interpolated into shell commands (argv arrays only, no shell) |

**Frozen default caps (Gate 0-R; overridable only via explicit CLI flags,
never silently):** per-file size 8 MiB; per-file AST nodes 2,000,000;
structural nesting depth 512; diagnostics per file 50 (further errors
collapsed into one `JTR-E0100s` summary); project files 20,000; total
input size 512 MiB. Breach ⇒ diagnostic (AC-V1-10 tests cap boundaries).
Override flags are recorded in `java-to-rust-report.json`.

Residual risks accepted & documented: parser-differential bugs (malformed
Java accepted that `javac` rejects) — mitigated by corpus fuzzing in L2/L3
with random mutations of valid sources; resource-exhaustion via huge
*valid* projects — mitigated by caps + explicit size args.

## 7. Exit codes (cli-owned)

`0` success · `1` errors emitted (diagnostics) · `2` unsupported features
in `--strict` · `3` internal error · `4` verification failed. CI gates use
these, not output scraping.
