# GATE-1 REMEDIATION PLAN R2 — Independent Review

**Review type:** strictly read-only independent review of the R2 remediation plan

**Scope:** F1-F7 disposition, integrity, X-01 verification, Gate 0 and Gate 1 boundary checks

**Verdict:** **ACCEPT WITH CONDITIONS**

## 1. Integrity and exact counts

The R2 document hash matches the expected target exactly.

| Item | SHA-256 | Character count | UTF-8 bytes | Result |
|---|---|---:|---:|---|
| `docs/development/GATE-1_CONDITION_REMEDIATION_PLAN_R2.md` | `0E9E1491D94E4F641836AFEFB470E46CB2085A484C776857686694AF154467F5` | 10375 | 10517 | MATCH |
| `docs/architecture/GATE-1_PLANNING_INDEPENDENT_REVIEW.md` | `FFC5DEC45D6E4B43E6CDA1340EC9E745EA741BB1FA766F552A775855C68285A` | 13746 | 13765 | MATCH |
| `docs/architecture/GATE-1_REMEDIATION_PLAN_INDEPENDENT_REVIEW.md` | `A88283577DE37B117EA8B845A0695D0CD5DF424156E8A90A59718812A75463C4` | 13920 | 13937 | MATCH |
| `docs/development/GATE-1_CONDITION_REMEDIATION_PLAN.md` | `AB035712D783C09F0158D371F25D77270EF29C7EC86197BE2838077758054ECF` | 11649 | 11812 | MATCH |
| `docs/architecture/GATE-0_CLOSURE_INDEPENDENT_REVIEW.md` | `87D4D8AFC7DD3A26C51E7A3F66301CFF40FB740300930CF534704C6A8F304A55` | 11877 | 11877 | MATCH |
| `docs/architecture/GATE-0_CLOSURE_PACKAGE.md` | `21F708FF2BFC52546A6819C3109BC1C8F1728797075A44E01424FD04626030C6` | 6099 | 6164 | MATCH |
| `docs/architecture/GATE-0_PROSPECTIVE_BASELINE.md` | `93DFFFEE9364361BDFE363ED34AFE55996AA9B41377EA1B4149C426EB89CEE1B` | 7579 | 7603 | MATCH |
| `docs/development/gate-1-planning-package.md` | `0CDB1E1F74B1726741F20641637ADE903292593C5560F850D55EC3D028268982` | 5853 | 5910 | MATCH |
| `docs/specifications/java-parsing-ast-and-ir.md` | `BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158` | 19622 | 19701 | MATCH |
| `docs/specifications/acceptance-criteria.md` | `09A66902B2A10D5FAD6A3BAEC1FF2ADEECFBF1BB88E22CE01643C4A75B32BBC3` | 12937 | 13095 | MATCH |
| `docs/development/roadmap-and-unresolved-decisions.md` | `75B9D2734B6EC02D70AB15584DE4BA94B25323614A4A009EC7E8084582478AAE` | 7109 | 7160 | MATCH |
| `docs/development/benchmarking-specification.md` | `4757443B79B358DAA52076498EF51909DC4769F96EA9DF2103D4FAA44AE8AFCE` | 4853 | 4876 | MATCH |
| `docs/development/testing-and-quality-strategy.md` | `2F5DFEDB97D92EE6716C287CC8BDFEA9F30FD555B941C81EE01C9FE66ECF9819` | 4706 | 4744 | MATCH |
| `docs/architecture/GATE-0-R4_R4_INDEPENDENT_REVIEW.md` | `3955CA363556B3860BF247123426D3740E19FD640F89450CACED4FFF799A4BDA` | 9260 | 9334 | MATCH |
| `docs/architecture/GATE-0-R4_BASELINE_EVIDENCE_FOLLOWUP.md` | `92FB899236DB7F7ACB9DCC8CC8951FE446DBE85D65D60A676E7492F10C8B75B6` | 8491 | 8570 | MATCH |
| `docs/development/gate-0-r4-revision-report.md` | `FCAA2D6316B65AFE11B6C157285632B15CBDB6858D55D6EE46593CDD4183856F` | 5116 | 5154 | MATCH |

Character counts use the decoded UTF-16 .NET string length, and UTF-8 byte counts are included separately. Line counts do not form part of the hash or character count.

