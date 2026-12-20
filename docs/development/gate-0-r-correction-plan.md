# Java.TO.Rust v0.00 — Gate 0-R Correction Plan

Source: `docs/architecture/independent-architecture-audit.md` §9 (five
corrections 1–5, findings F-*, contradictions X-01…X-12).
Mode: documentation only. Audit documents are preserved verbatim;
Gate 0-R dispositions are *appended* to them. OD-01…OD-12 preserved
unless a correction explicitly requires a decision (recorded as
G0R-D1…D4 in the revision report). Minecraft remains outside all
public-release gates.

## Plan by correction

| Corr. | Affected documents (edit) | Proposed change | Resolves |
|---|---|---|---|
| 1 — DAG/signatures/owners | `crate-responsibility-matrix.md` (major), `gate-0-architecture-report.md` §3/§6, `translation-pipeline.md` §1–3, `compatibility…md` §5, `roadmap…md` Gates 1–2 | Add `jtr_model` foundation crate (8 stage crates unchanged); assign discovery→`cli`, manifest parsing→`compatibility`, subset catalog→data in `compatibility` (schema in `jtr_model`); uniform `*Outcome{…,diagnostics}` signatures; `ProjectContext` into `semantic` | F-CRIT-01, F-HIGH-01/02/04, F-MED-01/02, X-01, X-02 |
| 2 — IR foundations | `java-parsing-ast-and-ir.md` §2/§4/§5, `acceptance…md` §1, `type-construct…md` §4 | Add signature ids, type params/bounds/erasure/bridges, `IrStmt` set, array exprs, initializer sequences, full modifiers, enum constants, permits, outer/static-nested, annotations, class-literal + unsupported nodes, module decl; define error-sentinel lifecycle; span units; NodeId policy; catalog: top-level+static-nested only | F-CRIT-02, F-HIGH-05, X-03, X-09 |
| 3 — Memory framing | `type-construct…md` §2/§4/§6/§7, Gate report §4.3/§4.4, `roadmap…md` OD-02, `acceptance…md` (new AC) | A1/A2 split; dispatch-table mechanism; array identity + store checks; expanded OD-02 prototype cases; reference-slot flag + type-ids in IR; leak divergence = known limitation + corpus case; hybrid exception owner = `semantic` catch scopes | F-CRIT-03, X-04, X-05, X-08 (part) |
| 4 — AC denominators + X-fixes | `acceptance…md` (major), `diagnostics…md` §1/§2/§4–6, Gate report §9/§4.3, `types…md` §2/§4.8, compat §3 stray mark | Frozen corpus minimums + feature catalog IDs; Tier-1 method-level inventory; pre-registered normalization rule; **G0R-D1:** `cargo check` all modules + `cargo build` binaries; cap values; new ACs (determinism, semantic suites, Tier-1 coverage, manifests/leak case); E02xx/E04xx ownership; stale §-refs | F-HIGH-06, X-06…X-12 |
| 5 — `java_compat` | `compatibility…md` §2, matrix §1/§3, Gate report §4.6, roadmap Gate 2/6 | Real compilable workspace crate; vendored into generated projects with version stamp; **G0R-D2** closes OD-07, OD-05 shape decided **G0R-D3** (embedded super-field), OD-04 narrowed **G0R-D4** (hybrid adopted; Box-vs-enum remains) | F-HIGH-03, X-12 (part) |

Append-only dispositions: `independent-architecture-audit.md`,
`architecture-risk-register.md`, `ir-capability-gap-analysis.md`,
`memory-model-feasibility-review.md`, `v1-v2-readiness-assessment.md`.
Minimal touches: `engineering-operations-plan.md` (v0.00 exit = Gate 0-R),
`bug-management-specification.md` §3 (foundation component name).
Untouched: `benchmarking-specification.md`, `testing-and-quality-strategy.md`
(processes intact; AC references therein remain valid — verification in
revision report §6).
