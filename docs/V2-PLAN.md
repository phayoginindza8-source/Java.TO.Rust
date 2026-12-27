# Java.TO.Rust — V2 Plan (DRAFT)

Status: **DRAFT for owner review. Nothing here is committed.**
v1 is the beta (functional build, frozen subset — `docs/specifications/acceptance-criteria.md` §1–§2, AC-V1-1…14).
v2 is the finished product (expanded subset + large-project + Gradle + concurrency — §3, AC-V2-1…7).

Sources consolidated here:

- `docs/specifications/acceptance-criteria.md` §1 (v1 catalog + exclusions), §1.3 (Tier-1 inventory), §3 (AC-V2-1…7)
- `docs/development/roadmap-and-unresolved-decisions.md` §2 (phases v2.1–v2.4), §3 (OD-06)
- `docs/development/v1-v2-readiness-assessment.md` §3–§4 (v2 readiness notes, early-finalize list)
- `docs/specifications/compatibility-and-build-systems.md` (Gradle static-only in v1; fidelity in v2)
- `docs/specifications/memory-model-feasibility-review.md` (v1 model B `Rc<RefCell>`; A2 tracing GC / D `Arc` are v2 tracks)
- `docs/STATUS.md` §3 (known gaps at current HEAD)

## How to read this plan

- **[DECIDED]** — recorded in an accepted spec/roadmap/acceptance doc. Cited per item.
- **[PROPOSED — undecided]** — drafted here; the owner has not decided. Every such item
  (scope choice, threshold `†`, definition, mechanism) is explicitly marked. Do not
  treat a PROPOSED item as a commitment until the marker is removed by a recorded decision.
- Thresholds marked `†` carry over from acceptance §3 as *proposed* values requiring
  ratification at v2 gates (acceptance preamble). They are reproduced, not ratified, here.

## 1. What already exists (summary of the current v2 sketch)

There is no standalone v2 plan today; the sketch is spread over three places:

1. **Acceptance §3 — AC-V2-1…7** [DECIDED as criteria, thresholds `†` PROPOSED]:
   AC-V2-1 subset expanded (Tier-2 stdlib + lambdas/streams subset + records + pattern
   features, 100% of the v2 catalog with the same honesty rule); AC-V2-2 large projects
   (≥3 real multi-module projects, L1 100%, manual-intervention report, budget `†` e.g. ≤5%
   hand edits); AC-V2-3 Gradle fidelity + sandboxed resolution (OD-06), ≥95% `†` accuracy;
   AC-V2-4 concurrency subset (`synchronized`→monitor, concurrent collections, deterministic
   thread differentials); AC-V2-5 differential ≥99% `†` incl. advanced tier; AC-V2-6
   performance envelope `†`; AC-V2-7 security re-audit, 0 criticals.
2. **Roadmap §2 — phases** [DECIDED]: v2.1 Breadth (Tier-2 stdlib, lambdas/streams subset,
   records, fuller patterns, test-source translation); v2.2 Scale (Gradle OD-06,
   incremental/parallel analysis, large-project L3 corpus, JPMS); v2.3 Concurrency;
   v2.4 Verification (normalization-free differentials, benchmark envelope, security re-audit).
3. **Readiness §3–§4 notes** [DECIDED as guidance]: AC-V2-2's "hand edit" needs a definition;
   AC-V2-3 needs a named corpus; AC-V2-4 deterministic interleavings are research-grade
   (spike, not a date); AC-V2-6 cannot be ratified before benchmarks exist.

**Permanent non-goals** [DECIDED, roadmap §2] — remain diagnosed in v2, not silently accepted:
JNI/native interop fidelity, Java serialization wire-compatibility, AWT/Swing,
classloader semantics. (Plus, unless a v2 catalog entry says otherwise, the v1 exclusion
honesty rule itself carries over: anything unsupported must diagnose, never silently pass.)

## 2. What v1 cannot do yet (baseline for v2)

