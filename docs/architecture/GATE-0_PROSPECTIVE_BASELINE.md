# GATE-0_PROSPECTIVE_BASELINE — Java.TO.Rust v0.00

Prospective change-control baseline captured at Gate 0 closure
(2026-12-20 session). Purpose: from this point forward, every future
edit gate can be audited by exact hash comparison. This baseline does
**not** retrospectively prove anything about pre-baseline history
(see `GATE-0-R4_BASELINE_EVIDENCE_FOLLOWUP.md` §§10–11).

Capture method: SHA-256 via `Get-FileHash -Algorithm SHA256` per
directory wildcard (architecture/specifications/development), sizes
via `Get-ChildItem -Recurse -File`, timestamps at day granularity
(2026-12-DD) as listed by the shell. Self-reference caveat: this file
and the other Gate 0 closure documents created after this snapshot are
not entries below; they are listed in the closure package (§8 there)
with hashes computed after creation.

## 1. Relevant files (37) — path | size (bytes) | day | SHA-256

### Root
| File | Size | Day | SHA-256 |
|---|---|---|---|
| Cargo.toml | 0 | — | `E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855` |
| README.md | 0 | — | `E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855` |

### docs/architecture (15)
| File | Size | Day | SHA-256 |
|---|---|---|---|
| architecture-risk-register.md | 7474 | 15 | `16237E6CA73D37F626C5776DAE56ECB01AB658FFC85098237A2DF6AC36E9A1CA` |
| crate-responsibility-matrix.md | 8129 | 15 | `5EBC4B9F56ADDDD7CF20D9181430710242EA8BC73C2C60AEF4B52EF2D146A601` |
| gate-0-architecture-report.md | 17991 | 15 | `9D1CCB66A29B01CBC67980DD1653358BE057F58192674B364B8017F69822FC4F` |
| GATE-0-R3_INDEPENDENT_REVIEW.md | 8576 | 20 | `CA6B0A39C0A424E965068CDA8156C34F048C629B266452FA0927E22F8761C49B` |
| GATE-0-R4_BASELINE_EVIDENCE_FOLLOWUP.md | 8570 | 20 | `92FB899236DB7F7ACB9DCC8CC8951FE446DBE85D65D60A676E7492F10C8B75B6` |
| GATE-0-R4_CORRECTION_PROPOSAL.md | 10606 | 20 | `408E10BB1F33B4C87EFCEAF3247DBC9EECA54A0A6715ABC19DC5F26A9FCC0644` |
| GATE-0-R4_CORRECTION_PROPOSAL_R2.md | 11737 | 20 | `43F23D653C0559D9EEBF844400BBB4C58CC329BAA9DA0B0ED955A052A952E264` |
| GATE-0-R4_CORRECTION_PROPOSAL_R3.md | 9162 | 20 | `3AC2B79F62335CB69A0155FB345535446F7BCD31A39CF8B64A32D180FE52603B` |
| GATE-0-R4_INDEPENDENT_PROPOSAL_REVIEW.md | 8779 | 20 | `C0884F40B9F4D1EDCA29E7174781EB1BD8EBC012FF3F71C48D0DB22407F018A6` |
| GATE-0-R4_R2_INDEPENDENT_REVIEW.md | 8511 | 20 | `D365CA27BAE9185F24ED91E750334B0F6F8C0A91A96D23FE519573CD10250CF6` |
| GATE-0-R4_R3_INDEPENDENT_REVIEW.md | 8669 | 20 | `EA0FFDEC412A5F6C818F6ECEEA0804B00E5C149B9C18272DE435E18F8CF01DFE` |
| GATE-0-R4_R4_INDEPENDENT_REVIEW.md | 9334 | 20 | `3955CA363556B3860BF247123426D3740E19FD640F89450CACED4FFF799A4BDA` |
| independent-architecture-audit.md | 21240 | 14 | `D8CB02CA73F978B8E8D55F69E9441932497C040514AC75AEEE9D997B031EE17D` |
| independent-gate-0-r-review.md | 12975 | 14 | `BA6758926E82E77D29846AB570B987FE15C4F5A0C0EB3C37B9FFED4CACDD2727` |
| translation-pipeline.md | 6475 | 15 | `2BCF111EA71E795078EE394B8938C484C16EFF95C7A315BD0567C336691A57CC` |

