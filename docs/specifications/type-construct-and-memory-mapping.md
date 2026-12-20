# Java.TO.Rust — Type, Construct, and Memory Mapping (Tasks 5–8)

Normative for v1 unless marked OD (unresolved decision, see roadmap).

## 1. Primitive type mapping (Task 5)

| Java | Rust (v1) | Semantics preserved / adjusted |
|---|---|---|
| `boolean` | `bool` | exact |
| `byte` | `i8` (+ wrapping ops) | exact; signedness preserved |
| `short` | `i16` | exact |
| `int` | `i32` | overflow: Java wraps; Rust debug panics ⇒ `wrapping_*` everywhere (OD-09) |
| `long` | `i64` | same wrapping rule |
| `char` | `u16` newtype `JavaChar` (OD-03) | Java `char` is a UTF-16 *code unit*, not a scalar; `char` cannot hold Rust `char` for lone surrogates. Arithmetic/comparisons are `u16` ops |
| `float` | `f32` | IEEE-754 with Java NaN/string-conversion differences flagged; no FMA contraction in generated code |
| `double` | `f64` | same |
| `void` | `()` | statements only |

Float-to-int conversions inherit Java truncation/saturation/NaN→0 rules
via runtime helpers in `java_compat`, not `as` casts (Rust `as` saturates
too, but NaN handling and overflow cases must be verified per-op, not assumed).

## 2. Reference and library core types (Tasks 5, 9 summary)

| Java | Rust (v1) | Notes |
|---|---|---|
| `String` | `String` backing (OD-03 open) | Immutable value. **Gate 0-R (X-08):** every Tier-1 index-based API operates on a UTF-16 view via `java_compat` helpers (`encode_utf16` units; `length()` = UTF-16 unit count; `charAt` returns `JavaChar` even for surrogate halves; `String.hashCode` over UTF-16 units exactly). Results that would split a surrogate pair producing unpaired surrogates cannot be represented in Rust `String` — declared v1 limitation, corpus-excluded, never silent. OD-03 may still switch backing to a UTF-16 wrapper; index *semantics* here are normative either way |
| `StringBuilder` | `String` + compat wrapper | Supported (Tier-1 inventory S-01, acceptance §1.3) |
| `StringBuffer` | — | **Excluded-diagnosed in v1 (Gate 0-R3, F-R2R-10):** absent from the frozen Tier-1 inventory; its synchronized semantics are outside the v1 single-threaded scope. Diagnostic `JTR-E0400s` (unsupported API) — no silent support commitment |
| Boxed `Integer/Long/…` | inner primitive, `Option<>` for null | Unboxing NPE ⇒ explicit null-check panic-equivalent diagnostic path (Task 8) |
| `Object` | `java_compat::JavaObject` handle (OD-02 model-dependent) | `equals/hashCode/toString` dispatch per §4 |
| arrays `T[]` | runtime `JavaArray<T>` object wrapping `Vec<T>` storage (OD-08 storage detail open) | **Gate 0-R:** Java arrays are identity-bearing objects — the wrapper carries identity, length, `clone()`, and partial multi-dim rows (`null` sub-arrays legal). Covariant assignment to supertype arrays is translated *with* a runtime store check reproducing `ArrayStoreException` where elements are heap handles; where the element representation cannot support the check soundly, `semantic` diagnoses instead of emitting unsound Rust |
| enums | Rust `enum` (+ ordinal/name helpers) | `switch` over enum, `values()`, `valueOf()` in compat |
| `java.lang.Math` | `f64`/`i64` std + wrappers | `random()` excluded from differential corpus (nondeterministic) |

## 3. Null (Task 5/8 boundary)

Java `null` is pervasive; Rust has no null references. Policy:

- Reference *values* become `Option<Handle>` under OD-02 models, or
  plain handles + validity bit under arena model. Either way, **every
  dereference in generated code is either statically proven non-null or
  goes through a checked access that reproduces Java NPE behavior**
  (G0R-D4 hybrid: checked `Result` return inside catchable scopes per
  §7.1; panic with Java-style message only where uncatchable).
- `@NonNull`-style annotations are *not* trusted in v1 (no annotation
  processing); nullability is a runtime property.
- Cost acknowledged: generated code is heavier than hand-written Rust.
  Optimizing this away is a v2 flow-analysis project, gated by tests.

## 4. Classes, interfaces, inheritance, dispatch (Task 6)

Java: nominal single class inheritance + multiple interface inheritance,
virtual dispatch, `super` calls, abstract classes/methods, `final`
classes/methods, sealed hierarchies (Java 17+), static hiding (not
overriding), interface default methods, `instanceof` + pattern matching
(Java 16+, subset).

Rust translation strategy (v1):

1. **Interface → trait.** Method signatures become trait methods; default
   methods become default trait implementations. Marker interfaces →
   empty traits.
2. **Class → struct + trait impls.** Fields in struct; methods as inherent
   impls where the class is concrete and final, or trait impls where
   dynamically dispatched.
