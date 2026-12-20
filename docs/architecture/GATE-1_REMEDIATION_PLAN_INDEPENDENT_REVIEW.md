# GATE-1_REMEDIATION_PLAN_INDEPENDENT_REVIEW - Java.TO.Rust v0.00

**Review type:** strictly read-only independent review of the Gate 1 condition remediation plan
**Verdict:** **REVISE AND RESUBMIT**
**Date:** 2026-12-20
**Reviewer:** independent reviewer session (read-only)

This review assesses whether the remediation plan adequately closes the findings of
`GATE-1_PLANNING_INDEPENDENT_REVIEW.md`. It does not amend the plan, accept or reject
owner decisions, authorize Gate 1, execute a benchmark or test, or change a Gate 0
document.

## 1. Scope and evidence

Read completely:

- `docs/development/GATE-1_CONDITION_REMEDIATION_PLAN.md`
- `docs/architecture/GATE-1_PLANNING_INDEPENDENT_REVIEW.md`
- `docs/development/gate-1-planning-package.md`
- `docs/specifications/java-parsing-ast-and-ir.md`
- `docs/specifications/acceptance-criteria.md`
- `docs/development/roadmap-and-unresolved-decisions.md`
- `docs/specifications/memory-model-feasibility-review.md`
- `docs/specifications/type-construct-and-memory-mapping.md`
- `docs/specifications/compatibility-and-build-systems.md`
- `docs/development/benchmarking-specification.md`
- `docs/development/testing-and-quality-strategy.md`
- `docs/architecture/translation-pipeline.md`
- `docs/architecture/GATE-0_CLOSURE_PACKAGE.md`
- `docs/architecture/GATE-0_CLOSURE_INDEPENDENT_REVIEW.md`
- `docs/architecture/GATE-0_PROSPECTIVE_BASELINE.md`

No source tree, manifest, dependency, test, crate, benchmark, accepted Gate 0
document, original review, or remediation plan was modified during this review.

## 2. Principal hash verification

| Evidence | Supplied or recorded hash | Independently recomputed SHA-256 | Result |
|---|---|---|---|
| Remediation plan | `AB035712D783C09F0158D371F25D77270EF29C7EC86197BE2838077758054ECF` | `AB035712D783C09F0158D371F25D77270EF29C7EC86197BE2838077758054ECF` | MATCH |
| Gate 1 planning package | `0CDB1E1F74B1726741F20641637ADE903292593C5560F850D55EC3D028268982` | `0CDB1E1F74B1726741F20641637ADE903292593C5560F850D55EC3D028268982` | MATCH |
| Gate 1 planning independent review | FFC5... not previously supplied in the plan; the earlier report context provides no principal hash for this file | `FFC5DEC45D6E4B43E6CDA1340EC9E745EA741BB1FA766F5523A775855C68285A` | VERIFIED CURRENT FILE |
| Parsing/AST/IR specification | `BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158` | `BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158` | MATCH |
| Acceptance criteria | `09A66902B2A10D5FAD6A3BAEC1FF2ADEECFBF1BB88E22CE01643C4A75B32BBC3` | `09A66902B2A10D5FAD6A3BAEC1FF2ADEECFBF1BB88E22CE01643C4A75B32BBC3` | MATCH |
| Gate 0 closure package | `21F708FF2BFC52546A6819C3109BC1C8F1728797075A44E01424FD04626030C6` | `21F708FF2BFC52546A6819C3109BC1C8F1728797075A44E01424FD04626030C6` | MATCH |
| Closure independent review | `87D4D8AFC7DD3A26C51E7A3F66301CFF40FB740300930CF534704C6A8F304A55` | `87D4D8AFC7DD3A26C51E7A3F66301CFF40FB740300930CF534704C6A8F304A55` | MATCH |
| Prospective baseline | `93DFFFEE9364361BDFE363ED34AFE55996AA9B41377EA1B4149C426EB89CEE1B` | `93DFFFEE9364361BDFE363ED34AFE55996AA9B41377EA1B4149C426EB89CEE1B` | MATCH |
| Roadmap and decisions | `75B9D2734B6EC02D70AB15584DE4BA94B25323614A4A009EC7E8084582478AAE` | `75B9D2734B6EC02D70AB15584DE4BA94B25323614A4A009EC7E8084582478AAE` | MATCH |
| Benchmarking specification | `4757443B79B358DAA52076498EF51909DC4769F96EA9DF2103D4FAA44AE8AFCE` | `4757443B79B358DAA52076498EF51909DC4769F96EA9DF2103D4FAA44AE8AFCE` | MATCH |
| Memory feasibility review | `94A7B1EDF925BC6410AD3D97872DE7CDDC9B3C5BCC2ECBAF7EEDA631B18AF466` | `94A7B1EDF925BC6410AD3D97872DE7CDDC9B3C5BCC2ECBAF7EEDA631B18AF466` | MATCH |
| Type/construct/memory mapping | `545175FAD6E49091840DB33BDA639CB54E92F73B85390359EE8B0661C9DE57B8` | `545175FAD6E49091840DB33BDA639CB54E92F73B85390359EE8B0661C9DE57B8` | MATCH |
| Compatibility/build systems | `F6DF969CEB8619F36C00B4DF5F109BB1B6CB4185098B7D446F28C59ECEF8A201` | `F6DF969CEB8619F36C00B4DF5F109BB1B6CB4185098B7D446F28C59ECEF8A201` | MATCH |
| Translation pipeline | `2BCF111EA71E795078EE394B8938C484C16EFF95C7A315BD0567C336691A57CC` | `2BCF111EA71E795078EE394B8938C484C16EFF95C7A315BD0567C336691A57CC` | MATCH |