From acceptance §1/§1.3 exclusions and `docs/STATUS.md` §3 at current HEAD:

**Language / stdlib (diagnosed in v1, exact codes pinned by `tests/advanced`):**
lambdas & method references; streams; records; anonymous classes; non-static inner classes;
pattern switch (full); annotations beyond whitelist; `? super` wildcards; concurrency /
monitors / `Thread`; reflection (incl. `getClass()` semantics; `.class` diagnosed);
serialization; JNI/native; finalizers/weak refs; JPMS services / `requires transitive`;
binary-jar dependencies; bodied enum constants. Tier-1 method inventory (§1.3) is a hard
ceiling: unlisted methods — `Collection.toArray` and bulk ops, `List.subList/sort`,
`Map.getOrDefault/putIfAbsent/compute*`, `PrintStream.printf/format`, `Optional.map/flatMap`,
non-`int[]`/`Object[]` `Arrays` overloads — diagnose in v1.

**Builds:** Maven single/multi-module + directory scan only. Gradle is static-declarative
subset extraction in v1 (DEC-06, static-only); full fidelity and any script evaluation are v2.

**Runtime / memory:** single-threaded `Rc<RefCell>` model (OD-02 model B). Reference cycles
leak (`UnboundedLoop`, AC-V1-14 — currently failing translation at HEAD: `JTR-E0201`
unresolved `java.lang.Object.ref`, so the leak case cannot yet exercise the leak);
`substring_utf16` panics on surrogate-split boundaries; remaining Java-exception-as-panic
sites (`parse_int/long/double`, cast downcasts — exit 101 instead of uncaught-exception
exit 1, uncatchable) and the switch `all_simple`/`Throw`-arm codegen gap (STATUS §3.5–3.6)
are known gaps with no corpus trigger yet.

**Verification/ops:** differential is stdout+exit-code for the frozen 120-case corpus +
5 fidelity + 4 examples; `java_ir`/`semantic`/`translator` have 0 unit tests;
`check_determinism.ps1` and `check_maven.bat` cannot run as written (STATUS §3.2–3.3);
fuzz budgets (AC-V1-8: CI ≥10k, release ≥100k), security corpus (AC-V1-10), and
incremental/parallel translation have no v1 evidence beyond the frozen corpus.

## 3. V2 items (each with a checkable "done" test)

### V2-01 — Tier-2 stdlib breadth [DECIDED scope class; exact list PROPOSED]
- **v1 today:** §1.3 Tier-1 inventory only; everything unlisted diagnoses.
- **v2 should support:** Tier-2 stdlib methods (above) promoted from diagnose to translate,
  each with mapping-table entry + differential backing (AC-V2-1).
- **Done when:** a frozen Tier-2 catalog exists and, for every catalogued method,
  `cargo test` (unit/integration) passes a mapped-behavior test **and** ≥1 differential
  corpus case passes stdout+exit-code vs `javac`/`java`; zero catalogued methods lack a test.
- **[PROPOSED — undecided]** the exact Tier-2 method list, and whether bulk/`toArray` ops
  are in v2 or stay diagnosed.

