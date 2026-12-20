# Java.TO.Rust — v1.0 Implementation Roadmap (Phase 1 Audit Output)

Status: PHASE 1 AUDIT COMPLETE. No source code modified. Gate 1
implementation remains unauthorized pending owner decisions (§5).

## 1. Audit method & verified current state
Inspected entire non-`.swarm` tree (`.swarm` = live harness state,
excluded per prospective baseline). Verified hashes re-checked against
baseline/closure records (proposal `3AC2B79F…`, R3 review `EA0FFDEC…`,
IR `BE934C3E…`, acceptance `09A66902…`, closure pkg `21F708FF…`,
Cargo empty `E3B0C442…` — all match). Gate 0 formally accepted with
documented conditions (closure §9 recorded).

**Current state (verified):**
- **48 relevant files**: 46 docs/*.md (21 architecture + 7 specifications
  + 18 development) + root `Cargo.toml`/`README.md` (both 0 bytes).
- **Implementation: zero files.** All 8 crate dirs, 4 test dirs, 2 example
  dirs are empty. No workspace manifest, no lockfile, no `src/`,
  no `java_compat`, no corpus cases, no harness, no CI. Not a git repo.
- **Documentation: complete Gate 0 set** (architecture, specs, ops
  plans, audit/review history) — accepted, internally consistent per
  four independent reviews; no contradictions found in this audit
  beyond the two cosmetic items in §3.
- **Tests/dependencies:** none exist; nothing has been executed.

## 2. Crate-by-crate implementation gaps
| Crate | Spec source | Current | Missing |
|---|---|---|---|
| `jtr_model` (foundation; created Gate 0-R, no dir yet) | matrix §1 | — | dir + types (Span/Diagnostic/BuildModel/catalog schemas/ProjectContext/caps) |
| `cli` | matrix; pipeline | empty dir | args, discovery, orchestration, exit codes |
| `java_parser` | IR doc §1–3 | empty dir | engine (OD-01), CST→AST adapter, caps/recovery |
| `semantic` | matrix; types §§4–8 | empty dir | resolution, overloads, subset typing, catch scopes, subset enforcement |
| `java_ir` | IR doc §4 rules 1–10 | empty dir | schema impl, lowering, desugaring, goldens (OD-12 format, OD-04/08 inputs) |
| `compatibility` | compat doc | empty dir | mapping tables (Tier-1 inventory), manifest parsing, catalog contents |
| `translator` | types §§4–8 | empty dir | Rust-IR, OD-02 policy, dispatch tables, Result threading (OD-04/10) |
| `rust_codegen` | pipeline §6 | empty dir | syn emission, Cargo generation, java_compat vendoring |
| `verifier` | diagnostics §§4–5 | empty dir | cargo check/build runner, differential harness, sandbox |
| `java_compat` (generated-project crate) | compat §2 (as revised) | — | real workspace crate + vendoring manifest (Gate 2) |

## 3. Defects/inconsistencies found (none blocking)
1. Roadmap Gate 1 row still says "subset catalog v1.0 frozen" at
   Gate 1; planning package clarifies frozen at Gate 0-R (Gate 1 adds
   cases only). Cosmetic; fix opportunistically at Gate 2 docs pass.
2. Gate report §10 historical wording ("Gate 0-R closes OD-05/07")
   is accurate but predates later decisions — history, leave as is.
No architectural contradictions, missing specs, or scope gaps found:
spec set covers parsing→IR→translation→codegen→compat→verification→
diagnostics→security→acceptance→ops (bug/benchmark/testing plans).

## 4. v1.0 scope (accepted, unchanged)
Frozen catalog L-01…L-11 + S-01…S-08 (Tier-1 method inventory §1.3),
excluded list with mandatory diagnostics (lambdas/streams/records/
anonymous+inner/pattern-switch/concurrency/reflection/serialization/
JNI/finalizers/JPMS-services/binary jars), Maven multi-module +
directory-scan, Gradle static-only, single-threaded, offline builds
via vendored `java_compat`. Acceptance AC-V1-1…14 as frozen.

## 5. Owner decisions blocking implementation (DECISIONS REGISTER)
All 10 Gate 1 decisions PENDING (register: `GATE-1_OWNER_DECISION_REGISTER.md`):
DEC-01 OD-02 envelope/disqualifiers · DEC-02 corpus schema ·
DEC-03 freeze sign-off authority · DEC-04 benchmark protocol ·
DEC-05 split-package A/B · DEC-06 OD-06 scope · DEC-07 OD-09 overflow ·
DEC-08 Git init · DEC-09 spike location · DEC-10 amendment execution.
**Blocking before first spike runs:** DEC-01, DEC-02/03 (corpus freeze
precedes OD-02 cases), DEC-04 (before OD-01 measurement), DEC-09.
**Blocking before Gate 1 exit:** DEC-05/06/07 (records), DEC-10 (for
planning-package amendments). DEC-08 blocks nothing technically but
should precede implementation for provenance. Future DEC-F1…F6
(OD-04 Gate 5, OD-08 Gate 5, OD-10 Gate 6, OD-12 Gate 2, MSRV v0.01,
enum ordinal Gate 5) do not block Gate 1 start.

## 6. Implementation waves (post-authorization)
- **W0 Entry:** owner decisions DEC-01…10 recorded; baseline refresh
  (before-manifest); Git init if DEC-08(a); spike location set up.
  Exit: ratification records hashed; empty-project skeleton plan approved.
- **W1 Spikes & corpus (Gate 1):** OD-01 parser spike (measurement
  record per DEC-04), OD-02 dual prototypes (A1 vs Rc; rubric DEC-01),
  OD-03 string prototype; corpus built to §1.4 minimums + frozen
  (DEC-02/03). Exit: OD-01/02/03 decided on evidence; frozen manifest hash.
- **W2 Skeleton (Gate 2):** workspace + all crates compile empty;
  diagnostics/exit codes; `java_compat` stub crate; goldens harness.
  Exit: empty project → valid Cargo skeleton passing `cargo check`.
- **W3 Parser+AST (Gate 3):** full subset syntax, recovery, caps,
  AST goldens, node-kind inventory audit. Exit: parse corpus 100%.
- **W4 Semantic (Gate 4):** resolution/overloads/subset typing/
  definite assignment/catch scopes/subset enforcement (split-package
  DEC-05 record applied here). Exit: semantic diagnostic corpus green.
- **W5 IR (Gate 5):** lowering + desugaring complete; schema v1.0
  frozen (OD-04 shape, OD-08 storage, enum ordinal DEC-F1/F2/F6).
  Exit: IR goldens basic+classes; AC-V1-12 representation cases specified.
- **W6 Translator+codegen+compat (Gate 6):** OD-02 policy, dispatch
  tables, Result threading (OD-10 rows), syn codegen, Cargo/Maven
  generation, Tier-1 `java_compat`. Exit: AC-V1-1/3/9 measurable.
- **W7 Verifier (Gate 7):** L1 check+build, L2 differential harness
  (sandboxed, opt-in), normalization registry ≤10% rule (AC-V1-2).
  Exit: AC-V1-2/7/12 execution evidence (incl. C1 + finally cases).
- **W8 Hardening → v1.0 RC (Gate 8/v0.09):** collections/generics/sealed
  completion, security corpus (AC-V1-10), fuzz budgets (AC-V1-8),
  determinism (AC-V1-11), performance baselines, docs; full AC-V1
  evaluation with waivers only per acceptance §4. Then Phase 5 package,
  then Phase 6 external reviews (separate assignments; no self-approval).

## 7. Principal risks
OD-02 late-swap (R-01, mitigated W1 dual prototype); parser adapter
churn (OD-01); generics soundness/bridges (R-08); Tier-1 inventory
depth vs corpus minimums (R-05 now Low documentary / Gate 6 delivery);
yield-through-finally lowering (corpus-gated W5/W7); exception hybrid
complexity (R-12 Low-Medium). All carried from Gate 0 registers —
no new risks identified in this audit.

*Phase 1 complete. Awaiting owner decisions (§5). No source modified.*
