# Java.TO.Rust — Engineering Operations Plan (Audit 6 A, C, F, G)

Release line: **v0.00** architecture/spec · **v0.01–v0.09** development
milestones · **v1.00** functional transpiler · **v2.00** mature system.
Minecraft is a private long-term validation project, never a public
release requirement at any milestone. No dates are committed here;
milestones are evidence-gated, not calendar-gated.

## 1. Milestone plan (v0.00–v0.09 → v1.00 → v2.00)

| Ver | Name | Scope (entry → exit core) | Depends on |
|---|---|---|---|
| v0.00 | Architecture & spec | Gate 0 docs + audit + Gate 0-R/R2 revisions + Gate 0-R3 errata; **exit:** v0.00 formally accepted (independent re-review pass + owner acceptance). Current state: revisions complete through R3, re-review pending — v0.00 not yet accepted, Gate 1 unauthorized | — |
| v0.01 | Foundation & skeleton | `jtr_model` + 8 stage crates per revised DAG; diag/report infra; `cli` on empty projects; `java_compat` as real crate (stub Tier 0); L0 harness | v0.00 formally accepted |
| v0.02 | Parser & AST | Engine per OD-01; subset syntax; caps; node-kind inventory audit | v0.01, OD-01 |
| v0.03 | Semantic analysis | Resolution, overloads, subset typing, definite assignment, catch-coverage; subset catalog enforced | v0.02 |
| v0.04 | IR lowering | IR schema foundations frozen (gap doc); desugaring; goldens | v0.03, OD-12, OD-05/08 inputs |
| v0.05 | Translator & codegen (core) | OD-02/OD-04 policies; dispatch tables; primitives/control/basic classes; `syn` emission; Cargo single-module | v0.04, OD-02/03/04 |
| v0.06 | Compatibility Tier 1 + builds | Method-level Tier-1 inventory; Maven single/multi-module; Gradle static subset; verifier L1 | v0.05, OD-07/10 |
| v0.07 | Differential verification | L2 harness, pre-registered normalization registry, numeric/string/identity suites | v0.06 |
| v0.08 | Hardening | Collections/generics/sealed completion, security corpus, fuzz budgets, determinism AC | v0.07 |
| v0.09 | Release candidate | Full AC-V1 evaluation, waivers published, README/docs, known-limitations report | v0.08 |
| **v1.00** | **Functional Build** | All AC-V1 green or waived per acceptance §4 | v0.09 |
| **v2.00** | **Mature system** | Phases v2.1 breadth → v2.2 scale → v2.3 concurrency → v2.4 verification (roadmap §2), each with own entry/exit | v1.00 |

## 2. Entry/exit criteria (every milestone)

**Entry:** predecessor exitmet; relevant ODs decided or explicitly
carried with spike plan; corpus cases for the milestone's features exist
or are scheduled in-milestone; docs to be touched listed.
**Exit:** (a) its test levels green per `testing-and-quality-strategy.md`
(L0 always; L1 from v0.06; L2 differential subsets from v0.07);
(b) no open Critical/High bugs in milestone components
(`bug-management-specification.md` severities); (c) architecture/spec docs
updated in the *same* milestone (doc rules §5); (d) benchmark baselines
recorded where the milestone changes performance-relevant code;
(e) release-gate checklist signed off in the milestone record.
**Release gates:** v0.09→v1.00 requires the full AC-V1 table evaluated
with published evidence or waivers; v2.00 phase gates analogously
 against AC-V2. A milestone may exit with waivers only if waivers are
machine-readable known-limitations entries (acceptance §4), time-boxed.

## 3. Feature requests (Audit 6C)

IDs `JTR-FEAT-####`. Proposal template: problem, target release line
(v0.0x / v1.0x / v2.x), Java construct/API (catalog id if subset),
semantics risks (which hard mismatch table row), corpus cases proposed,
differential strategy, compatibility-tier impact, conflicts with ODs.
Lifecycle: Proposed → Technical review (feasibility vs. IR/memory/
compat foundations) → Accepted/Rejected/Deferred (recorded rationale;
deferral names the milestone that re-examines it) → Scheduled →
Implemented (Definition of Done = catalog entry + unit/integration/
differential-or-diagnostic tests + docs + benchmark note if perf-relevant).
Rejected features that users hit in the wild still get a *diagnostic*
row — rejection of translation ≠ rejection of reporting.

## 4. Technical debt (Audit 6F)

Register `JTR-DEBT-####`, fields: location (crate/file-&-section),
nature (shortcut/known-divergence/missing-foundation), interest
(what breaks/slows if left), linked bug/feature IDs, severity of
interest (High = blocks a milestone exit; Medium = slows features;
Low = cosmetic), chosen repayment milestone or explicit "accept-and-
document" with user-visible known limitation. Rules: debt is recorded
when incurred (not in hindsight); reviewed at every milestone exit;
High-interest debt blocks exit unless waived like AC failures;
known semantic divergences (e.g. leak-model, R-10) are debt *and*
limitations — both records cross-linked. Repayment follows bug-fix
verification rules (regression tests before closure).

## 5. Documentation rules (Audit 6G)

- Architecture docs (`docs/architecture/`): change only via a decision
  record citing affected F-/OD-/bug-IDs; superseded text is marked
  superseded, never silently rewritten (audit history is evidence).
- Specifications (`docs/specifications/`): normative changes bump the
  document's version note and list changed §s in `CHANGELOG` (new file
  created at v0.01, not v0.00).
- Changelog: per milestone, user-visible changes grouped
  Added/Changed/Deprecated/Removed/Fixed + known limitations; generated
  `java-to-rust-report.json` format changes are always "Changed" entries.
- Bug records: permanent registry per `bug-management-specification.md`;
  closed bugs are never deleted or renumbered.
- Benchmarks: baselines appended, never overwritten
  (`benchmarking-specification.md`); regression claims must cite run IDs.
- Release notes: per public release — subset catalog version, AC
  evidence summary, waivers/known limitations, compat version,
  migration notes for generated projects.
- Cross-references use path + § (audit finding: Gate 0 suffered stale §
  refs, X-11 — new docs must re-verify refs at milestone exit).

## 6. Standing roles/process (lightweight, single-team assumed)

No staffing is assumed. Each milestone record names: implementer,
reviewer (for spec/code changes above trivial size), verifier of exit
evidence. Review depth scales with blast radius: IR schema, compat
tables, and memory/exception policy changes always get independent
review (they are the audit's Critical-finding areas).
