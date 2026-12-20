# Java.TO.Rust — v1/v2 Readiness Assessment (Audits 4–5)

Evidence base: Gate 0 docs as cited in `independent-architecture-audit.md`.
Thresholds marked † carry over from Gate 0 as *proposed* values requiring
Gate 1 ratification (acceptance doc preamble) — audit does not ratify them.

## 1. Per-criterion audit of AC-V1-1…10 (`acceptance-criteria.md` §2)

| ID | Measurable? | Testable? | Audit verdict |
|---|---|---|---|
| AC-V1-1 zero-diagnostic corpus % | Denominator unfrozen; no min. corpus size or per-feature weighting → gameable by trivial cases | Yes (diagnostic codes) once corpus frozen | **High risk.** Add: minimum cases per catalog feature (≥1 is acceptance §1's own rule — enforce counting), report feature-coverage matrix alongside case %, warnings excluded from "zero" definition must be stated |
| AC-V1-2 differential ≥98%† | Denominator "with oracle available" is environment-dependent; normalization escape hatch permits post-hoc reclassification | Yes with sandbox (Gate 7) | **High risk.** Normalization pre-registered per case in corpus manifest *before* runs; normalized cases counted separately, never silently dropped. Oracle-absent runs report SKIP distinctly (diagnostics §4 already defines SKIP — AC should cite it) |
| AC-V1-3 `cargo check` 100% | Yes | Yes | **Medium.** Weaker than Gate report §2.4 prose (`cargo build`). Decide: `check` for library modules is defensible; binary targets need `build` (link errors). X-07 |
| AC-V1-4 unsupported honesty 100% | Denominator = cases in `tests/advanced`; coverage of *all* excluded grammar unproven | Yes per case (exact code match must be specified: exact `JTR-E####` vs any error) | **Medium.** Add AST node-kind inventory audit: every parsed node kind ⇒ translated or diagnosed (measurable, catches "happens to work" paths, pipeline §3) |
| AC-V1-5 exit codes 100% | Yes | Yes (CLI tests) | Sound. Depends on `cli` composition only — deliverable early (Gate 2) |
| AC-V1-6 IR goldens "0 unexplained diffs" | "Unexplained" subjective | Yes mechanically (diff) | **Low-Med.** Operationalize: golden change requires linked change record (commit/decision id); CI checks presence, not prose quality |
| AC-V1-7 numeric fidelity 100% | Suite undefined ("spot-suite") | Yes via differential | **Medium.** Enumerate edge list in testing strategy: MIN/-1, shift masking ≥width, float→int NaN/saturation, char arithmetic, promotion in compound assignment. No results claimed |
| AC-V1-8 panic-free fuzz, 0 panics | Iteration count "agreed" but not agreed anywhere yet | Yes | **Medium.** Fix iteration budget + timeout/memory criteria at Gate 1; "crash" must include hangs/OOM, not only panics |
| AC-V1-9 examples byte-identical | Yes | Yes | Sound, small denominator. Pin `prettyplease`/`syn` versions in workspace lockfile so formatting is a function of translator version only |
| AC-V1-10 security corpus 100% | Denominator = security corpus (undefined list); "audit checklist" unverifiable as stated | Partially (path/oversize/hostile-manifest cases testable; symlink cases platform-sensitive) | **Medium.** Enumerate security case list at Gate 1 (incl. cap *values* — none exist in Gate 0 specs), replace checklist prose with executable negative tests + code-structure assertion (no execution APIs outside `verifier`) |

**Missing criteria [High]:** deterministic re-run byte-identity (promised
pipeline §5, no AC); initialization-order suite; identity/aliasing suite;
Tier-1 method-inventory coverage (compat §3 lists packages, not methods —
F-HIGH-05/R-05); Maven multi-module generation case; declared
leak-divergence limitation case (memory review §3). **Dependencies:** AC-2/7
need Gate 7 harness but corpus seeds at Gate 1 — realistic if harness lands
Gate 7 with L1 from Gate 6 (roadmap §1 sequence is coherent); AC-1's
collections ≥90%† is the schedule-risk criterion (see §2).

## 2. Realistic v1 boundary (recommended tightening)

**Include (v1.0):** packages/imports; top-level + static-nested classes;
interfaces incl. default methods; single inheritance + `super`; abstract/
final/sealed basics; enums; generics with bounds (wildcards `extends`
only; `super` wildcard → diagnostic until OD resolved — currently
half-specified, types §4.8); full operators/precedence/promotion; switch
arrow + colon-fallthrough lowering; try/catch/finally/multi-catch/
try-with-resources; flag-gated `assert`; casts/`instanceof` incl. pattern
variable (typed binding node per IR gap doc); Tier-1 *method-level
inventory* (crisp list frozen Gate 1 — package prose is not a boundary);
Maven single+multi-module; directory-scan mode.
**Exclude with diagnostics (state explicitly):** lambdas/method refs,
streams, records, anonymous & non-static inner classes, pattern switch,
annotations beyond whitelist, JPMS beyond exports-approx, concurrency,
reflection, serialization, JNI, finalizers, binary-jar dependencies,
Gradle beyond static-declarative subset, test-source translation
(v1.1 candidate per compat §7).
This boundary is *narrower and more honest* than acceptance §1's prose in
three places (generics wildcards, inner classes, Tier-1 methods) and is
the audit's recommended v1.0 release claim.

## 3. AC-V2 criteria (acceptance §3) — readiness notes

AC-V2-1 inherits F-HIGH-06 denominator fixes. AC-V2-2 "≤5% hand edits"
budget† needs a definition of "declaration needing hand edit" (any
diagnostic? any manual Rust change to reach `cargo build`?) — define at
v2 Gate 1-equivalent. AC-V2-3 Gradle accuracy % needs the agreed corpus
named. AC-V2-4 deterministic thread interleavings are research-grade —
treat as phase-exit research spike, not a date commitment. AC-V2-6
performance envelope cannot be ratified until benchmarks exist (see
`benchmarking-specification.md`). AC-V2-7 sound.

## 4. AUDIT 5 — v2 scalability, decision timing

**Finalize early (v0.00-R / v0.01, cheap now, expensive later):**
foundation-crate split & DAG (F-CRIT-01); IR schema foundations —
signature ids, erasure, type-params/bounds, statement set, initializer
order, modifiers, enum constants, permits, outer refs, annotations,
reference-slot flags, type-ids, unsupported-node policy (F-CRIT-02);
span units + NodeId stability policy; package→crate/module mapping for
split packages; compat-table *schema* (versioned data format);
`java_compat` as testable workspace crate; subset-catalog-as-data.

**Defer safely:** Gradle execution semantics (OD-06; static model must
stay extensible — store raw manifest facts, don't bake derived-only
comments); tracing-GC algorithm; incremental/parallel execution engines
(but keep symbol tables index-based, compat §8 direction is right);
IDE/LSP publishing (spans suffice as foundation); plugin API for
third-party API mappings (table format is the prerequisite, API later);
reflection beyond `.class` node; new Java versions (grammar pin +
extension nodes give the seam).

**Scaling watch-items:** whole-program semantic analysis is the stated
bottleneck (compat §8) — "Arc/index structures" alone don't enable
parallel file analysis; dependency-graph-aware invalidation is the real
design (v2.2). Memory: AST + resolved AST + IR + Rust-IR retention peaks
— benchmark spec must measure per-stage peak RSS on scaling suites
before v2 promises are made. Multiple source modules: Maven reactor →
workspace mapping is specified; circular module dependencies and split
packages are not — both occur in real classpath projects; handle by
diagnostic + mapping policy, freeze the policy early, improve later.

## 5. Verdict

**v1.00: feasible** after Gate 0-R corrections and the tightened boundary
above; the schedule-risk items are collections/Tier-1 depth and generics
soundness, not the pipeline shape. **v2.00: scalable without redesign**
iff the early-finalize list is adopted; the two decisions that would
force redesign if taken lazily are the memory model (R-01) and IR schema
foundations (R-03). Minecraft: private long-term validation only —
excluded from every criterion and gate above, consistent with release
objectives; it may inform corpus selection privately but never gates
v0.01–v0.09, v1.00, or v2.00.

**Gate 0-R disposition (appended):** §2 tightened boundary adopted in
`acceptance-criteria.md` §1 (feature IDs L-01…S-08, exclusions incl.
non-static inner/anonymous/`? super`, Tier-1 inventory §1.3); §1 repairs
adopted (frozen minimums §1.4, pre-registered normalization AC-V1-2,
G0R-D1 check+build AC-V1-3, caps in diagnostics §6, new AC-V1-11…14);
§4 early-finalize list adopted (foundation crate, IR foundations, slot/
type-id flags, split-package policy still to freeze at Gate 1 — noted
open in revision report). Original assessment above preserved.