3. **Inheritance by composition + delegation (Gate 0-R decision
   G0R-D3; OD-05 closed — X-12 resolution).** `class B extends A` →
   `struct B { super_: A, own... }` (**embedded** super-field; flattened
   layout rejected) plus delegation impls for inherited virtual methods.
   `super.m()` → direct call to `A`'s implementation (call kind marked in
   IR), bypassing `B`'s override — always distinguished from `this.m()`.
   Virtual invocation through an erased handle goes through generated
   **dispatch tables** keyed by IR `type_id` (§4.9) — delegation alone
   does not define how `B`-as-`A` is invoked.
4. **Abstract class** → trait with required methods + provided struct
   fields pattern, or sealed trait (below). **Final class** → struct,
   never a trait object target. **Sealed class** → Rust trait with a
   private supertrait (sealed-trait idiom), permitted implementors = the
   declared `permits` list; anything else is a semantic diagnostic.
5. **`instanceof`/casts** → downcast checks against the model's handle
   type tag (arena: type id in slab entry; Rc model: `Any`-ish RTTI or
   generated `type_tag()` method). Checked downcast failure reproduces
   `ClassCastException` per Task 8.
6. **Static methods/fields** → free functions / statics in module.
   Java "interface static" and constant (`static final` primitive/String)
   → Rust `const`.
7. **Constructors** → `new_*` associated functions (multiple constructors
   ⇒ multiple `new` names, e.g. `new`, `new_with_x` sanitization table).
   Constructor chaining `this(...)`/`super(...)` preserved as calls before
   field initializers — order is observable (side effects) and normative.
8. **Generics.** Java generics are erased; bounds/wildcards are compile-time
   only. Rust generics are monomorphized. v1 mapping:
   - Type parameters with bounds → Rust generic params with trait bounds
     derived from the *interface* mapping of bound types. Unbounded `T` →
     unconstrained `T` if erased semantics are preserved by never
     reflecting on `T`; where `T` must be used as `Object` (e.g. stored in
     `ArrayList<T>`), the OD-02 handle representation applies.
   - Wildcards **Gate 0-R:** `? extends U` → generic param bounded by
     `U`'s trait (v1 included); `? super U` → **diagnosed unsupported in
     v1** (`JTR-E0200s`, catalog-explicit — the former "`&mut U`-shaped"
     half-specification is retired; full variance is a v2 FEAT).
   - Raw types → `Object`-handle parameterization + diagnostic note.
   - soundness rule: generated generic code must not *rely* on erasure
     coincidences Java permits but Rust rejects (heap-pollution cases) —
     `semantic` flags heap-pollution-prone usage as unsupported in v1.

9. **Dispatch tables (Gate 0-R, memory review §4).** Every concrete type
   gets a runtime `type_id` (IR). For each non-final type with virtual
   methods, `translator` generates a dispatch table: `type_id → vtable`
   of method function pointers (including synthetic bridges, IR §4).
   Calls through supertype/interface-typed handles load the receiver's
   `type_id` and jump through the supertype's table layout (prefix-shared
   with subclass tables); `instanceof`/casts (§4.5) test `type_id`
   against the target and its supertype closure. Final-type receivers
   and static calls bypass tables. **Generic methods (Gate 0-R2):**
   table slots use erased signatures only; call-site type arguments
   (IR `call.type_args`) select the monomorphization, bridges adapt
   erased↔generic signatures — no live type parameters in table entries.
   This mechanism is model-independent
   (arena ids or Rc type-tags both feed it) and is a required Gate 5/6
   design artifact — its absence was audit F-CRIT-03(b).

## 5. Object identity — investigation (Task 7)

Java identity facts that translation must reproduce:

- `==` on references compares identity, not state; `equals()` defaults to
  identity but is overridable; `hashCode()` must be consistent with
  `equals()` (contract, not guarantee — violation is a Java bug we do not
  repair).
- Identity must survive aliasing: two variables may denote one object;
  mutation through one is visible through the other.
- Cycles are legal and collectable by GC; finalizers/`Cleaner` can
  resurrect objects (v1: **unsupported**, diagnostic).
- `System.identityHashCode`, weak/soft references, `ReferenceQueue`: v2 or
  unsupported (weak refs need ephemeron-like semantics Rust cannot give
  cheaply; documented limitation).

## 6. Memory management options — investigation (Task 7)

