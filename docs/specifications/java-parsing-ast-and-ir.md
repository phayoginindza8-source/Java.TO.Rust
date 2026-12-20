# Java.TO.Rust — Parsing, AST, and Intermediate Representation (Tasks 3, 4)

## 1. Parser engine decision (OD-01)

| Option | Strengths | Costs/risks | Verdict |
|---|---|---|---|
| `tree-sitter-java` + adapter | Error-tolerant CST, spans, incremental; recovery built in | CST→AST adapter to maintain; grammar version pinning | **Recommended; Gate 1 spike validates** |
| Hand-written recursive descent | Full control of AST/diagnostics | Largest v1 work item; recovery hand-rolled | Fallback if spike fails |
| JavaParser / ANTLR via JVM/codegen | Mature Java grammars | JVM or generation step inside Rust binary; violates self-containment (Task 14) | Rejected for v1 |

Spike exit criteria (Gate 1): adapter covers 100% of the v1 subset catalog
syntactically; malformed-input recovery produces partial ASTs for ≥95% of
corpus error cases; no CST-shape surprises requiring parser forks.

Resource caps regardless of engine (Task 14): max file size, max nesting
depth (adapter recursion converted to explicit stack or depth check),
max total nodes; breach ⇒ diagnostic, not crash.

## 2. Two-level syntax representation

- **CST** (parser-native, if tree-sitter): retained only inside
  `java_parser`; never crosses the crate boundary.
- **JavaAst** (crate boundary type): source-faithful, *untyped* AST.
  Every node: `kind`, `span` (file id + byte range + line/col), child
  nodes. Concrete syntax choices Java forces (block vs expression switch,
  explicit `this.`) are preserved here and normalized in IR.

```text
JavaAst file: package?, imports[], type_decls[], module_decl? (JPMS, Gate 0-R)
TypeDecl: class | interface | enum | record (parse-only v1: semantic diagnoses JTR-E02xx) |
          annotation_type (parse-only v1: whitelist-or-diagnose)
ClassDecl: modifiers, annotations[], extends?, implements[]/permits[], type_params[], members[]
Member: field | method | constructor | initializer_block(static|instance) | nested_type
Expr: literal | name | qualified_name | call | new | anonymous_class (v1: diagnosed) |
      inner_class_new (v1: diagnosed) | cast | binary | unary | ternary |
      assign | compound_assign | inc_dec{op: inc|dec, prefix: bool} |
      instanceof(pattern?) | array_create | array_access | array_initializer |
      class_literal | lambda (v2) | method_ref (v2) |
      switch_expr{selector, arms: SwitchArm[]} (v1 arrow-form only) | …
Stmt: block | if | while | do_while | for | for_each |
      switch{selector, form: colon|arrow, arms: SwitchArm[]} | yield{value: Expr} | return |
      throw | try | break/continue(label?) | synchronized (v1: node kept, semantic diagnoses) | …
SwitchArm{ labels: SwitchLabel[], body: ColonBody{stmts[]}   # colon: statement switch only
                                 | ArrowExpr{expr} | ArrowBlock{stmts[]} | ArrowThrow{expr} }
SwitchLabel = ConstLabel{expr} | EnumConstLabel{name} | DefaultLabel
            | PatternLabel{pattern: Unsupported, guard?: Expr}   # Gate 0-R4: AST diagnostic placeholder only
Annotations on decls/members/params: name + args (Gate 0-R; whitelist enforced semantically)
```

Node identity: stable `NodeId` per file, assigned in source order at parse
time. The semantic stage keys resolved types/symbols by `(FileId, NodeId)`;
IR nodes carry the originating id for traceability in diagnostics and
snapshot tests. **Stability policy (Gate 0-R, audit §6):** NodeId is a
diagnostic/traceability key only — insertions renumber downstream nodes,
so golden files and any future incremental caches must not treat raw
NodeId as a persistent identity across edits (cache keys: content hash /
structural path, decided with incremental design in v2.2). Spans:
`{file, byte_range, line, col}` with col counted in **Unicode scalar
values** (1-based) — stated here so editors/tools never guess units.

## 3. What the AST deliberately does not contain

No resolved types, no overload choices, no desugaring. Rationale: those
are whole-program or policy decisions (stage separation, pipeline doc §2).
A consequence: AST snapshot tests verify *parsing only*; semantic behavior
is tested at IR level.

## 4. IR design (Task 4)

One typed IR, produced by `java_ir::lower`, consumed by `translator`.