The planning-review hash in R2 is already exact. The independent-remediation-review hash is `A88283577DE37B117EA8B845A0695D0CD5DF424156E8A90A59718812A75463C4`, not the hash printed in R2 §0, which describes that document as recomputed at delivery. R2 itself does not rely on that hash.

## 2. Inspected files

Read completely:

- `docs/architecture/GATE-1_PLANNING_INDEPENDENT_REVIEW.md`
- `docs/architecture/GATE-1_REMEDIATION_PLAN_INDEPENDENT_REVIEW.md`
- `docs/development/GATE-1_CONDITION_REMEDIATION_PLAN.md`
- `docs/development/GATE-1_CONDITION_REMEDIATION_PLAN_R2.md`

Relevant Gate 0 closure and architecture evidence read and cross-checked:

- `docs/architecture/GATE-0_CLOSURE_PACKAGE.md`
- `docs/architecture/GATE-0_CLOSURE_INDEPENDENT_REVIEW.md`
- `docs/architecture/GATE-0_PROSPECTIVE_BASELINE.md`
- `docs/development/gate-0-remediation-report.md`
- `docs/architecture/GATE-0-R4_R4_INDEPENDENT_REVIEW.md`
- `docs/architecture/GATE-0-R4_BASELINE_EVIDENCE_FOLLOWUP.md`
- `docs/development/gate-0-r4-revision-report.md`
- `docs/development/gate-1-planning-package.md`
- `docs/development/roadmap-and-unresolved-decisions.md`
- `docs/specifications/java-parsing-ast-and-ir.md`
- `docs/specifications/acceptance-criteria.md`
- `docs/specifications/type-construct-and-memory-mapping.md`
- `docs/specifications/compatibility-and-build-systems.md`
- `docs/development/benchmarking-specification.md`
- `docs/development/testing-and-quality-strategy.md`
- `Cargo.toml`
- `README.md`

No benchmark, test, source, manifest, corpus, or crate operation was performed.

## 3. X-01 verification

Planning review §3/L65 contains:

`BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F4901B3F6158`

Direct extraction establishes exactly 56 hexadecimal characters. It omits the `52DD8E0E` segment present in the authoritative recomputed IR hash:

`BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158`

The Gate 0 closure independent review §2 and the IR specification both contain the full 64-character hash. Therefore R2's X-01 disagreement is factually correct. The six missing characters in the planning-review line are a transcription defect in that historical review table, not a mismatch in the IR document or project evidence. R2 appropriately recategorizes X-01 as a confirmation item. Because this review is read-only, no historical report is amended.

## 4. F1-F7 classification

| Finding | Classification | Evidence |
|---|---|---|
| F1 — OD-02 ratification record | **RESOLVED** | R2 §2 F1 defines a dated, hashed, owner-signed record containing the envelope value/unit/workload/completion criterion, proposed 100% and zero-panic prototype gates, tie-break, divergence/lock-in, and post-run versioning. The numeric values remain outstanding owner decisions, as intended. |
| F2 — corpus freeze governance | **RESOLVED** | R2 §2 F2 names one freeze sign-off authority, mandates source and fixture per-file SHA-256 values, prohibits rename/replacement except through a named new freeze version, and requires a frozen manifest before execution claims. |
| F3 — javac identity and benchmark protocol | **RESOLVED** | R2 §2 F3 adds `javac/java` version/vendor/version-string hash, parser engine/grammar identity, and explicit proposed status plus ratification or replacement of the ≥5-run protocol. |
| F4 — split-package policy | **RESOLVED** | R2 §2 F4 presents undecided Option A and Option B, a decision deadline before Gate 4 visibility work, and preserves the package-to-module/build-module-to-Cargo-pipeline mapping. |
| F5 — OD-06 and OD-09 omissions | **RESOLVED** | R2 §2 F5 adds named OD-06 and OD-09 records, owner decisions, Gate 1 dependencies, and downstream compatibility/IR effects. |
| F6 — baseline-refresh evidence | **RESOLVED** | R2 §2 F6 requires a pre-amendment manifest, amended-document hashes, a post-edit manifest, and the authorized-only before/after diff in the revision report. |
| F7 — threshold separation | **RESOLVED** | R2 §2 F7 labels OD-02 and repetition numerics proposed, preserves frozen Gate 0/AC-V1 thresholds and AC-V1-12 deferral, and separates the OD-02 workload-completion envelope from AC-V1-14's known leak divergence. |

## 5. OD-02 and corpus governance

