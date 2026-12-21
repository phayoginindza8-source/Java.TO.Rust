# Gate 1 Corpus Freeze Record

Freeze authority: Project Owner role (DEC-03), executed under the
owner's Gate 1 implementation authorization. Generator:
`spikes/gen_corpus.ps1` (deterministic, checked in). Checker:
`spikes/check_corpus.ps1`.

## Frozen manifest
- Manifest: `tests/corpus-manifest.json` (schema `jtr-corpus-manifest/1`)
- Manifest SHA-256: `60fe3f222cf34c92f6c4a44140878b59580f96c3b495076909d57fb1b502a2ce`
- Cases: **135** — basic 40, classes 40, collections 40, advanced 15
  (13 case files + `adv_jpms/module-info.java` + `AdvBinary.java`).
- Per-case SHA-256 recorded in manifest (source+fixture hashing per DEC-02).
- Counts vs acceptance §1.4: tiers ≥40 ✓ · every L-/S-feature ≥3 cases
  (min observed 6) ✓ · advanced ≥1 per excluded feature (15) ✓ ·
  examples ≥4 pairs: pending golden generation at Gate 6 (recorded,
  not frozen here — examples freeze at first golden generation).

## Verification performed at freeze
- `javac` (Temurin 25.0.5.1) compile of all positive tiers:
  **pass=120 fail=0** (actual executed result, this session).
- Advanced cases are diagnostic-expected; not compiled as positives.
- Normalization: none pre-registered (all deterministic cases);
  registry empty at freeze — post-hoc reclassification prohibited.
- Oracle availability recorded per case in manifest; oracle execution
  (differential) is Gate 7 work, not claimed here.

## Change rule
Any corpus change creates a new freeze version (new manifest hash +
addendum here). Renaming/replacing frozen files without new version
is prohibited (DEC-02/03).