```text
IrDocument { schema_version: u32, modules[] }        // Gate 0-R: single version field (audit Low)
IrModule   { java_package, source_files[], types[], functions[] (statics), statics[], complete: bool }
IrTypeDecl { kind: class|interface|enum, name, type_id, modifiers{visibility,static,abstract,final},
             annotations[], type_params: IrTypeParam[], fields[], methods[],
             initializers[] (ordered, see rule 6), enum_constants: IrEnumConst[], permits[],
             extends?: IrType, implements[]: IrType[] (parameterized, resolved),
             outer?: TypeRef, is_static_nested: bool }
IrEnumConst{ name, args?: IrExpr[], body?: IrMember[] }  // Gate 0-R3 (F-R2R-04): body = class-body
                                                      // members of the constant's anonymous subclass;
                                                      // absent = plain constant. v1: bodied → semantic diagnosis
IrMember   field(IrField) | method(IrMethod)   // incl. constructors where legal (IrMethod.kind == ctor)
           | initializer{is_static, body: IrStmt[]} | nested_type(IrTypeDecl)   // Gate 0-R4 (N2)
IrTypeParam{ name, bounds: IrType[] }                 // also on generic methods
IrField    { name, ty: IrType, erasure: IrType, slot: Ref|Value, modifiers{visibility,static,final,transient,volatile},
             init?: IrExpr }                          // volatile: semantic diagnoses in v1 (concurrency exclusion)
IrMethod   { signature: SignatureId, kind: method|ctor|static_init|instance_init (synthetic ctors flagged),
             name, type_params[], receiver?, params[{name,ty,slot,varargs,annotations[]}], ret: IrType,
             erasure: {params: IrType[], ret: IrType},
             throws[], modifiers{visibility,static,abstract,final},
             dispatch: static|virtual|interface, overrides?: SignatureId, bridge: bool,
             explicit_ctor_call?: CallTarget (this(...)/super(...) position), body: IrStmt[] }
SignatureId{ name, param_tys[], type_param_count, varargs }   // overload identity (audit F-CRIT-02)
IrStmt     block | local_decl{name,ty,slot,init?} |
           if | while | do_while | for | for_each(desugared→iterator loop) |
           switch{selector, form: colon|arrow, arms: IrSwitchArm[]} | yield{value} | return | throw | try{body, catches[{types[],param,body}], finally?} |
           break/continue(label) | expr_stmt | synchronized (v1: present, semantic-diagnosed)
IrExpr     literal{kind: int|long|float|double|boolean|char|string|text_block} | local |
           field_access{target: this|type|super|qualified_this} |
           call{receiver: Option<Box<IrExpr>>, target: SignatureId,                 // Gate 0-R2 (F-R2-01c):
                type_args: IrType[],                                                  //   explicit type args (F-R2-01d)
                invocation: virtual|static|interface|super|ctor} |
           assign{place: Box<IrExpr>, value: Box<IrExpr>} |                          // Gate 0-R2 (F-R2-01a)
           compound_assign{place, op, value} | inc_dec{place, op: inc|dec, pre: bool} |  // Gate 0-R3 (F-R2R-01)
                                                                                            //   place = local|field_access|array_access
           new_instance | anonymous_class(unsupported) |
           cast | instanceof{type, pattern_var?} | binary_op(normalized) | unary | ternary |
           switch_expr{selector: Box<IrExpr>, arms: IrSwitchArm[]} |  // Gate 0-R4: arrow only, arms below
IrSwitchArm{ labels: IrSwitchLabel[], body: IrSwitchBody }
IrSwitchBody = Colon(IrStmt[]) | Expr(IrExpr) | Block(IrStmt[]) | Throw(IrExpr)
IrSwitchLabel = Const(IrExpr) | EnumConst{enum: TypeRef, name: String} | Default
                                                                                            // (no PatternLabel in IR: semantic preempts, rule 10)
           array_create{dims[]} | array_access | array_initializer | array_length | class_literal |
           unsupported{feature_id}                        // v1-diagnosed extension point (lambdas, records…)
IrType     primitive | ref(TypeRef) | type_var(id) | generic_app(ref, args) |
           array(elem) | wildcard{dir: extends|super, bound} | intersection(bounds[]) |
           function?(v2) | error   // see sentinel lifecycle below
Every typed slot (local/param/field/return): slot: Ref|Value   // tracing-GC insurance (Correction 3)
Every IrTypeDecl: type_id (runtime descriptor/dispatch-table key)  // Correction 3
Erasure: semantic computes erasure(IrType) recorded on fields/methods (bridge generation input)
```

Design rules:

1. **Typed everywhere.** No expression lacks a type (single exception:
   `void` statements). Lowering fails with diagnostics rather than
   emitting "unknown".
2. **Desugared to a small closed set.** For-each → indexed loop over an
   iterator object; try-with-resources → try + explicit close +
   suppressed-exception bookkeeping; string concat (`+`, invokedynamic in
   modern javac) → `StringBuilder` append chain expressed in IR;
   autoboxing → explicit `value_of`/unbox calls; multi-catch → ordered
   catch chain with instanceof tests. Translator then never sees these
   forms.
