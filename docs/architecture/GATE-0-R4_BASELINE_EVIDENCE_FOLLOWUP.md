# GATE-0-R4_BASELINE_EVIDENCE_FOLLOWUP — Java.TO.Rust v0.00

**Status: evidence-preservation follow-up (documentation only).**
Preserves the completed read-only investigation's findings exactly as
recorded. This file is the sole artifact of this task; no existing
project file was modified to produce it. Gate 1 remains unauthorized;
Gate 0 formal acceptance remains pending the owner's decision.

Evidence classifications used throughout:
**Direct evidence** — computed/read by the investigator in-session from
current files. **Indirect evidence** — recorded values or findings
produced earlier/in another session, not independently reproducible
here. **Unavailable evidence** — cannot be reconstructed retrospectively
from anything preserved in the workspace.

## 1. Purpose and scope
Preserve, in durable project documentation, the evidence base behind
the Gate 0-R4 independent review's verdict (§2), including its
hash verifications (§§3–5) and its explicit evidentiary limitations
(§§8–12), so the owner need not rely on ephemeral session output.
Scope of this follow-up: documentation of evidence only. No technical
re-review was performed; the original verdict is preserved unchanged (§13).

## 2. Original independent review
- Path: `docs/architecture/GATE-0-R4_R4_INDEPENDENT_REVIEW.md`
- SHA-256 (supplied and **recomputed this session — match**):
  `3955CA363556B3860BF247123426D3740E19FD640F89450CACED4FFF799A4BDA`
- Verdict recorded (L4, L142): **PASS WITH CONDITIONS**.
- Its scope checks (§5): proposal/review hashes unchanged, empty
  Cargo.toml, no `src/` directory, no source/manifest content in the
  R4 edit, no `.swarm/` implementation-content change identified.
  **[Direct evidence]** — review text read in full this session.

## 3. Verified R3 proposal and review hashes
Recomputed this session, both match every prior record:
- Proposal R3 `docs/architecture/GATE-0-R4_CORRECTION_PROPOSAL_R3.md`:
  `3AC2B79F…52603B` **[Direct evidence]**
- R3 independent review `docs/architecture/GATE-0-R4_R3_INDEPENDENT_REVIEW.md`:
  `EA0FFDEC…01DFE` **[Direct evidence]**

## 4. Verified R4 post-edit IR and acceptance hashes
Recomputed this session; both equal the R4 revision report's post-edit
values (its §4) and the original review's verified table (§2):
- IR doc: `BE934C3EB6BBEBF83B58B7E8824F2469091E803E5EC0F52DD8E0E4901B3F6158` **[Direct evidence]**
- Acceptance: `09A66902B2A10D5FAD6A3BAEC1FF2ADEECFBF1BB88E22CE01643C4A75B32BBC3` **[Direct evidence]**
- R4 revision report itself: `FCAA2D63…856F` (original review §2, L33) **[Indirect evidence]** — recorded by the review; not recomputed for this follow-up.
- R3 report post-addendum: `55E45720956CAFDB66E23DECB810ECEFFA354B341D8B49E8D0B53A19179C48DD` **[Direct evidence]** (recomputed, matches).

## 5. R3 historical preservation evidence
The original review (§2, L48–51) records an append-only reconstruction:
truncating the current R3 revision report immediately before the
`## Gate 0-R4 Addendum` separator reproduces the recorded pre-R4
SHA-256 `BDEEDC35…72B6` exactly, confirming R3 text was preserved and
only appended to. **[Direct evidence]** as recorded by the independent
reviewer (method + result in its text, read this session; the
reconstruction was not re-performed for this follow-up).

## 6. Empty Cargo.toml hash and finding
SHA-256 `E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855`
— the hash of empty content — recomputed this session. **[Direct evidence]**
Finding: root manifest remains byte-identical empty; no manifest
content change occurred through R4.

## 7. Current inventory
- Investigation snapshot (as supplied for this follow-up):
  **172 files, 5,102,826 bytes.** **[Indirect evidence]** — recorded
  by the investigation; no preserved inventory manifest file exists
  in the workspace against which to re-derive it byte-for-byte.
