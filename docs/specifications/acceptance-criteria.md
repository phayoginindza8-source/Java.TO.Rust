# Java.TO.Rust — Acceptance Criteria (Task 15)

Measurable = counted over a frozen corpus with a declared feature catalog.
Percentages without a denominator are not criteria; every % below names
its denominator. **Gate 0-R: v1 denominators and thresholds below are frozen**
(no † on any v1 criterion; v2 † in §3 remain proposed by design, to be
ratified at v2 gates). Changing any v1 value requires a recorded decision + corpus
re-freeze; Gate 1 may *add* corpus cases (denominators only named as
minimums) but may not lower thresholds.

## 1. The v1 subset catalog (denominator definition, frozen Gate 0-R)

Included features (IDs used in diagnostics `feature?` field and corpus
manifests). Each included feature requires **≥3 corpus cases** (basic/
classes/collections as appropriate), all passing for AC-V1-1b:

| ID | Feature |
|---|---|
| L-01 | packages/imports, top-level classes, fields/methods/constructors, static nested classes |
| L-02 | interfaces incl. default methods, multiple interface implementation |
| L-03 | single inheritance, override, `super` calls/chaining, abstract/final, sealed basics |
| L-04 | enums (plain constants only in v1 — bodied constants diagnosed, IR doc rule 9; ordinal switch, `values/valueOf`) |
| L-05 | generics: type params + bounds, generic methods, `? extends` wildcards, raw types (warning) |
| L-06 | literals (incl. text blocks), operators full precedence, promotion, string `+`, compound assignment |
| L-07 | control flow: if/loops/labeled break-continue, switch arrow + colon fall-through, arrow switch expressions with `yield` (constant/enum labels) |
| L-08 | try/catch/finally/multi-catch/try-with-resources, precise rethrow (subset), suppressed exceptions |
| L-09 | assertions (`--java-assertions` flag), casts, `instanceof` incl. pattern variable |
| L-10 | arrays: creation (incl. multi-dim partial), access, initializer, `length`, `clone`, covariant store check |
| L-11 | initialization order: static/instance blocks, field inits, ctor chaining |
| S-01 | stdlib: `Object`, `String`, `StringBuilder`, `CharSequence` (§1.3) — **≥3 differential cases for the group collectively** (Gate 0-R4: per-method coverage is AC-V1-13's denominator) |
| S-02 | stdlib: wrappers, `Math`, `System`, `PrintStream` — **≥3 differential cases for the group collectively** (Gate 0-R3: not per wrapper class; per-method coverage is AC-V1-13's denominator). Nondeterministic members `Math.random()` and `System.currentTimeMillis()` are differential-excluded (unit-tested only); seeded `java.util.Random` is S-08 and remains differential-eligible |
| S-03 | stdlib: framework interfaces `Iterable/Iterator/Collection/List/Map/Set/Comparable` (§1.3 ops) — ≥3 differential cases via impls |
| S-04 | stdlib: `ArrayList` — ≥3 differential cases |
| S-05 | stdlib: `HashMap`, `HashSet` — ≥3 differential cases each (iteration-order-insensitive assertions) |
| S-06 | stdlib: `Arrays`, `Collections` utilities — ≥3 differential cases |
| S-07 | stdlib: `Objects`, `Optional` (basic ops §1.3) — ≥3 differential cases |
| S-08 | stdlib: `Random` (seeded algorithm replica) — ≥3 seeded differential cases |

Excluded features (diagnostic required; each ≥1 `tests/advanced` case with
exact expected code — AC-V1-4): lambdas & method references, streams,
records, anonymous classes, **non-static inner classes**, pattern switch,
annotations beyond whitelist (`@Override`,`@Deprecated`,`@SuppressWarnings`
ignored-with-note), `? super` wildcards, concurrency/monitors/`Thread`,
reflection (incl. `getClass()` semantics; `.class` literal diagnosed),
serialization, JNI/native, finalizers/weak refs, JPMS services/
`requires transitive`, binary-jar dependencies, test-source translation
(separate invocation, v1.1 candidate).

### 1.3 Tier-1 method-level inventory (frozen; anything unlisted diagnoses)

- `Object`: `toString`*, `equals`*, `hashCode`* (*dispatch semantics;
  `getClass/clone/finalize` excluded-diagnosed)
- `String`: ctors `()`, `(String)`, `(char[])`, `(StringBuilder)`;
  `length,isEmpty,charAt,substring×2,indexOf(String),indexOf(String,int),
  contains,startsWith×2,endsWith,equals,equalsIgnoreCase,compareTo,
  compareToIgnoreCase,toLowerCase(),toUpperCase(),trim,replace ×2,
  valueOf(int,long,double,boolean,Object),join`
- `StringBuilder`: ctors `(),(String),(int)`; `append×8 (String,StringBuilder,
  char[],char,int,long,boolean,Object)` *(Gate 0-R2: was "×7", lists 8)*,
  `length,capacity,charAt,setCharAt,substring,toString,reverse`
- `Math`: `abs×4,max×4,min×4,sqrt,pow,floor,ceil,round(double/float),random`
  (random: supported, differential-excluded as nondeterministic)
- Wrappers (`Integer,Long,Double,Float,Boolean,Character,Byte,Short`):
  `valueOf(primitive/String),<primitive>Value,parseInt/parseLong/parseDouble,
  toString(primitive),equals,hashCode,compare`
- `System`: `out,err` (PrintStream §below), `lineSeparator(),currentTimeMillis`
  (differential-excluded), `exit(int)`
- `PrintStream`: `print/println` overloads for `String,int,long,double,
  boolean,Object,char` (printf/format excluded)
- Framework interfaces (Gate 0-R2 explicit ops; anything else on these
  interfaces — `toArray`, bulk ops `containsAll/addAll/removeAll/retainAll`,
  `List.subList/sort`, `Map.getOrDefault/putIfAbsent/compute*` — is
  **excluded-diagnosed** in v1):
  `Iterable.iterator`;
  `Iterator{hasNext,next,remove}` — `remove` **supported** on ArrayList,
  HashSet, HashMap iterators (removes last returned element; otherwise
  `IllegalStateException`, per Java) *(was "remove?*")*;
  `Collection{size,isEmpty,contains,add,remove(Object),clear,iterator}`;
  `List{get,set,add(int,E),remove(int),indexOf,lastIndexOf}` (+ Collection ops);
  `Map{put,get,remove,containsKey,containsValue,keySet,values,entrySet,
  size,isEmpty,clear}` (+ `Map.Entry{getKey,getValue}`);
  `Set` = Collection ops with Set-contract `equals/hashCode`;
  `Comparable.compareTo`
- `ArrayList`: ctors `(),(int),(Collection)`; `add,add(int,E),get,set,
  remove(int),remove(Object),contains,size,isEmpty,clear,indexOf,lastIndexOf,iterator`
- `HashMap`: `put,get,containsKey,containsValue,remove,keySet,values,
  entrySet,size,isEmpty,clear` (+ `Map.Entry` accessors)
- `HashSet`: `add,remove,contains,size,isEmpty,clear,iterator`
- `Arrays`: `asList,copyOf,equals(int[]/Object[]),sort(int[]/Object[]),toString(int[])`
  — **only these array forms are supported in v1**; other primitive-array
  overloads (`long[]`, `double[]`, …) are excluded-diagnosed (Gate 0-R2 statement)
- `Collections`: `sort,reverse,singletonList,emptyList,unmodifiableList,
  max,min,fill`
- `Objects`: `equals,hashCode,requireNonNull,toString`
- `Optional`: `of,ofNullable,empty,get,isPresent,orElse` (map/flatMap excluded v1)
- `Random`: ctors `(),(long)`, `nextInt×2,nextLong,nextDouble,nextBoolean`
  (algorithm replicated exactly — seeded differential enabled)
- `Comparable.compareTo`, `CharSequence{length,charAt,subSequence}` via String/SB

## 1.4 Corpus minimums (frozen denominators)

`tests/basic` ≥40 cases · `tests/classes` ≥40 · `tests/collections` ≥40 ·
`tests/advanced` ≥1 per excluded feature above (≥15) · `examples/` ≥4 pairs.
Case-splitting trivially identical inputs does not count toward minimums:
each counted case must exercise a distinct §1/§1.3 feature or combination
recorded in its manifest.

## 2. v1 criteria (Functional Build)

| ID | Criterion | Threshold |
|---|---|---|
| AC-V1-1 | Corpus cases (§1.4 minimums) translated with **zero error diagnostics** (warnings allowed, listed) | 100% basic; ≥95% classes; ≥90% collections |
| AC-V1-1b | Feature coverage: every §1 included feature (L-01…L-11) has ≥3 passing cases; every stdlib group in the §1 S-01…S-08 rows has ≥3 differential cases (S-02 collectively per §1 row; nondeterministic members per §1.3 notes) | 100% of features |
| AC-V1-2 | Differential pass (L2) over seeded cases. Normalization **pre-registered per case before first run**; oracle-absent runs count as SKIP, reported separately, never in denominator. **Normalization-share rule (Gate 0-R2, F-R2-05):** the normalization registry is reviewed at Gate 7 exit; if pre-registered-normalized cases exceed **10%** of non-SKIP differential cases, AC-V1-2 cannot pass clean — release requires either shrinking the registry below 10% or a published waiver (§4) naming the excess entries. Normalized cases are always reported as their own line, never folded into the pass denominator or numerator | ≥98% of non-SKIP, non-pre-registered-normalized cases; normalized share ≤10% (exactly 10% passes; "exceed" = strictly greater, Gate 0-R3) or waiver published |
| AC-V1-3 | **G0R-D1 (X-07):** `cargo check` passes for 100% of zero-diagnostic modules; `cargo build` passes for 100% of zero-diagnostic binary targets (L1) | 100% / 100% |
| AC-V1-4 | Unsupported-feature honesty: each `tests/advanced` case (≥1 per excluded feature) produces the **exact** catalogued diagnostic code; plus AST node-kind inventory audit (every parsed kind translated or diagnosed) | 100%; 0 silent acceptances; 0 panics |
| AC-V1-5 | Exit-code contract (`diagnostics-verification-and-security.md` §7) honored in CLI tests | 100% |
| AC-V1-6 | IR goldens stable: any golden change requires a linked change record (commit/decision id) in the same change | 0 unlinked diffs |
| AC-V1-7 | Numeric fidelity suite passes differentially. Edge list: `MIN/-1`, shift distances ≥ width, int overflow in all ops, float→int NaN/saturation, char arithmetic, promotion in compound assignment | 100% |
| AC-V1-8 | Robustness: fuzz/mutation runs — CI ≥10,000 cases/cycle, release ≥100,000 — zero panics, zero hangs (>10s/case), zero cap breaches without diagnostic | 0 crashes |
| AC-V1-9 | `examples/` golden Rust trees match byte-for-byte (toolchain versions pinned) | 100% |
| AC-V1-10 | Security corpus (caps frozen in `diagnostics-verification-and-security.md` §6): path-escape (incl. symlink), cap-boundary (8 MiB file, 512 depth, 20k files), hostile manifest (XXE/entity, dynamic Gradle), output-overlap cases all rejected with diagnostics; structural test asserts no execution APIs outside `verifier` | 100% of enumerated security cases |
| AC-V1-11 | Determinism: translating any corpus project twice yields byte-identical output trees (pipeline §5) | 100% |
| AC-V1-12 | Semantic suites: initialization order (L-11), identity/aliasing/`equals-hashCode`, exception cleanup (finally/suppression/try-with-resources order), switch/yield cases — yield in try with normal finally, finally-yield overriding try-yield, finally-throw overriding pending yield, yield only in finally, yield crossing loop+try/finally, and yield inside a nested statement switch producing the outer switch expression's value (Gate 0-R4/C1) — differential-pass | 100% of suite cases |
| AC-V1-13 | Tier-1 inventory coverage: every §1.3 method has ≥1 unit/integration test proving mapped behavior or exact unsupported diagnostic from compat tables | 100% of inventoried methods |
| AC-V1-14 | Build handling: Maven single- + multi-module fixture generates workspace passing AC-V1-3; directory-scan fixture translates; unbounded-allocation loop case reproduces the declared leak known-limitation (documented divergence, not counted pass/fail) | fixtures pass; limitation published |

## 3. v2 criteria (Finished Build)

| ID | Criterion | Threshold |
|---|---|---|
| AC-V2-1 | Subset expanded: Tier-2 stdlib + lambdas/streams subset + records + pattern features each with corpus + differential backing | catalog v2 items 100% (same honesty rule) |
| AC-V2-2 | Large-project support: ≥3 real-world multi-module projects (agreed list, licensed) translated; L1 pass on 100% zero-diagnostic modules; manual-intervention report published per project | projects meet published budget† (e.g. ≤5% declarations need hand edits) |
| AC-V2-3 | Gradle declarative fidelity + sandboxed resolution design reviewed & implemented per OD-06 outcome | agreed Gradle corpus ≥95%† dependency-model accuracy |
| AC-V2-4 | Concurrency subset (`synchronized`→monitor model, common concurrent collections) with thread differential tests (deterministic interleavings) | subset catalog pass; *documented* non-goals remain diagnosed |
| AC-V2-5 | Differential coverage: L2 over full corpus incl. advanced; normalization catalog reviewed (shrinking list) | ≥99%† pass |
| AC-V2-6 | Performance sanity: translation throughput & generated-code runtime within agreed envelope vs Java baseline on benchmark cases (same machine, recorded) | envelope ratified at v2 Gate † |
| AC-V2-7 | Security re-audit incl. sandbox escape tests and dependency-supply-chain review | 0 critical findings open |

## 4. How criteria gate releases

A release cannot claim v1/v2 while any criterion of that tier is red
without a published waiver listing the gap as a *known limitation* in the
generated report format — waivers are user-visible, machine-readable, and
time-boxed to the next minor release.