The R2 OD-02 record is planning data, not an owner-approved threshold set. This is correct: R2 explicitly leaves the numeric envelope and disqualifiers to owner ratification before prototype execution.

The corpus freeze is consistent with the frozen §1.4 minimums and the pre-registration rule. R2 covers catalog, IR, acceptance, baseline references, feature IDs, Java version, outcome class, source/fixture hashes, normalization state, counts, advanced/examples, and the prohibition on post-hoc reclassification or silent replacement.

R2 does not itself claim that any corpus exists or that any freeze or differential run occurred.

## 6. javac identity and benchmark protocol

R2 adds the required Java oracle identity and benchmark environment fields while preserving the benchmark specification's exact proposed status. The repetition proposal is not converted into a Gate 0 threshold. No benchmark or parser identity is claimed as measured.

The existing benchmarking specification requires translator/Java environment data, warm-up, repetitions, median/min/IQR-or-range, and discarded correctness-failing configurations. R2 carries these as required record fields.

## 7. Split-package policy

R2 does not approve a split-package default. It preserves two explicit choices and a deadline, and leaves the approved pipeline mapping unchanged. This closes the policy-as-approved risk from R1 while retaining the future decision dependency.

## 8. OD-06 and OD-09

OD-06 is described consistently with the accepted roadmap: static/declarative v1 support, dynamic scripts outside v1, and sandboxed evaluation deferred to v2.2 plus security review.

OD-09 is described consistently with Java observable parity: wrapping as the open Gate 1 ratification, feeding IR operation annotations at Gate 5. R2 does not mark a choice approved.

## 9. Baseline-refresh evidence

R2's three-stage manifest chain is compatible with the prospective baseline procedure. The baseline itself remains a prospective control, not a reconstruction of pre-baseline provenance.

No Git repository or exhaustive historical no-diff proof is manufactured. R2 preserves Git initialization and spike-artifact location as owner-entry decisions.

## 10. Thresholds and accepted Gate 0 decisions

R2 preserves:

- Frozen v1 acceptance values and corpus minimums.
- The one-way crate DAG and stage responsibilities.
- IR/C1 yield targeting and the R4 C1 nested-statement-switch case.
- AC-V1-12 as six specification cases deferred to Gate 5 representation and Gate 7 execution.
- The AC-V1-14 leak-loop case as a documented limitation rather than a pass/fail prototype threshold.
- The irrecoverable pre-R4 provenance limitation and exhaustive no-diff limitation.
- Gate 0 owner acceptance and the separate Gate 1 implementation authorization.

No F1-F7 change alters an accepted Gate 0 threshold or historical record.

## 11. AC-V1-12 deferral

The R2 plan does not execute or mark AC-V1-12 cases passing. It correctly repeats that switch/yield cases are specifications in Gate 1 and remain pending Gate 5/7 implementation evidence.

## 12. Implementation authorization and amendment separation

R2 explicitly distinguishes amendment authorization from implementation authorization. It states that executing document amendments is a separate owner decision and that Gate 1 implementation remains unauthorized.

This review therefore accepts the R2 plan for re-review and owner decision, but not as execution authority.

## 13. Remaining conditions

1. Owner-ratify the OD-02 envelope, disqualifiers, and tie-break after the ratification record is formalized.
2. Appoint the corpus freeze sign-off authority and freeze the corpus with source/fixture hashes.
3. Ratify or replace the benchmark repetition and measurement protocol.
4. Choose the split-package Option A or B before Gate 4.
5. Record OD-06 scope and OD-09 overflow decisions.
6. Execute the prospective before/amended/after baseline chain only after amendment authorization.
7. Route an historical erratum or confirmed correction for planning review §3/L65 without rewriting either historical report.
8. Obtain separate Gate 0 owner acceptance and separate Gate 1 implementation authorization.

## 14. Limitations

- R2 is a revised plan only; no OD record, freeze, manifest, baseline refresh, spike, or implementation result was executed.
- No benchmark or test evidence exists to support any future numeric threshold.
- Pre-R4 IR/acceptance bytes and exhaustive pre-R4 no-diff provenance remain unavailable.
- R2 itself does not include the OD02 or corpus artifacts it proposes, because execution is explicitly deferred to owner authorization.

## 15. Final finding

R2 closes the substantive amendment defects of R1, adds the omitted OD-06/OD-09 and baseline-control material, and preserves all accepted Gate 0 boundaries. No F1-F7 remains unresolved in the plan.