- Re-measurement this session (before creating this report):
  **172 files, 5,161,069 bytes** — same count, +58,243 bytes.
  **[Direct evidence]** for the present measurement only. The delta is
  consistent with live growth of session/audit files under `.swarm\`
  (which the harness appends during sessions), but precise attribution
  is **[Unavailable evidence]** without a baseline manifest.
- Self-reference caveat: creating this report increases both numbers
  (173 files; +this file's size) after the snapshot above.
- Neither timestamps nor inventory totals prove that no unauthorized
  changes occurred; they describe current state only.

## 8. Absence of a Git repository
`Test-Path .git` = False this session (project root). **[Direct evidence]**
Consequently there is no commit history, index, or VCS diff available
for any retrospective scope proof (see §§10–11).

## 9. Shell-audit hash and evidentiary limitations
`.swarm/session/shell-audit.jsonl` SHA-256 recomputed this session:
`65002FA0B87DBDD56CB3EBD431A0BB3AE02378A9F135417243FE034FDCC2EF3A`.
**[Direct evidence]** for the hash value at computation time only.
Limitations: the file is live-appended by harness session logging, so
its hash/size change during ordinary sessions (including this one);
it records shell-tool invocations, which is at most indirect evidence
about shell activity and says nothing exhaustive about non-shell
write/edit operations; it is not tamper-evident (no signing/chaining);
and no baseline hash was preserved before Gate 0-R4, so no
before/after comparison is possible. It is therefore **unavailable
evidence** for retrospective exhaustive scope compliance, and this
report does not rely on it for any compliance conclusion.

## 10. Missing pre-edit IR and acceptance hashes
The R4 revision report (§4) records pre-edit values `88DA35BD…2D9`
(IR) and `01A7F437…10EB` (acceptance). The original review (§2,
L42–46) states plainly these **could not be independently
reconstructed** — no Git history or saved pre-edit snapshot exists.
Classification: recorded values are **[Indirect evidence]**
(implementer-recorded at edit time); independent verification of
pre-edit content is **[Unavailable evidence]**. Post-edit values are
directly verified (§4).

## 11. Missing project-wide pre-edit baseline
No pre-Gate-0-R4 project-wide manifest (file list + hashes) was
preserved as a workspace artifact. **[Unavailable evidence]** for any
exhaustive before/after file comparison across all 172 files. A
baseline can only be established prospectively from now on (§13).

## 12. Gate 5 corpus execution limitation
AC-V1-12's enumerated switch/yield corpus cases (incl. yield-in-finally
variants and the C1 nested-statement-switch case) are specification
requirements only. No implementation, test harness, or oracle runs
exist in this workspace, so their Java behavior is **[Unavailable
evidence]** until executed at Gate 5 against a `javac` oracle. The
original review records the same limitation (its §7, condition 3).

## 13. Final scope-compliance assessment & preserved verdict

**Preserved verdict of the original independent review:
PASS WITH CONDITIONS.** This follow-up does not upgrade, downgrade,
or re-derive it.

- The reviewed technical corrections **passed** on direct textual
  evidence (original review §3 requirement table; this follow-up
  re-verified the underlying post-edit hashes in §4).
- Available evidence **supports targeted scope-compliance findings**:
  unchanged proposal/review/Cargo hashes, append-only R3 history by
  independent reconstruction, post-edit hashes matching the R4 report,
  no `src/` or manifest content (original review §5).
- **Exhaustive project-wide scope compliance cannot be proven
  retrospectively:** no Git repository (§8), no preserved pre-edit
  baseline (§11), pre-edit IR/acceptance values not independently
  reconstructible (§10), and session-log hashes are not compliance
  proof (§9). Current inventory/timestamps (§7) do not close this gap.
- **Gate 5 corpus execution remains outstanding** (§12); the cases are
  documented requirements, not executed evidence.
- Conditions 1–3 of the original verdict therefore stand exactly as
  written. No artificial upgrade to unconditional PASS is justified on
  this evidence base. A prospective baseline (inventory + hashes,
  captured before any future edit gate) is the remedy going forward —
  recommended, not performed here (this task authorized one file only).

Gate 1 remains unauthorized. Gate 0 formal acceptance remains pending
the owner's decision.

**BASELINE EVIDENCE FOLLOW-UP DOCUMENTED — PASS WITH CONDITIONS PRESERVED**
