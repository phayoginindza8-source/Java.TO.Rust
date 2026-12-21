# Gate 1 OD-02 Spike Report — memory model

Status: spike evidence for the DEC-01 lexicographic selection. The
formal OD-02 decision is recorded in
`GATE-1_DECISION_RESOLUTION_RECORD.md` as amended by the Gate 1 exit
package; this report is the evidence record, not the decision.

## Prototypes
- **A1** — leak-slab arena (`Vec<Option<Box<ANode>>>`, indices as
  handles). `spikes/od02-memory/src/main.rs`.
- **B** — `Rc<RefCell<Node>>` handles with per-field `RefCell`s; naive
  borrow-holding vs extract-first discipline measured separately.

## Cases (identical inputs both models)
1. Cyclic graph traversal (2-node cycle, 4 hops): A1 sum=6 ✓, B sum=6 ✓.
2. Aliasing visibility through a cloned handle: B visible ✓
   (A1 has no aliasing hazard by construction).
3. Supertype dispatch (`Rc<dyn Speaker>`, Dog/Cat): B = [3, 30] ✓.
4. Reentrancy (`obj.m(obj.n())` touching the same object):
   - B naive borrow-holding: **1 spurious panic by construction**
     (expected; excluded from the gate, see below).
   - B extract-first discipline: correct value (21), **0 panics**.
   - A1: 0 panics by construction.
5. Cycle leak: B cycle leaks after root drop (documented limitation
   per DEC-01 divergence rule; A1 leaks by design — slab never frees).

## Workload W (DEC-01 envelope)
W = 200,000 retained nodes, 5 repetitions, median reported:
- A1: median 24.04 ms; estimated live bytes ≈ 4.8 MB.
- B: median 30.19 ms; estimated live bytes ≈ 4.8 MB.
Both complete well within the 1 GiB peak-RSS envelope; completions
(OOM before completion) disqualify — neither model disqualified.

## Rubric application (DEC-01 lexicographic)
1. Correctness gates: 100% expanded-case pass for both models under
   each model's discipline; B with extract-first discipline has
   **0 spurious borrow panics** on legal reentrancy → both pass gate 1.
2. Divergence: neither OOMs before completing W; B's cycle leak is a
   documented limitation (AC-V1-14 unchanged).
3. Performance baselines (medians above): A1 faster on allocation
   loop (24.04 ms vs 30.19 ms).
4. Signature pollution: A1 requires a heap/arena parameter on every
   method (pollution on every signature); B handles are handle-only
   (0 pollution) — B wins the tie-break.

## Environment & method
- Protocol: DEC-04 (warm-up + 5 repetitions, median reported).
- Workload W: 200,000 retained nodes allocated and retained.
- Live bytes estimated from `size_of` of the node types (not peak
  RSS); both models' estimates (≈4.8 MB) are two orders of magnitude
  below the DEC-01 1 GiB envelope, so no borderline judgement arises.

## Outcome
Model **B** (`Rc<RefCell<...>>` with per-field RefCells; supertype
values as `Rc<dyn Trait>`) selected: it passes both correctness gates
under the extract-first discipline the translator implements, and
wins the pollution tie-break; A1's speed advantage does not outweigh
pervasive signature pollution under the adopted rubric. The cycle
leak is published as the known limitation (AC-V1-14).