3. **Java-normalized operators.** `==` on references is *identity* opcode,
   distinct from value equality; integer ops carry an explicit overflow
   policy annotation (`wrapping`) so `translator` cannot accidentally
   emit panicking debug arithmetic.
4. **Spans preserved.** Every IR node references its AST node id + span.
   Diagnostics at any later stage must be mappable to Java source.
5. **No Rust concepts.** IR knows nothing of ownership, `Result`, traits
   as Rust syntax, or lifetimes. Those enter at `translator`. This is the
   boundary that lets OD-02/OD-04 change without IR churn.
6. **Essential foundations (Gate 0-R, audit `ir-capability-gap-analysis.md`):**
   signature identity + call targets resolved to `SignatureId`s; type
   parameters with bounds at type *and* method level; erasure recorded;
   synthetic bridge methods marked `bridge:true` (never hand-written);
   explicit `IrStmt` set incl. try/catch/finally and both switch forms;
   array creation/access/length/initializer expressions; ordered
   `initializers[]` interleaving field inits and static/instance blocks
   in source order, with explicit `this()`/`super()` position;
   visibility/static/abstract/final modifiers; enum constants (with
   ordinal order); sealed `permits[]`; `outer`/`is_static_nested`
   (v1 translates top-level + static-nested only; non-static inner and
   anonymous classes are diagnosed, catalog-explicit); annotations
   carried for whitelist enforcement; `class_literal` node;
   `unsupported{feature}` reserved node for every v1-excluded construct
   so diagnosis is structured, never a lowering crash.
7. **Error-sentinel lifecycle (X-03 resolution):** `IrType::error` may
   appear only in modules flagged `complete:false`, which always carry
   diagnostics and are never emitted by `translator` (refusal =
   `JTR-E0500s`). Complete modules contain no sentinel. This makes
   pipeline §2's "no sentinel reaches translator" literally true for
   emitted code while permitting partial results (matrix rule 1).
8. **Provenance:** every node carries `origin: Source(span, ast_id) |
   Desugared(ast_id)` so synthetic nodes (StringBuilder chains, bridges)
   trace to their source construct in diagnostics and goldens.
9. **Gate 0-R2 completions (F-R2-01), as corrected Gate 0-R3:** assignment/
   compound-assignment/inc-dec are expressions with `place` restricted to
   local/field/array-access (compound assignment evaluates the place
   exactly once — types §7.2); inc/dec carry an explicit `op: inc|dec`
   discriminator and `pre: bool` (prefix yields the new value, postfix
   the old — `op`/`pre` are both semantic, neither derivable from the
   other); local declarations are statements carrying
   slot flags; every call carries its receiver (or `None` for
   static/implicit-this) and explicit `type_args`; **enum constants with
   bodies (Gate 0-R3, F-R2R-04; Gate 0-R4 wording):** a body is a
   class-body member list (`IrEnumConst.body: IrMember[]` — fields/
   methods/initializers/nested types of the anonymous constant
   subclass; enum-constant bodies declare no constructors), *not*
   statements; in v1
   `semantic` diagnoses bodied constants (`JTR-E0200s`) and the module is
   incomplete — no `IrExpr` unsupported node is placed in member position
   (plain constants translate). **Generic-method dispatch:** dispatch-table
   slots (§4.9 types doc) are keyed by *erased* signature; the call-site
   `type_args` drive monomorphization in the translator, and bridge
   methods adapt erased↔generic views — a generic method is never a
   `dyn`-style table entry with live type parameters. Record/annotation
   type declarations are diagnosed by `semantic` (`JTR-E0200s`) and their
   modules never reach lowering as complete modules. Text-block literals
   arrive content-normalized by the parser (`literal{text_block}` carries
   the final string value; indent-stripping is a parser duty, unit-tested
   there). `volatile` fields diagnose in v1 with the concurrency exclusion.