| Criterion | A. Typed arena/heap indices | B. `Rc<RefCell<T>>` | C. Pure ownership (Box) subset-only |
|---|---|---|---|
| Cycles | **A1: leak** (slab never frees); A2 tracing collection is v2 research* | **leak** (count never 0) | no cycles expressible |
| Identity | `ObjectId` equality — exact | `Rc::ptr_eq` — exact | by move — **no aliasing**: fails general Java |
| Aliasing/mutation | via heap borrow (friction: can't hold field ref across call) | `RefCell` runtime borrow panic risk | n/a |
| Signature pollution | high (`&mut Heap` everywhere) | low (handle cloned) | low |
| Multi-thread future | needs locking/epoch design | `Rc` not `Send`; `Arc<Mutex>` variant costlier | best |
| Generated-code readability | poor | good | best |

\* Arena reclamation itself needs a tracing story (mark from roots) or a
generational scheme — a mini-GC inside `java_compat`. Scoped-slab (arena
freed at program end, leak-till-exit) is a legitimate v1 simplification:
Java programs in the corpus are short-lived; observable difference is
memory footprint, not semantics, *except* programs that allocate unboundedly
in loops — corpus must include one such case to measure.

**Recommendation (Gate 0-R, split per `memory-model-feasibility-review.md`):**
Gate 1 prototypes **A1** (leak-till-exit slab) and **B** (`Rc<RefCell>`)
against: cyclic graph, shared-mutable alias, *reentrant mutation during
calls*, *virtual dispatch through supertype/interface references*
(§4.9 tables), *covariant array store*, *unbounded-allocation loop*
(measures the leak divergence below), *exception cause cycles*, deep/
recursive structures. Score on pre-declared metrics: differential pass
rate by case class, spurious-panic count (B-specific risk), generated
signature pollution. **Gate 1 performance-baseline requirements
(preserved Gate 0-R2; measured by the prototype, values not claimed in
advance):** (1) string UTF-16 helper allocations per operation;
(2) dispatch-table overhead on supertype-call cases; (3) generic-method
dispatch performance (erased-slot + bridge cost); (4) reentrancy panic
rates on the reentrant-mutation cases. All four are required prototype
outputs feeding the OD-02 decision record. **A2** (arena + tracing GC) is **not** a v1
candidate: precise roots require frame-slot materialization in generated
code and conservative scanning needs `unsafe` (banned, pipeline §6) —
v2 research track, kept open by IR reference-slot flags. Option C
rejected as general model (v2 local optimization only).
**Known limitation (either A1 or B):** cyclic/unbounded allocation leaks
where Java GC would reclaim; programs allocating unboundedly in loops
may exhaust memory. Declared user-visibly (AC-V1-14 measuring case),
never silent.

## 7. Exceptions and control flow (Task 8)

### 7.1 Exception model

Java hierarchy: `Throwable → Exception/Error`; checked vs unchecked is a
compile-time discipline on `Exception` subclasses.

v1 design (OD-04):
- Checked exceptions declared in `throws` ⇒ function returns
  `Result<T, Box<dyn JavaThrowable>>` (or a generated per-hierarchy enum —
  see OD-04) and propagates with `?` *plus* catch-matching at each
  `try` site. `semantic` verifies catch coverage exactly as `javac` does
  (unreachable catch = diagnostic; uncaught checked = diagnostic).
- Unchecked (**Gate 0-R decision G0R-D4 — X-05 resolution; OD-04 leaves
  only the error-type shape open**): `semantic` annotates every try scope
  with the exception types its catches can observe. Declared/caught
  exceptions → `Result` channel. VM-thrown (`NullPointerException`,
  `ArrayIndexOutOfBoundsException`, `ClassCastException`, …) inside a
  catchable scope → explicit check + `Result` return so the Java `catch`
  fires identically; outside any catchable scope → panic permitted.
  Owner: `semantic` (annotation) → `translator` (lowering). Spec rule
  unchanged: **if Java code can observe the difference, we must not panic.**
- `throw`, `try/catch/finally`, multi-catch, precise rethrow, suppressed
  exceptions from try-with-resources: desugared in IR (§4 of IR doc) —
  try-with-resources is **explicit close + bookkeeping in IR**
  (normative); `Drop`-based lowering allowed only where close-order/
  suppression equivalence is proven (X-04 resolution).
  `finally` executes on every path incl. return/break/continue through it
  (IR lowering duplicates/guards the finally block — no Rust equivalent).
- `assert`: enabled/disabled by `-ea` flag ⇒ CLI flag `--java-assertions`;
  default off (matching `java` default), `AssertionError` per model above.
- Stack traces: Java traces are observable strings. v1: `Throwable` carries
  captured Java-style frames (method names from IR spans); exact format
  fidelity is *not* a v1 acceptance item — presence/type/message are.

### 7.2 Control flow

Structured constructs map directly (`if/while/do/for/switch`). Normative
watch-points: fall-through in classic `switch` (→ loop+match-state
lowering or diagnostic if beyond subset), labeled break/continue (→
labeled loops; deep nesting beyond Rust label limits diagnosed),
`return` inside `finally` (Java permits, swallows exceptions — IR must
reproduce, with diagnostic warning), ternary/short-circuit evaluation
order, compound assignment side effects evaluated once, string `+`
evaluation order (left-to-right, desugared §IR).

## 8. Concurrency (boundary statement)

`synchronized`, `volatile`, `Thread`, `wait/notify`, concurrent collections:
**excluded from v1 subset** — `semantic` emits unsupported diagnostics.
Rationale: Java monitor semantics (reentrancy, ownership, `wait` releasing
monitor) have no faithful cheap Rust mapping; a wrong mapping is worse
than rejection. v2 design (`Arc<Mutex<..>>` + explicit monitor objects,
scoped threads) is a roadmap item requiring its own threat/semantics review.
Single-threaded restrictions also remove data-race questions from OD-02 v1.