### V2-02 — Lambdas, method references, streams subset [DECIDED class; subset PROPOSED]
- **v1 today:** diagnosed (`tests/advanced` cases pin the codes).
- **v2 should support:** a defined lambdas/streams subset (AC-V2-1, roadmap v2.1).
- **Done when:** `tests/advanced` lambda/stream cases are replaced by positive corpus cases
  (≥3 per feature, mirroring §1's rule), each passing differential stdout+exit-code;
  features outside the ratified subset still produce the exact diagnostic (honesty audit 0 silent).
- **[PROPOSED — undecided]** the subset boundary (which functional interfaces / stream ops;
  parallel streams presumably excluded — needs a decision, not an assumption).

### V2-03 — Records, anonymous/non-static inner classes, full pattern switch, bodied enums [DECIDED class]
- **v1 today:** diagnosed; enums plain-constants-only; pattern matching limited to
  `instanceof` pattern variables.
- **v2 should support:** records, anonymous + non-static inner classes, pattern switch,
  bodied enum constants (AC-V2-1 "pattern features").
- **Done when:** ≥3 positive differential cases per feature (stdout+exit-code) and any
  still-unsupported sub-shape diagnoses with its exact code (AC-V1-4-style audit).
- **[PROPOSED — undecided]** whether each of the four lands in v2.1 or slips; they are
  independent, so each needs its own go/no-go.

### V2-04 — Generics completion incl. `? super` [DECIDED direction; scope PROPOSED]
- **v1 today:** bounds + `? extends` only; `? super` diagnosed (also `AdvSuperWildcard`).
- **v2 should support:** `? super` wildcards and any remaining v1 generics gaps, accurately
  (roadmap v2.1 "fuller" language breadth; AC-V1-1b parity).
- **Done when:** `? super` corpus cases (≥3) pass differential; generated code passes
  `cargo check`/`build` (L1) for 100% of zero-diagnostic modules; remaining diagnosed
  generic shapes are enumerated, not discovered by fuzzing.
- **[PROPOSED — undecided]** the full generics delta list beyond `? super`.

### V2-05 — Gradle fidelity + sandboxed resolution (OD-06) [DECIDED phase; design PROPOSED]
- **v1 today:** static declarative extraction only (DEC-06); dynamic/computed dependencies diagnose.
- **v2 should support:** declarative fidelity plus a security-reviewed sandboxed resolution
  design, implemented per the OD-06 outcome (AC-V2-3, roadmap v2.2).
- **Done when:** on a named, frozen Gradle corpus, dependency-model accuracy ≥95% `†`
  (dependency extracted = dependency Java/Gradle resolves), and the sandbox passes escape
  tests (no network/write outside the sandbox; hostile scripts diagnose, never execute freely).
- **[PROPOSED — undecided]** everything load-bearing: the corpus list, the 95% `†` threshold,
  and whether sandboxed script evaluation is in v2 at all vs. static-only-forever for v2.

### V2-06 — Large real-world multi-module projects [DECIDED criterion; budget PROPOSED]
- **v1 today:** synthetic Maven fixtures only; `check_maven.bat` cannot run (STATUS §3.3).
- **v2 should support:** ≥3 agreed, licensed real-world multi-module projects translated;
  L1 (`cargo check`/`build`) at 100% for zero-diagnostic modules; a published
  manual-intervention report per project (AC-V2-2).
- **Done when:** each project translates once (no per-project patches), builds, and its
  intervention report meets the ratified budget; differential spot-checks pass on the
  projects' runnable entry points.
- **[PROPOSED — undecided]** the project list/licenses, the definition of "declaration
  needing hand edit" (readiness §3 flags this), and the ≤5% `†` budget.

### V2-07 — Scale: incremental/parallel analysis, JPMS, module-graph edge cases [DECIDED phase; design PROPOSED]
- **v1 today:** whole-program single-pass analysis; JPMS exports-approx only; split packages
  and circular module dependencies have no frozen policy (DEC-05 Option A recorded, policy
  still to freeze; readiness §4).
- **v2 should support:** dependency-graph-aware invalidation with incremental and/or parallel
  file analysis (index-based symbol tables already the v1 direction), full JPMS handling
  per roadmap v2.2.
- **Done when:** re-translating after a one-file edit touches only affected modules (byte-
  compared output trees); a ≥ agreed-size project translates within the ratified envelope
  (see V2-11); split-package and cyclic fixtures either translate or diagnose per the
  frozen policy (0 silent mis-mappings).
- **[PROPOSED — undecided]** incremental vs. parallel (or both), the size/envelope numbers,
  and the split-package/cycle policy itself.

### V2-08 — Concurrency subset [DECIDED criterion; model PROPOSED]
- **v1 today:** `synchronized`/`Thread`/monitors diagnosed; single-threaded `Rc` model.
- **v2 should support:** `synchronized`→monitor model + common concurrent collections,
  with deterministic-interleaving thread differential tests (AC-V2-4, roadmap v2.3).
  The `Arc<Mutex<T>>` shape (memory review model D) is the named v2-thread candidate.
- **Done when:** thread differentials pass under the ratified deterministic scheduler
  (same interleavings replayed on Java and Rust, stdout+exit-code match, repeated N times
  with 0 flakes); non-subset concurrency still diagnoses.
- **[PROPOSED — undecided]** the subset catalog, the deterministic-scheduler design
  (readiness §3: research-grade — treat phase exit as a spike, not a date), and whether
  `Rc` or `Arc` backs generated code (affects all of V2-08/V2-09).

### V2-09 — Memory: reclaim cycles [DECIDED problem; mechanism PROPOSED]
- **v1 today:** cycles leak under model B; `UnboundedLoop` (AC-V1-14) is the declared
  divergence and currently doesn't even translate (STATUS §3.1).
- **v2 should support:** bounded/live memory for cyclic object graphs and exception
  cause-cycles — i.e. close the AC-V1-14 divergence instead of publishing it.
- **Done when:** the unbounded-allocation loop case runs to completion with peak RSS
  within the ratified envelope (vs. today's unbounded growth) **and** identity/aliasing/
  `equals`-`hashCode` differentials still pass (AC-V1-12 suite stays green).
- **[PROPOSED — undecided]** the mechanism: A2 arena+tracing GC (memory review: precise
  roots required, "not v1-feasible on current specs" — a root-materializing translator is
  the open design), finalizer-free cycle collection, or documented-leak-forever with a
  ratified bound. This is the single largest v2 design decision.

### V2-10 — Exception fidelity completion [DECIDED problem (v1 gaps); placement PROPOSED]
- **v1 today:** uncaught `throw` fixed (exit 1, JVM line); remaining panic sites
  (`parse_*` `NumberFormatException`, cast `ClassCastException`) exit 101 and are
  uncatchable; switch `all_simple`+`Throw` arm doesn't compile (STATUS §3.5–3.6).
- **v2 should support:** every Java-thrown exception lowers to the `Result`/`uncaught_throw`
  channel (like `div_int`): catchable inside `try`, exit 1 with JVM-style stderr when uncaught.
- **Done when:** one differential case per panic site passes (caught-inside-try matches;
  uncaught matches exit code 1 + first stderr line) and a switch-expression-with-throw-arm
  corpus case compiles and matches differentially. Internal Rust panics (codegen bugs)
  still exit 101, keeping bugs distinguishable.
- **[PROPOSED — undecided]** whether this is v2 scope or should be pulled forward as v1
  hardening before any v2 claim — recommend deciding before freezing v2.1.

### V2-11 — Performance envelope + benchmarks [DECIDED criterion; numbers PROPOSED]
- **v1 today:** spike baselines only (DEC-04 protocol); no ratified envelope (AC-V2-6 `†`).
- **v2 should support:** translation throughput and generated-code runtime within a
  ratified envelope vs. the Java baseline, same machine, recorded (roadmap v2.4).
- **Done when:** the ratified benchmark suite runs end-to-end and every case meets its
  envelope bound (translation s/MLOC and runtime ratio), with per-stage peak RSS recorded
  (readiness §4 watch-item).
- **[PROPOSED — undecided]** the suite, the machine, and every number in the envelope.

### V2-12 — Verification depth (AC-V2-5) [DECIDED criterion; threshold PROPOSED]
- **v1 today:** frozen 120-case corpus differential (stdout+exit-code); advanced tier is
  diagnosis-presence only at Gate 1 level; `java_ir`/`semantic`/`translator` at 0 unit tests.
- **v2 should support:** L2 differential ≥99% `†` over the full corpus **including** the
  advanced tier, with a reviewed, shrinking normalization catalog (AC-V2-5).
- **Done when:** the ratified full-corpus differential (positive + advanced-translated
  subset) reports ≥99% `†` pass with normalized cases counted separately and shrinking
  toward zero; determinism check passes (two runs byte-identical, tooling fixed per
  STATUS §3.2); the three 0-test crates have unit suites covering their public APIs.
- **[PROPOSED — undecided]** the 99% `†` threshold and what "advanced tier differentially"
  means for features that must stay diagnosed (presumably: diagnosis output compared, not
  execution — needs an explicit definition).

### V2-13 — Security re-audit + supply-chain review [DECIDED criterion]
- **v1 today:** AC-V1-10 corpus (caps, path-escape, hostile manifests; reads `.gitignore`-
  excluded scripts aside).
- **v2 should support:** re-audit incl. sandbox-escape tests (feeds V2-05) and a
  dependency-supply-chain review of `java_compat` vendoring + generated `Cargo.toml`s (AC-V2-7).
- **Done when:** re-audit report published with **0 critical findings open**; every v1
  security case (AC-V1-10) still rejected with diagnostics.
- **[PROPOSED — undecided]** audit scope/depth and who audits (independent vs. self) —
  acceptance §4's waiver rule still applies to anything found critical.

### V2-14 — Test-source translation [DECIDED candidate; inclusion PROPOSED]
- **v1 today:** excluded; "separate invocation, v1.1 candidate" (acceptance §1).
- **v2 should support:** translating test sources as a follow-on invocation (roadmap v2.1).
- **Done when:** a fixture project's tests translate and the generated tests run green
  under `cargo test` against the translated library.
- **[PROPOSED — undecided]** whether this is v2.1 scope or deferred past v2.0; needs a
  fixture + assertion-framework decision first.

## 4. Prerequisites before any v2 claim (v1 must be green first)

Per acceptance §4, v2 cannot be claimed while its prerequisites are red without a
published, time-boxed waiver. Concretely, from `docs/STATUS.md` §3:

1. `UnboundedLoop` translates/builds (AC-V1-14) — prerequisite for V2-09.
2. Determinism + Maven spike tooling actually runnable (STATUS §3.2–3.3) — prerequisite
   evidence for V2-06/V2-12.
3. All AC-V1-1…14 green or waived (fuzz budgets AC-V1-8, security corpus AC-V1-10,
   Tier-1 inventory AC-V1-13) — prerequisite for V2-12/V2-13.

## 5. Open decisions index (all PROPOSED above, collected)

| # | Decision needed | Blocks |
|---|---|---|
| D1 | Tier-2 stdlib exact list (V2-01) | v2.1 freeze |
| D2 | Lambdas/streams subset boundary (V2-02) | v2.1 freeze |
| D3 | Records/inner/pattern-switch/bodied-enum sequencing (V2-03) | v2.1 freeze |
| D4 | Gradle corpus + 95% `†` + sandboxed-eval yes/no (V2-05, OD-06) | v2.2 start |
| D5 | Large-project list + "hand edit" definition + ≤5% `†` (V2-06) | v2.2 exit |
| D6 | Incremental vs parallel; split-package/cycle policy (V2-07) | v2.2 design |
| D7 | Concurrency subset + deterministic scheduler + `Rc`/`Arc` (V2-08) | v2.3 spike exit |
| D8 | Cycle-reclamation mechanism (V2-09) — largest open design | v2 memory model |
| D9 | Exception-completion placement: v1 hardening vs v2 (V2-10) | v2.1 freeze |
| D10 | Perf suite + envelope numbers (V2-11); 99% `†` + advanced-tier definition (V2-12) | v2.4 gates |
| D11 | Test-source translation in/out (V2-14) | v2.1 freeze |

*Draft only — no code changed, nothing committed. Markers `[PROPOSED — undecided]`
must be replaced by recorded decisions before any item is claimed as v2 scope.*