### docs/specifications (7)
| File | Size | Day | SHA-256 |
|---|---|---|---|
| acceptance-criteria.md | 13095 | 20 | `09A66902B2A10D5FAD6A3BAEC1FF2ADEECFBF1BB88E22CE01643C4A75B32BBC3` |
| compatibility-and-build-systems.md | 8312 | 15 | `F6DF969CEB8619F36C00B4DF5F109BB1B6CB4185098B7D446F28C59ECEF8A201` |
| diagnostics-verification-and-security.md | 7079 | 15 | `2841C68B0DD195153B829C9E3CE54F3D5D5A7D9E4C7852695A72603748D88A4F` |
| ir-capability-gap-analysis.md | 8421 | 14 | `CB581D8AB174D2E91D2D7AC7FF5727C4F5858E508294FD915E3F1A57828B9EB0` |
| java-parsing-ast-and-ir.md | 19701 | 20 | `BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158` |
| memory-model-feasibility-review.md | 7789 | 14 | `94A7B1EDF925BC6410AD3D97872DE7CDDC9B3C5BCC2ECBAF7EEDA631B18AF466` |
| type-construct-and-memory-mapping.md | 15241 | 15 | `545175FAD6E49091840DB33BDA639CB54E92F73B85390359EE8B0661C9DE57B8` |

### docs/development (13)
| File | Size | Day | SHA-256 |
|---|---|---|---|
| benchmarking-specification.md | 4876 | 14 | `4757443B79B358DAA52076498EF51909DC4769F96EA9DF2103D4FAA44AE8AFCE` |
| bug-management-specification.md | 5080 | 14 | `75E11B0F107F842385B8F886636B1464D47A556832E9EF1DEF7501EB6AD05142` |
| engineering-operations-plan.md | 6474 | 15 | `2B8253EA8C35346D04F766A88B60DBF2B600D3ED3CA0FE8C1919F0F96822E9AB` |
| gate-0-r-correction-plan.md | 3391 | 14 | `1EC72DB34B6ADF975F734EA2E4CF0E26DC63FECA19B73D16C3EF33055444D1F7` |
| gate-0-r-revision-report.md | 11337 | 15 | `D215264AAD4161628157A34137ED772BE789EC466F74D70B211A535094104272` |
| gate-0-r2-correction-plan.md | 2910 | 15 | `8D7223E1735405714DE6AB926EC89EE58F2FE41D085A9D9C0E75CDC23D4E0C2D` |
| gate-0-r2-revision-report.md | 6942 | 15 | `0D367E44DCA866BBC7E602107D18E82AE4999F18CE366EE49F197B75EFFB26C8` |
| gate-0-r3-correction-plan.md | 6146 | 15 | `B5C56D3BC597E770366D060C753D47514CDC4531D46CAC045EB8047E5624F895` |
| gate-0-r3-revision-report.md | 5953 | 20 | `55E45720956CAFDB66E23DECB810ECEFFA354B341D8B49E8D0B53A19179C48DD` |
| gate-0-r4-revision-report.md | 5154 | 20 | `FCAA2D6316B65AFE11B6C157285632B15CBDB6858D55D6EE46593CDD4183856F` |
| roadmap-and-unresolved-decisions.md | 7160 | 15 | `75B9D2734B6EC02D70AB15584DE4BA94B25323614A4A009EC7E8084582478AAE` |
| testing-and-quality-strategy.md | 4744 | 15 | `2F5DFEDB97D92EE6716C287CC8BDFEA9F30FD555B941C81EE01C9FE66ECF9819` |
| v1-v2-readiness-assessment.md | 8779 | 14 | `425BA6070FA23C7149DCC33297775BB6DD71D265BAC9B0DD4AF40E0FEADCDE3A` |

## 2. Empty structures (no files at capture)
`crates/{cli,java_parser,semantic,java_ir,translator,rust_codegen,
compatibility,verifier}`, `tests/{basic,classes,collections,advanced}`,
`examples/{java,expected_rust}` — directories exist, zero files.
Any file appearing in these trees after baseline is a Gate 1+ change
to be audited against this record.

## 3. Excluded from baseline (explicit)
`.swarm\**` — live agent-harness session state (databases, locks,
audit JSONL that grows during sessions). Excluded because it is
mutable session infrastructure, not project content; its presence/
absence of entries is never compliance evidence (see follow-up §9).
Any future baseline regenerations must apply the same exclusion so
diffs stay meaningful. This baseline file itself and other Gate 0
closure documents created after capture are likewise additions, listed
in the closure package with post-creation hashes.

## 4. Future modification audit procedure (from Gate 1 onward)
1. Before any edit gate: capture a fresh manifest (same method:
   per-directory `Get-FileHash` + sizes) into that gate's revision
   report *before* editing; never overwrite this baseline file.
2. After editing: recompute; diff = added/removed/changed paths with
   before→after hashes; unexplained changes block gate exit.
3. Historical reports/reviews are append-only; reconstructions
   (truncate-at-marker) must reproduce recorded hashes.
4. Independent review of each gate re-verifies hashes against this
   file + gate manifests. Timestamps/sizes are supporting metadata
   only — hashes are the compliance evidence.

## 5. Git evaluation (no action taken)
No Git repository exists (`Test-Path .git` = False at capture).
Initializing Git would materially improve future diff provenance and
is recommended for owner decision **before** Gate 1 implementation —
but it was **not** done here: it needs separate owner approval and a
workflow decision (initial commit contents, `.swarm` exclusion via
`.gitignore`, branching/review conventions). Until then, the manifest
procedure above is the change-control system of record.