The supplied remediation-plan hash and all baseline/principal hashes spot-checked
above match. The independently recomputed IR hash is the full 64-character value
`BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158`.

## 3. Finding-by-finding disposition

| Finding | Plan treatment | Independent assessment |
|---|---|---|
| G1-M-01 | Adds an OD-02 rubric: 100% expanded-case differential pass, zero spurious reentrancy panics, owner-set allocation-envelope rule, four baselines, pollution/LOC, tie-break and divergence fields. | **Substantially addresses the finding, but still incomplete as drafted.** The location and field list are sufficient; however, the plan does not state that numeric values must be owner-ratified in a signed decision record carrying timestamp and hash before prototype execution. “Unbounded-allocation loop within an owner-set memory envelope” is recorded as an owner decision only in table text, not as an explicit named record in §5 or a numbered freeze prerequisite. |
| G1-M-02 | Defines a 16-field-style manifest concept, freeze procedure, pre-registration, immutable hash and count recomputation. | **Adequately addresses the finding.** It covers the review fields, including catalog/IR/acceptance/baseline revisions, Java version, outcome class, fixtures/oracles, normalization, count treatment and advanced/examples. It should require one formal freeze sign-off authority and prohibit source/fixture renaming or silent manifest replacement with an explicit same-hash rule. |
| G1-M-03 | Requires environment, corpus/seed, repetition, warm-up, median/dispersion, parser-vs-adapter split, syntax/malformed denominators and discarded configurations. | **Adequately addresses the finding.** The ≥5-run proposal is consistent with the benchmark spec, which labels 5 runs as proposed. It must be owner-ratified or replaced before the protocol becomes normative; a bare acceptance of the benchmark spec's proposed value would not bind Gate 1 itself. |
| G1-MI-01 | Requires a split-package decision record for collision/naming and Maven/Gradle-to-Cargo boundaries. | **Adequately states the artifact requirements, but the proposed default is policy, not implementation-neutral planning.** “Diagnose across Cargo packages by default” is a real owner-choice proposal and should remain in the decision record as an option with a deadline, not be presented as already decided in the plan. |
| G1-MI-02 | Requires OD-03 to state backing choice, UTF-16 index semantics, helper allocations and surrogate-split disposition. | **Adequately addresses the finding.** It preserves the current Gate 0 limitation: surrogate splitting is corpus-excluded and user-visible. |
| G1-O-01 | No correction; the plan remains planning/documentation-only. | **Resolved by scope preservation.** No implementation or test claim is made. |
| G1-O-02 | Keep spike artifacts outside production crates until ratified. | **Resolved by scope preservation.** The plan records artifact-location-at-entry and no production surface. |
| X-01 | Treats a Copilot review hash transcription discrepancy as an erratum for re-review. | **Not confirmed and should be removed or recategorized.** The current planning review and closure review both contain the full 64-character IR hash, and it matches the independently recomputed value exactly. The abbreviated `BE934C3EBB...F6158` form is not evidence of a mismatch. No erratum is needed; only a reviewer confirmation is appropriate. |

## 4. Missing requirements and dependencies

1. The plan's §5 owner-decision list must separately record OD-06 Gradle v1 scope
   and OD-09 overflow ratification. The exit gate in the package requires both
   split-package, Gradle-scope and overflow decisions, while §5 omits OD-06 and
   OD-09 and the remediation table does not provide decision-record minima for
   them.
2. G1-M-01 needs an exact pre-run ratification envelope, not only a future
   owner-set memory value. The record should carry the value, unit, workload,
   completion criterion, ratifying owner, timestamp and hash; a value or
   disqualifier edited after runs must be a new decision record.
3. G1-M-02 needs a single freeze sign-off authority and a prohibition against
   changing the manifest or fixture set except by creating a named new freeze
   version. It should also require source and fixture file hashes in addition
   to the manifest hash.
