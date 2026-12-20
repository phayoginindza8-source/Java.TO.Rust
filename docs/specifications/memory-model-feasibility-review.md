# Java.TO.Rust — Memory-Model Feasibility Review (Audit 3)

Baseline: `type-construct-and-memory-mapping.md` §3 (null), §4 (dispatch),
§5 (identity), §6 (options A/B/C), §7 (exceptions);
`gate-0-architecture-report.md` §4.3. No strategy is selected here —
trade-offs documented, OD-02 stays open. No performance figures are
asserted (none measured); costs named are qualitative cost *drivers* to
be measured by the Gate 1 prototype and later benchmarks.

## 1. Requirements Java imposes (verified facts about Java semantics)

Identity (`==` ≠ `equals`), aliasing with visible mutation, legal cycles,
null everywhere-nullable, arrays as identity-bearing objects (with
covariant-store checks), virtual dispatch through supertype references,
exception objects with cause chains (cycles via `initCause`), observable
construction/initialization order, try-with-resources close obligations.
Finalizers/resurrection and weak references: excluded v1 (types §5) —
a declared limitation, not a modeling problem to solve now.

## 2. Strategies compared

| Criterion | A1. Arena, leak-till-exit slab | A2. Arena + tracing GC | B. `Rc<RefCell<T>>` handles | D. `Arc<Mutex<T>>` (v2-thread shape) |
|---|---|---|---|---|
| Identity | `ObjectId` — exact | exact | `Rc::ptr_eq` — exact | `Arc::ptr_eq` — exact |
| Aliasing/mutation | via heap lookups; can't hold field ref across calls (heap-borrow friction) | same + write barriers | `RefCell` borrow: legal Java reentrant patterns (`a.m(a.n())`, callbacks mutating during iteration) can panic spuriously | locks; same callback hazards + deadlock surface |
| Cycles | leak (slab never frees in A1) | collectable *iff* roots enumerable | leak (refcount never reaches 0) | leak |
| Root enumeration | not needed (A1) | **precise roots required**: every local/static/field/in-flight slot. Generated code has no stack scanning; conservative GC needs `unsafe`/ffi tricks — banned v1 (pipeline §6). Feasible only if translator materializes frame/root slots — a design Gate 0 never specifies | not needed | not needed |
| Virtual dispatch | needs generated type-id→fn-pointer tables (or per-type enum wrappers) | same | same, unless `dyn Trait` objects (heterogeneous collections then need `Rc<dyn …>` upcasting care) | same |
| Arrays | heap-allocated `JavaArray` object: identity/length/partial rows natural | same | `Rc<RefCell<Vec<…>>>` wrapper needed for identity; raw `Vec` loses it | same + locking per access |
| Null | `Option<ObjectId>` or slab-occupied-bit (types §3): validity-bit conflates null with freed/dangling — A1 has no freed state, so workable; A2 must distinguish | same | `Option<Rc<…>>` clean | clean |
| Exceptions | exception objects in slab; cause cycles leak (A1) / traced (A2); stack frames need registration if traces required beyond names (types §7.1) | same | cause cycles leak; panic payloads lose frames | same |
| Cleanup/finalization | none (excluded); try-with-resources via explicit close calls (IR desugaring) — Drop-based RAII mapping in Gate report §4.4 conflicts (X-04) | same | `Drop` on last `Rc` runs at refcount-zero: timing differs from both Java GC and close-order; close() throwing has no channel in Drop | same |
| Multithreading future | `&mut Heap` single-threaded; needs lock/epoch redesign | hardest (collector threading) | `Rc` is `!Send`: thread support = type-system-wide change to D | designed for it, at per-access lock cost |
| Cost drivers (unmeasured) | bounds checks, heap-context threading, no inlining across heap calls | + tracing pauses, write barriers | refcount atomics avoided (`Rc`), but `RefCell` checks + clone-heavy handle passing | atomic refcounts + mutex contention |

