# Java.TO.Rust — IR Capability Gap Analysis (Audit 2)

Baseline: `docs/specifications/java-parsing-ast-and-ir.md` §2 (AST sketch)
and §4 (IR sketch); v1 scope from `docs/specifications/acceptance-criteria.md`
§1. Verdict key: **FOUNDATION** = must be in IR schema before freeze
(Gate 5) or later addition breaks schema/translator; **LATER** = reserved
extension point only; **EXCLUDED-V1** = structured diagnostic, no semantics.

| Java construct | Gate 0 IR support | Gap | Class | Recommendation |
|---|---|---|---|---|
| Classes/interfaces | `IrTypeDecl{kind,fields,methods,extends,implements}` (§4) | No modifiers (visibility/static/abstract/final), no permits (sealed), no super-type substitution args for generic supertypes | FOUNDATION | Add `modifiers`, `permits[]`, extends/implements as `IrType` (parameterized), not bare refs |
| Inheritance & polymorphism | `dispatch: static\|virtual\|interface` on methods | No override/hide distinction, no `super` call marker, no interface-default conflict resolution record, no bridge methods | FOUNDATION | Method entries carry `dispatch_kind` + `overrides: SignatureId?` + synthetic-bridge flag; `super` invocation is explicit call kind |
| Virtual dispatch through erased refs | — (see memory review) | Heap-handle receivers need dispatch-table/type-id; IR must carry runtime type descriptor id per concrete type | FOUNDATION | `type_id` on every `IrTypeDecl`; translator emits tables from it |
| Generics & bounds | `generic_app(ref,args)`, `type_params` untyped (§4) | Type-variable type kind missing; bounds live nowhere; **generic methods** have no `type_params`; intersection types, capture conversions, type-use annotations absent; erasure type absent | FOUNDATION | `IrType::type_var(id)`, `IrTypeParam{name,bounds[]}`, method-level params, `erasure: IrType` computed by semantic, wildcard direction preserved |
| Overloaded methods/constructors | `IrMethod{name,…}` only | No signature identity; overload resolution result (semantic §) has nowhere to be recorded; constructors indistinguishable from methods; varargs flag missing (call-site argument adaptation!) | FOUNDATION | `SignatureId` (name+param types+type-params+varargs+receiver), `kind: method\|ctor\|static_init\|instance_init`, resolved target id on every call |
| Lambdas & method refs | AST `lambda(v2)`, `IrType function?(v2)` (§2/§4) | No expr node, no capture list, no SAM/target-type info | LATER (v2) | Reserve `Unsupported{feature}` expr; capture semantics designed with v2 functional-interface mapping |
| Anonymous classes | absent everywhere | `new X(){…}` needs body + captured locals | EXCLUDED-V1 | Parse → catalog diagnostic `anonymous-class`; AST keeps node so error is precise |
| Inner (non-static) classes | AST `nested_type` member; IR silent | Outer-instance (`this$0`), qualified-this, enclosing-instance constructor arg all absent; catalog ambiguous ("classes") | FOUNDATION decision, EXCLUDED-V1 semantics | Catalog states v1: top-level + static nested only. IR `outer: Option<TypeRef>` + `is_static` fields added now so v2 inner support is additive |
| Static nested classes | same | Allowed implicitly but instantiation syntax differs (no enclosing instance) | FOUNDATION | Covered by `outer`+`is_static` above |
| Exceptions & control flow | IrExpr "control-ir" (§4); desugaring list (§4 rule 2) | No statement grammar at all: try/catch clauses (ordered, multi-catch alternatives, finally), throw, switch (colon fall-through vs arrow, enum/String switch), labeled break/continue, synchronized placement | FOUNDATION | Define `IrStmt` closed set incl. `Try{body,catches[],finally?}`, `Switch{kind,…}`, `Throw`; `Synchronized` present-but-diagnosed node |
| Arrays & multi-dim | `array(elem)` recursive (§4); `Vec` table (types §2) | No array-create expr (dims, partial rows), no array-length, no clone, no initializer-block expr, ArrayStoreException check point, array identity as object | FOUNDATION | `ArrayCreate{dims[],elem}`, `ArrayLength`, type rules for covariance-store-check insertion point marked by semantic |
| Annotations | absent (AST: modifiers only) | Whitelist (`@Override`, `@Deprecated`…) has no representation; non-whitelisted annotations must diagnose, not vanish | FOUNDATION (whitelist) | `annotations: [{name,args?}]` on decls/members/params; semantic whitelists, rest = `JTR-E02xx/E04xx` per owner fix (X-06) |
| Reflection | correctly unsupported (compat §4) | `.class` literals appear in legal code (`Foo.class`, logging) — no IR node → crashes instead of diagnostics | EXCLUDED-V1, node FOUNDATION | `ClassLiteral(IrType)` node now; semantics diagnosed unless/until narrow v2 subset |
| Enums | `kind: enum` (§4) | No constant list (order = ordinal), constants are constructor calls with bodies possible, `switch(enum)` lowering needs ordinal | FOUNDATION | `enum_constants: [{name,args?,body?}]`, synthetic `ordinal` field record |
| Records | AST `(v2?)`; IR kind absent; catalog excluded | Parseable Java must diagnose precisely, not fail lowering mysteriously | EXCLUDED-V1 | AST/IR placeholder kind `record` with diagnostic at semantic (E02xx) |
| Modern constructs | pattern `instanceof` "(+ pattern form)" in catalog | Pattern variable binding (scope, flow-typed), switch patterns, text blocks, `var`, yield (switch exprs) — semantics unspecified in IR | MIXED | `instanceof` pattern: FOUNDATION if catalog keeps it (typed binding node). Text blocks/`var`/yield: literal-kind + type resolution details to pin in revision. Switch patterns: EXCLUDED-V1 |
| Initializers & construction order | `IrField.init?`, constructor chaining prose (types §4.7) | Instance/static initializer *blocks* interleaved with field inits — order observable, currently unrepresentable; default constructor synthesis, `this()`/`super()` explicit-invocation position | FOUNDATION | `initializers[]` ordered sequence per class (static and instance separately, source order), ctor entries marked explicit-invocation |
| Source locations | spans on every node (rule 4) — good | Desugared synthetic nodes (StringBuilder chains etc.) need span-provenance kind (synthetic vs source); span line/col units undefined (§6 audit) | FOUNDATION (policy) | `Span{file,bytes,line,col}` + `origin: Source\|Desugared(ast_id)`; col unit = Unicode scalar count (state it) |
| Type/symbol resolution | resolved refs, typed everywhere (rules 1–2) | `IrType.error` sentinel lifecycle contradicts pipeline §2 (X-03); capture-conversion results (wildcards) not recorded | FOUNDATION | Error type confined to *diagnostic-carrying* partial modules, never emitted to translator; define precisely |
| JPMS `module-info` | AST sketch: no module decl | compat §7 discusses exports/services with no AST/IR home | LATER + parse node now | AST `module_decl` node (v1: exports→visibility approx or diagnostic per compat §7); IR module-info record in v2 |