10. **Switch expressions, labels & yield (Gate 0-R4; supersedes Gate 0-R3
    rule 10):** `form: colon|arrow` lives on the statement switch only;
    expression switches are arrow-only; arms are homogeneous (mixed
    colon/arrow is unrepresentable and semantic-diagnosed). Labels are
    the `IrSwitchLabel` union: `Const` restricted by `semantic` to
    compile-time constant expressions assignment-compatible with the
    selector type, `EnumConst` (enum labels are resolved names, never
    general expressions), and at most one `Default`; duplicate constant
    values, duplicate enum labels, and multiple defaults diagnose.
    AST `PatternLabel` (incl. guarded forms) is a diagnostic
    placeholder only: `semantic` diagnoses it (`JTR-E0200s`), the module
    is incomplete, and no pattern variant exists in IR — pattern-switch
    support is not enabled by this sketch.
    *Selector:* lowering allocates a fresh typed selector temp per
    switch node (nested switches get distinct slots), evaluates the
    selector exactly once into it, and matches only that slot; a null
    reference selector (String/enum) throws NPE via the G0R-D4
    catchable-scope rule before matching. *Matching operators* (never
    IR identity): integral/char `Const` by value equality at selector
    type; String `Const` by `equals` value equality; `EnumConst` by
    ordinal/identity equality; `Default` iff nothing else matches.
    Hash-based String dispatch is deferred to benchmarking (any future
    bucketing must still confirm with `equals`).
    *Result slot:* if every arm is `Expr`/`Throw`, lowering emits a
    Rust if/else expression directly (no slot). Otherwise a fresh
    `Option<T>` result slot (T = switch expression type) starts as
    `None`; `Expr` arms assign `Some(v)`, `Block` arms assign via
    `yield`, `Throw` arms throw. The post-chain read unwraps — that
    path is dead by proof: `semantic` definite-completion +
    exhaustiveness validation guarantees every non-abrupt path assigns
    first, and abrupt paths never reach the read; no uninitialized
    value can be read and no `unsafe` is used. (Statement switches
    share the arm core without a result slot.)
    *Yield targeting (C1):* `yield{v}` targets the **innermost
    enclosing switch expression**; intervening statement switches,
    loops, and try constructs do not prevent targeting it. It is
    invalid (`JTR-E0200s`) if no eligible switch expression exists
    before a method/constructor/initializer/lambda boundary.
    *Yield lowering:* evaluate `v` once → assign result slot → unwind
    every crossed construct exactly like `return` (crossed `finally`
    blocks execute via existing duplication machinery) → jump to
    switch end; a plain goto without unwinding is non-conforming.
    *Yield in finally:* a try/finally inside an arm block creates no
    switch context; a `yield` in its finally targets the same
    innermost enclosing switch expression. The finally executes on
    every completion path of the try; if the finally itself completes
    abruptly (yield/return/break/continue/throw), that completion
    supersedes the pending one (a pending yield payload is discarded
    or replaced); if the finally completes normally, the pending
    completion resumes with its assigned payload standing.
    Duplication lowering terminates by try-nesting depth (a yield in a
    duplicated finally assigns and unwinds without re-expanding
    itself). Gate 5 corpus: yield-in-try/finally-normal, finally-yield
    overriding try-yield, finally-throw overriding pending yield,
    yield-only-in-finally, yield crossing loop+try/finally, and yield
    inside a nested statement switch producing the outer expression
    switch's value (acceptance AC-V1-12).
    *Distinct completions preserved:* `return` exits the method;
    unlabeled `break` targets the innermost loop or *statement* switch
    (a switch expression is not a break target); `continue` targets
    the innermost loop; labeled forms target their labels — none is
    rewritten to `yield`. *Completion validation (semantic):*
    expression-switch block arms must not complete normally (must
    yield/throw/return/break/continue on all paths); unreachable
    statements after `yield`/`throw` diagnose; expression switches
    must be exhaustive (all enum constants or `default`) else
    `E02xx`; statement switches need not be (no-match = no-op).
    Colon-form fall-through lowers per rule 2 watch-points (types
    §7.2). Erasure is explicit on every field (`erasure: IrType`) and
    method (`erasure: {params, ret}`); the summary line below the
    sketch ("recorded on fields/methods") refers to exactly these fields.

## 5. IR versioning

- `IR_SCHEMA_VERSION: u32` at document root (sole version field,
  Gate 0-R — the former "semver-ish pair" is retired); bump rules:
  - *additive optional field with default* → minor-compatible change,
  - *node/kind added or removed, field repurposed* → major bump + migration note.
  - Readers **reject** documents whose major version exceeds their own
    (no silent unknown-field tolerance for enum kinds); goldens migrate
    explicitly in the bumping change. `unsupported{feature}` is the only
    forward-compatible node: older readers diagnose it, never crash.
- IR is not a public API in v1, but it *is* a test contract: golden
  `.ir` snapshots (debug serialization, RON or JSON — OD-12) are committed
  per corpus case; intentional changes update goldens in the same commit
  with rationale.
- Generated-code headers stamp the IR schema version (pipeline doc §6),
  so stale generated projects are detectable.
- v2 may externalize IR as a supported interchange format *only* if a
  second frontend/backend needs it; until then versioning discipline is
  internal-only but enforced by tests.

## 6. Worked micro-example (normative shape, not code)

Java: `class Box { int v; int get(){ return v; } }` (subset member)
→ AST class decl with field `v:int`, method `get():int`
→ IR `class Box { field v:i32-ish primitive, method get(self: Box) -> int }`
→ (translator, OD-02=arena) `struct Box { v: i32 }` in heap slab, method
takes heap context — exact shape pending OD-02.
