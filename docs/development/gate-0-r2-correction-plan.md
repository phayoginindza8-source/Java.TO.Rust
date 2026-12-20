# Java.TO.Rust v0.00 — Gate 0-R2 Correction Plan

Source: `docs/architecture/independent-gate-0-r-review.md` §9 (six blockers,
findings F-R2-01/02/03/05/07/09). Documentation only; Gate 1 NOT authorized;
no new model selections; audit/review history preserved (append-only where
historical). Performance baselines preserved as explicit Gate 1 engineering
*requirements* (string UTF-16 helper allocations; dispatch-table overhead;
generic-method dispatch performance; reentrancy panic rates) — no values
invented.

| # | Finding | Files to edit | Change |
|---|---|---|---|
| 1 | F-R2-01 IR sketch (a)–(f) + generic dispatch | `java-parsing-ast-and-ir.md` §4; `type-construct…md` §4.9 | Add `assign`/`compound_assign`/`pre_post_inc`, `local_decl` stmt, `call{receiver: Option<IrExpr>, type_args[]}`, `enum_constants[{name,args?,body?}]`, param `annotations[]`; state erased-slot generic dispatch; state record-lowering pre-emption, text-block literal form, `volatile` diagnosis |
| 2 | F-R2-02 S-groups undefined | `acceptance-criteria.md` §1/§1.3/AC-V1-1b | Number the §1.3 bullets S-01…S-08 (grouping table), tie AC-V1-1b denominator to the table |
| 3 | F-R2-03 Tier-1 inventory defects | `acceptance-criteria.md` §1.3; `compatibility…md` §3 pointer if needed | Fix `append×8`; enumerate Collection/List/Map/Set + Iterator operations exactly (incl. `getOrDefault`, `subList` status); resolve `remove?*`; state Arrays forms explicitly as the only supported forms |
| 4 | F-R2-09 stale sweep | `crate-responsibility-matrix.md` §2 rules 1/3; `type-construct…md` §3 null + §6 table row A; `gate-0-architecture-report.md` §5 covariant row + §6 line-213 fragment | Align wording/codegen-internal-error, templates→real crate, G0R-D4 null channel, A1/A2 split, store-check stance; delete dangling fragment |
| 5 | F-R2-07 vendoring mechanics | `compatibility…md` §2; matrix §3 row (touch if needed) | Paragraph: embedded source manifest, vendored Cargo.toml self-contained (no workspace inheritance), version stamp file, regeneration upgrade path |
| 6 | F-R2-05 normalization-share rule | `acceptance-criteria.md` AC-V1-2; mirroring line in `diagnostics…md` §4 if needed | Precise rule: threshold share, registry review point (Gate 7 exit), consequence (waiver), separate reporting line |
| + | Perf baseline preservation | `type-construct…md` §6 metrics; `roadmap…md` Gate 1 row | Name the four measurements as required Gate 1 prototype outputs (no values) |

Append-only updates: `gate-0-r-revision-report.md` (Gate 0-R2 addendum —
historical Gate 0-R text unchanged), `architecture-risk-register.md`
(updated remaining-risk section). New: this plan + `gate-0-r2-revision-report.md`
(six-item verification matrix, files changed, unresolved explicitly recorded).
Untouched: independent audit, independent reviews, benchmarking/testing specs,
all source dirs, `.swarm\`.