4. G1-M-03 should require `javac/java` engine identity and any parser corpus
   oracle version in the mandatory environment record. The benchmark spec
   requires `javac`/`java`; the remediation table names engine/corpus but
   should make the Java oracle identity explicit.
5. The plan should require the prospective-baseline refresh procedure to produce
   a before-edit manifest, the amended-plan/document hashes, and an after-edit
   manifest. This is already Gate 1 entry policy but not explicit enough in the
   remediation-table verification.
6. The X-01 route is invalid as written. Re-review should record confirmation,
   not correction, unless the original review text at the time of review actually
   differs from the current verified file.

## 5. Unsupported thresholds and policy-as-approved risks

- The benchmark-spec minimum of 5 repetitions and median/IQR are explicitly
  `[PROPOSED]`, not approved Gate 0 values. The remediation plan may propose
  their ratification, but they require owner ratification before becoming an
  accepted Gate 1 protocol.
- The plan's 100% expanded-case differential pass and zero spurious `RefCell`
  panics are proposed selection gates, not frozen acceptance thresholds. They
  may be valid as OD-02 pre-declared gates if owner-ratified, but they must not
  be described as already accepted or as modifications to AC-V1-1/1b/2/14.
- The owner-set allocation envelope is also not an existing Gate 0 threshold.
  It must have units and workload semantics, and OOM behavior must remain
  separately classified from the known leak limitation.
- Acceptance criteria AC-V1-14 currently defines the unbounded-allocation loop
  as reproducing a published leak divergence, not as a pass/fail timing case.
  The OD-02 envelope must therefore supplement—not silently reinterpret—the
  frozen corpus and acceptance policy.
- The "diagnose across Cargo packages by default" split-package proposal could
  become a policy-as-approved risk if copied into a freeze record as the
  decision. It remains only a proposed default until the owner records the
  choice. The pipeline's rule that Java packages map to Rust modules and build
  modules map to Cargo packages must remain unchanged.
- Gate 0 accepted the irrecoverable historical limitation and expressly leaves
  Gate 1 implementation unauthorized. The remediation plan does not conflict
  with this, provided document amendments occur only after separate
  authorization and no Gate 0 threshold or historical record is edited.

## 6. Conflicts with Gate 0

No direct technical contradiction or conflict is found in the remediation
contents. The plan preserves the frozen acceptance thresholds, one-way crate
DAG, stage boundaries, historical limitations, and Gate 1 implementation
boundary. It also keeps Gate 5/7 corpus execution deferred.

The only potential policy conflict is X-01: it misstates a hash discrepancy
that is not present in the current review. The proposed 100%/zero-panic gate
and memory envelope must remain explicitly Gate 1-prototype decisions rather
than retrospective revisions of accepted Gate 0/AC criteria.

No amendment should change:

- frozen AC-V1 threshold values;
- the accepted Gate 0 DAG or stage responsibilities;
- the IR/C1 yield rules;
- the AC-V1-12 deferred six-case status;
- the user-visible known-leak or surrogate-split limitations;
- the historical-evidence limitation; or
- the owner acceptance/authorization distinction.

## 7. Independence of amendments

The proposed amendments are substantively independent of implementation:

- G1-M-01 is a decision-record and rubric amendment.
- G1-M-02 is corpus metadata and freeze governance.
- G1-M-03 is measurement-governance metadata.
- G1-MI-01 is a build-mapping policy record.
- G1-MI-02 is an OD-03 report/documentation requirement.
- G1-O-01 and G1-O-02 require no source or production-surface change.

That independence is acceptable only if each artifact is planning data and
owner decisions do not become execution authorization. In particular,
ratifying OD-02 or the split-package policy authorizes a decision, not a
prototype, implementation, test or Gate 1 entry. Gate 1 entry remains a
separate owner authorization.

## 8. Required revisions before acceptance

1. Remove X-01 as a discrepancy finding and replace it with a confirmation that
   the full 64-character IR hash matches and no report erratum is needed.
2. Add OD-06 and OD-09 to the explicit owner-decision list with named decision
   records and Gate 1 exit dependencies.
3. Strengthen G1-M-01 with a formal pre-run owner-ratification record containing
   exact numeric envelope/unit/workload, 100%/zero-panic as ratified Gate 1
   criteria, timestamp and document hash.
4. Strengthen G1-M-02 freeze sign-off authority, source/fixture hash fields and
   strict new-version-only changes.
5. Make Java/`javac`/`java` oracle identity and benchmark protocol ratification
   explicit in G1-M-03.
6. State that the amendment cycle cannot alter any accepted Gate 0 threshold,
   corpus threshold or historical record.

## 9. Final verdict

**REVISE AND RESUBMIT**