## 3. Feasibility judgments

- **A1 (leak slab) — feasible for v1**, with one declared semantic
  divergence: programs allocating unboundedly in loops exhaust memory
  where Java GC sustains them (types §6 footnote). Audit position: this
  must appear as a user-visible known limitation + a corpus case that
  demonstrates/quantifies the divergence class (not a pass/fail timing
  test), because silent OOM-abort is observable behavior change.
  Signature pollution (`&mut Heap` everywhere) is real but mechanical;
  generated code readability is poor — acceptable for v1 per Gate report
  §4.3 reasoning, *if* dispatch tables are designed (below).
- **A2 (tracing GC) — not v1-feasible on current specs.** The blocker is
  not the collector algorithm; it is root enumeration in generated code
  without `unsafe`. It becomes feasible only with a translator design in
  which all Java-reference locals are explicit frame slots — i.e. a
  different generated-code shape than types §4 implies. Classify as v2
  research track; keep the door open cheaply: IR reference-slot flags +
  type-id descriptors (see `ir-capability-gap-analysis.md`).
- **B (`Rc<RefCell>`) — feasible for v1**, divergent on cycles (leak —
  same class as A1) and on reentrant-borrow panics (a *correctness*
  divergence, worse than a memory divergence: legal Java aborts).
  Mitigation is a translator discipline (extract-then-call, never hold
  borrows across user code) that Gate 0 does not yet specify — flag as
  Gate 6 precondition if B is chosen. Readable generated code is B's
  genuine advantage (types §6 table is fair here).
- **D — v2 only**, paired with the concurrency subset (OD-11 exclusion
  stands for v1). Choosing B in v1 forecloses D without a generated-code
  type migration; choosing A1 likewise. This lock-in cost belongs in
  OD-02's decision record explicitly.

## 4. The dispatch mechanism Gate 0 omits (both A and B)

When a variable of supertype `A` holds a `B` instance, Java dispatches
virtually. Types §4.3 proposes delegation traits for *inheritance*, but
invocation through an erased handle needs one of: (i) generated dispatch
tables keyed by runtime type-id storing method function pointers (works
for A1/A2/B; tables are per-type, generated from IR type-ids);
(ii) `dyn` trait objects (B/D-flavored; fights heap-erasure and generic
methods — trait objects cannot have generic methods); (iii) closed
enum wrappers per hierarchy (fails open-ended user hierarchies).
**This mechanism — not allocation — is where OD-02 prototypes will
actually differ in difficulty**, and Gate 1's prototype cases must
include: dispatch through supertype var, interface dispatch, generic
supertype, `super.` calls under override, default-interface-method
conflicts. Cost driver, unmeasured: table dispatch + heap indirection in
A1/B vs. direct calls in Java — enters benchmark spec later.

## 5. Recommendation (not a selection)

1. Gate 1 prototypes **A1 and B** over the expanded case list (§4 cases +
   cyclic graph, shared-mutable alias, reentrant mutation, covariant
   array store, unbounded-allocation loop, exception cause cycle);
   score on pre-declared metrics: differential pass/fail by case class,
   spurious-panic count, signature-pollution count, generated LOC/shape.
2. IR insurance now: reference-slot flags, type-ids, array-identity type
   wrapper in translator types. Tracing GC (A2) and Arc-threads (D)
   remain v2-available; neither is promised.
3. Whichever wins, declare its divergence class (leak vs. borrow-panic
   risk) in the v1 known-limitations report format (acceptance §4 waivers).

*OD-02 remains unresolved by design. No implementation exists; Gate 1 has
not started.*

**Gate 0-R disposition (appended):** §5 recommendations adopted —
expanded OD-02 cases + metrics in types §6/roadmap; IR slot flags +
type-ids added (IR doc §4); dispatch tables specified (types §4.9);
array identity wrapper adopted (types §2); leak divergence declared with
AC-V1-14 measuring case. No model selected; A2 remains v2 research.