**Versioning risks (§5 of IR doc):** `schema_version: u32` *and*
"semver-ish pair" is redundant/undefined (Low). Real risks: (1) enum-variant
additions are *not* "additive optional" for RON readers of older goldens —
policy must state: readers reject newer-major documents; goldens migrate
with schema; (2) `IrModule` keyed by package loses per-file grouping needed
for incremental work — carry `source_files[]`; (3) NodeIds are source-order
per file (IR doc §2) — insertions renumber everything downstream;
golden churn and future incremental caches must not key on raw NodeId
without a stability policy (recommend: NodeId for diagnostics only;
semantic/IR caches key on `(file, structural path)` or content hash).

**Bottom line:** with the FOUNDATION rows added at Gate 0-R (schema still
v0/unfrozen — free to fix now), the single-IR design is realistic for the
v1 catalog. Without them, Gate 5 freeze would bake in a translator rewrite.
No v1 scope expansion is implied: EXCLUDED-V1 rows stay diagnosed.

**Gate 0-R disposition (appended):** all FOUNDATION rows incorporated into
`java-parsing-ast-and-ir.md` §2/§4 (signature ids, type params/bounds/
erasure/bridges, `IrStmt`, arrays, initializer sequences, modifiers, enum
constants, permits, outer/static-nested, annotations, class literals,
`unsupported{feature}`, slot flags, type-ids, sentinel lifecycle rule 7,
span units, NodeId policy, reader-rejection versioning). EXCLUDED-V1 rows
unchanged. Re-review recommended.
