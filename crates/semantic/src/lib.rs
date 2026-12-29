//! Whole-program semantic analysis for the v1 Java subset:
//! name resolution, overload resolution, subset type checking,
//! definite-assignment (lite), catch-scope annotation, subset enforcement.

use jtr_model::{Diagnostic, JType, ProjectContext, Severity};
use java_parser::{CompilationUnit, Expr, Lit, Member, Stmt, SwitchBody, SwitchLabel, TypeDecl, TypeKind};
use std::collections::{HashMap, HashSet};

pub type NodeKey = (u32, u32, u32);

#[derive(Clone, Debug)]
pub struct FieldSig { pub name: String, pub ty: JType, pub mods: Vec<String>, pub owner: String }
#[derive(Clone, Debug)]
pub struct MethodSig {
    pub name: String, pub ret: JType, pub params: Vec<JType>, pub type_params: Vec<String>,
    pub varargs: bool, pub mods: Vec<String>, pub owner: String, pub is_ctor: bool,
}
impl MethodSig {
    pub fn key(&self) -> String {
        format!("{}#{}({})", self.owner, self.name, self.params.iter().map(|p| p.type_name()).collect::<Vec<_>>().join(","))
    }
}
#[derive(Clone, Debug)]
pub struct TypeInfo {
    pub qualified: String,
    pub simple: String,
    pub kind: TypeKind,
    pub package: String,
    pub type_params: Vec<String>,
    pub extends: Option<JType>,
    pub implements: Vec<JType>,
    pub fields: Vec<FieldSig>,
    pub methods: Vec<MethodSig>,
    pub enum_consts: Vec<String>,
    pub outer: Option<String>,
    pub is_static_nested: bool,
    pub built_in: bool,
}
impl TypeInfo {
    fn empty(qualified: &str, kind: TypeKind, built_in: bool) -> Self {
        Self { qualified: qualified.into(), simple: qualified.rsplit('.').next().unwrap_or(qualified).into(), kind,
            package: qualified.rsplit_once('.').map(|(p, _)| p.to_string()).unwrap_or_default(),
            type_params: vec![], extends: None, implements: vec![], fields: vec![], methods: vec![], enum_consts: vec![],
            outer: None, is_static_nested: false, built_in }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ResolvedProgram {
    pub types: HashMap<String, TypeInfo>,
    pub expr_types: HashMap<NodeKey, JType>,
    pub call_targets: HashMap<NodeKey, String>,
    pub catch_scopes: Vec<(u32, Vec<String>)>, // try span.start -> catchable qualified names
}

pub struct AnalysisOutcome { pub program: ResolvedProgram, pub diagnostics: Vec<Diagnostic> }

fn prim(n: &str) -> JType { JType::prim(n) }
fn refr(q: &str) -> JType { JType::r#ref(q) }
fn msig(owner: &str, name: &str, ret: JType, params: &[JType]) -> MethodSig {
    MethodSig { name: name.into(), ret, params: params.to_vec(), type_params: vec![], varargs: false, mods: vec![], owner: owner.into(), is_ctor: false }
}

pub fn builtin_catalog() -> HashMap<String, TypeInfo> {
    let mut m: HashMap<String, TypeInfo> = HashMap::new();
    let mut add = |info: TypeInfo, m: &mut HashMap<String, TypeInfo>| { m.insert(info.qualified.clone(), info); };
    let obj = "java.lang.Object";
    let mut oi = TypeInfo::empty(obj, TypeKind::Class, true);
    oi.methods = vec![
        msig(obj, "toString", refr("java.lang.String"), &[]),
        msig(obj, "equals", prim("boolean"), &[refr(obj)]),
        msig(obj, "hashCode", prim("int"), &[]),
    ];
    add(oi, &mut m);
    let s = "java.lang.String";
    let mut si = TypeInfo::empty(s, TypeKind::Class, true);
    si.extends = Some(refr(obj));
    si.implements = vec![refr("java.lang.CharSequence"), refr("java.lang.Comparable")];
    si.methods = vec![
        msig(s, "length", prim("int"), &[]), msig(s, "isEmpty", prim("boolean"), &[]),
        msig(s, "charAt", prim("char"), &[prim("int")]),
        msig(s, "substring", refr(s), &[prim("int")]), msig(s, "substring", refr(s), &[prim("int"), prim("int")]),
        msig(s, "indexOf", prim("int"), &[refr(s)]), msig(s, "indexOf", prim("int"), &[refr(s), prim("int")]),
        msig(s, "contains", prim("boolean"), &[refr("java.lang.CharSequence")]),
        msig(s, "startsWith", prim("boolean"), &[refr(s)]), msig(s, "startsWith", prim("boolean"), &[refr(s), prim("int")]),
        msig(s, "endsWith", prim("boolean"), &[refr(s)]),
        msig(s, "equals", prim("boolean"), &[refr(obj)]), msig(s, "equalsIgnoreCase", prim("boolean"), &[refr(s)]),
        msig(s, "compareTo", prim("int"), &[refr(s)]), msig(s, "compareToIgnoreCase", prim("int"), &[refr(s)]),
        msig(s, "toLowerCase", refr(s), &[]), msig(s, "toUpperCase", refr(s), &[]), msig(s, "trim", refr(s), &[]),
        msig(s, "replace", refr(s), &[refr("java.lang.CharSequence"), refr("java.lang.CharSequence")]),
        msig(s, "replace", refr(s), &[prim("char"), prim("char")]),
        msig(s, "hashCode", prim("int"), &[]), msig(s, "toString", refr(s), &[]),
        msig(s, "valueOf", refr(s), &[prim("int")]), msig(s, "valueOf", refr(s), &[prim("long")]),
        msig(s, "valueOf", refr(s), &[prim("double")]), msig(s, "valueOf", refr(s), &[prim("boolean")]),
        msig(s, "valueOf", refr(s), &[refr(obj)]),
        msig(s, "join", refr(s), &[refr(s), JType::Array(Box::new(refr(s)))]),
        msig(s, "toCharArray", JType::Array(Box::new(prim("char"))), &[]),
    ];
    add(si, &mut m);
    let sb = "java.lang.StringBuilder";
    let mut sbi = TypeInfo::empty(sb, TypeKind::Class, true);
    sbi.methods = vec![
        msig(sb, "append", refr(sb), &[refr(s)]), msig(sb, "append", refr(sb), &[refr(sb)]),
        msig(sb, "append", refr(sb), &[prim("int")]), msig(sb, "append", refr(sb), &[prim("long")]),
        msig(sb, "append", refr(sb), &[prim("boolean")]), msig(sb, "append", refr(sb), &[prim("char")]),
        msig(sb, "append", refr(sb), &[prim("double")]), msig(sb, "append", refr(sb), &[refr(obj)]),
        msig(sb, "length", prim("int"), &[]), msig(sb, "capacity", prim("int"), &[]),
        msig(sb, "charAt", prim("char"), &[prim("int")]), msig(sb, "setCharAt", JType::Void, &[prim("int"), prim("char")]),
        msig(sb, "substring", refr(s), &[prim("int")]), msig(sb, "toString", refr(s), &[]),
        msig(sb, "reverse", refr(sb), &[]),
    ];
    add(sbi, &mut m);
    let cs = "java.lang.CharSequence";
    let mut ci = TypeInfo::empty(cs, TypeKind::Interface, true);
    ci.methods = vec![msig(cs, "length", prim("int"), &[]), msig(cs, "charAt", prim("char"), &[prim("int")])];
    add(ci, &mut m);
    // Math
    let math = "java.lang.Math";
    let mut mi = TypeInfo::empty(math, TypeKind::Class, true);
    let mut mm = Vec::new();
    for (n, t) in [("abs", "int"), ("abs", "long"), ("abs", "double"), ("abs", "float")] { mm.push(msig(math, n, prim(t), &[prim(t)])); }
    for n in ["max", "min"] { for t in ["int", "long", "double", "float"] { mm.push(msig(math, n, prim(t), &[prim(t), prim(t)])); } }
    mm.push(msig(math, "sqrt", prim("double"), &[prim("double")]));
    mm.push(msig(math, "pow", prim("double"), &[prim("double"), prim("double")]));
    mm.push(msig(math, "floor", prim("double"), &[prim("double")]));
    mm.push(msig(math, "ceil", prim("double"), &[prim("double")]));
    mm.push(msig(math, "round", prim("long"), &[prim("double")]));
    mm.push(msig(math, "round", prim("int"), &[prim("float")]));
    mm.push(msig(math, "random", prim("double"), &[]));
    mi.methods = mm; add(mi, &mut m);
    // System + PrintStream
    let ps = "java.io.PrintStream";
    let mut psi = TypeInfo::empty(ps, TypeKind::Class, true);
    let mut pm = Vec::new();
    for t in [refr(s), prim("int"), prim("long"), prim("double"), prim("boolean"), prim("char"), prim("byte"), prim("short"), prim("float"), refr(obj)] {
        pm.push(msig(ps, "print", JType::Void, &[t.clone()])); pm.push(msig(ps, "println", JType::Void, &[t]));
    }
    pm.push(msig(ps, "println", JType::Void, &[]));
    psi.methods = pm; add(psi, &mut m);
    let sys = "java.lang.System";
    let mut syi = TypeInfo::empty(sys, TypeKind::Class, true);
    syi.fields = vec![
        FieldSig { name: "out".into(), ty: refr(ps), mods: vec!["public".into(), "static".into()], owner: sys.into() },
        FieldSig { name: "err".into(), ty: refr(ps), mods: vec!["public".into(), "static".into()], owner: sys.into() },
    ];
    syi.methods = vec![msig(sys, "lineSeparator", refr(s), &[]), msig(sys, "currentTimeMillis", prim("long"), &[]), msig(sys, "exit", JType::Void, &[prim("int")])];
    add(syi, &mut m);
    // wrappers
    for (q, p) in [("java.lang.Integer", "int"), ("java.lang.Long", "long"), ("java.lang.Double", "double"),
                   ("java.lang.Float", "float"), ("java.lang.Boolean", "boolean"), ("java.lang.Character", "char"),
                   ("java.lang.Byte", "byte"), ("java.lang.Short", "short")] {
        let mut wi = TypeInfo::empty(q, TypeKind::Class, true);
        wi.extends = Some(refr(obj));
        wi.methods = vec![
            msig(q, "intValue", prim("int"), &[]), msig(q, "longValue", prim("long"), &[]),
            msig(q, &format!("{p}Value"), prim(p), &[]),
            msig(q, "equals", prim("boolean"), &[refr(obj)]), msig(q, "hashCode", prim("int"), &[]),
            msig(q, "compareTo", prim("int"), &[refr(q)]),
            msig(q, "compare", prim("int"), &[prim(p), prim(p)]),
            msig(q, "toString", refr(s), &[]),
        ];
        wi.methods.retain(|mm| !(mm.name == format!("{p}Value") && p == "int" && mm.name != "intValue"));
        wi.fields.push(FieldSig { name: "MIN_VALUE".into(), ty: prim(p), mods: vec!["public".into(), "static".into(), "final".into()], owner: q.into() });
        wi.fields.push(FieldSig { name: "MAX_VALUE".into(), ty: prim(p), mods: vec!["public".into(), "static".into(), "final".into()], owner: q.into() });
        if p == "int" { wi.methods.push(msig(q, "parseInt", prim("int"), &[refr(s)])); wi.methods.push(msig(q, "toString", refr(s), &[prim("int")])); wi.methods.push(msig(q, "valueOf", refr(q), &[prim("int")])); }
        if p == "long" { wi.methods.push(msig(q, "parseLong", prim("long"), &[refr(s)])); wi.methods.push(msig(q, "valueOf", refr(q), &[prim("long")])); }
        if p == "double" { wi.methods.push(msig(q, "parseDouble", prim("double"), &[refr(s)])); wi.methods.push(msig(q, "valueOf", refr(q), &[prim("double")])); }
        if p == "boolean" { wi.methods.push(msig(q, "parseBoolean", prim("boolean"), &[refr(s)])); }
        add(wi, &mut m);
    }
    // collections interfaces
    let coll = "java.util.Collection";
    let mut coli = TypeInfo::empty(coll, TypeKind::Interface, true);
    coli.implements = vec![refr("java.lang.Iterable")];
    coli.methods = vec![
        msig(coll, "size", prim("int"), &[]), msig(coll, "isEmpty", prim("boolean"), &[]),
        msig(coll, "iterator", refr("java.util.Iterator"), &[]),
    ];
    add(coli, &mut m);
    let it = "java.util.Iterator";
    let mut iti = TypeInfo::empty(it, TypeKind::Interface, true);
    iti.methods = vec![msig(it, "hasNext", prim("boolean"), &[]), msig(it, "next", refr(obj), &[]), msig(it, "remove", JType::Void, &[])];
    add(iti, &mut m);
    let iterable = "java.lang.Iterable";
    let mut iti2 = TypeInfo::empty(iterable, TypeKind::Interface, true);
    iti2.methods = vec![msig(iterable, "iterator", refr(it), &[])];
    add(iti2, &mut m);
    for (q, parent) in [("java.util.List", coll), ("java.util.Set", coll), ("java.util.Map", obj)] {
        let mut ii = TypeInfo::empty(q, TypeKind::Interface, true);
        ii.extends = Some(refr(parent));
        ii.methods = match q {
            "java.util.List" => vec![
                msig(q, "get", refr(obj), &[prim("int")]), msig(q, "set", refr(obj), &[prim("int"), refr(obj)]),
                msig(q, "add", prim("boolean"), &[refr(obj)]), msig(q, "add", JType::Void, &[prim("int"), refr(obj)]),
                msig(q, "remove", refr(obj), &[prim("int")]), msig(q, "remove", prim("boolean"), &[refr(obj)]),
                msig(q, "indexOf", prim("int"), &[refr(obj)]), msig(q, "lastIndexOf", prim("int"), &[refr(obj)]),
                msig(q, "contains", prim("boolean"), &[refr(obj)]), msig(q, "size", prim("int"), &[]),
                msig(q, "isEmpty", prim("boolean"), &[]), msig(q, "clear", JType::Void, &[]),
                msig(q, "iterator", refr(it), &[]),
            ],
            "java.util.Set" => vec![
                msig(q, "add", prim("boolean"), &[refr(obj)]), msig(q, "remove", prim("boolean"), &[refr(obj)]),
                msig(q, "contains", prim("boolean"), &[refr(obj)]), msig(q, "size", prim("int"), &[]),
                msig(q, "isEmpty", prim("boolean"), &[]), msig(q, "clear", JType::Void, &[]),
                msig(q, "iterator", refr(it), &[]),
            ],
            _ => vec![
                msig(q, "put", refr(obj), &[refr(obj), refr(obj)]), msig(q, "get", refr(obj), &[refr(obj)]),
                msig(q, "remove", refr(obj), &[refr(obj)]), msig(q, "containsKey", prim("boolean"), &[refr(obj)]),
                msig(q, "containsValue", prim("boolean"), &[refr(obj)]), msig(q, "keySet", refr("java.util.Set"), &[]),
                msig(q, "values", refr(coll), &[]), msig(q, "entrySet", refr("java.util.Set"), &[]),
                msig(q, "size", prim("int"), &[]), msig(q, "isEmpty", prim("boolean"), &[]), msig(q, "clear", JType::Void, &[]),
            ],
        };
        add(ii, &mut m);
    }
    let al = "java.util.ArrayList";
    let mut ali = TypeInfo::empty(al, TypeKind::Class, true);
    ali.extends = Some(refr("java.util.AbstractList")); ali.implements = vec![refr("java.util.List")];
    ali.methods = vec![
        msig(al, "add", prim("boolean"), &[refr(obj)]), msig(al, "add", JType::Void, &[prim("int"), refr(obj)]),
        msig(al, "get", refr(obj), &[prim("int")]), msig(al, "set", refr(obj), &[prim("int"), refr(obj)]),
        msig(al, "remove", refr(obj), &[prim("int")]), msig(al, "remove", prim("boolean"), &[refr(obj)]),
        msig(al, "contains", prim("boolean"), &[refr(obj)]), msig(al, "size", prim("int"), &[]),
        msig(al, "isEmpty", prim("boolean"), &[]), msig(al, "clear", JType::Void, &[]),
        msig(al, "indexOf", prim("int"), &[refr(obj)]), msig(al, "lastIndexOf", prim("int"), &[refr(obj)]),
        msig(al, "iterator", refr(it), &[]),
    ];
    add(ali, &mut m);
    let hm = "java.util.HashMap";
    let mut hmi = TypeInfo::empty(hm, TypeKind::Class, true);
    hmi.implements = vec![refr("java.util.Map")];
    hmi.methods = vec![
        msig(hm, "put", refr(obj), &[refr(obj), refr(obj)]), msig(hm, "get", refr(obj), &[refr(obj)]),
        msig(hm, "containsKey", prim("boolean"), &[refr(obj)]), msig(hm, "containsValue", prim("boolean"), &[refr(obj)]),
        msig(hm, "remove", refr(obj), &[refr(obj)]), msig(hm, "keySet", refr("java.util.Set"), &[]),
        msig(hm, "values", refr(coll), &[]), msig(hm, "entrySet", refr("java.util.Set"), &[]),
        msig(hm, "size", prim("int"), &[]), msig(hm, "isEmpty", prim("boolean"), &[]), msig(hm, "clear", JType::Void, &[]),
    ];
    add(hmi, &mut m);
    let hs = "java.util.HashSet";
    let mut hsi = TypeInfo::empty(hs, TypeKind::Class, true);
    hsi.implements = vec![refr("java.util.Set")];
    hsi.methods = vec![
        msig(hs, "add", prim("boolean"), &[refr(obj)]), msig(hs, "remove", prim("boolean"), &[refr(obj)]),
        msig(hs, "contains", prim("boolean"), &[refr(obj)]), msig(hs, "size", prim("int"), &[]),
        msig(hs, "isEmpty", prim("boolean"), &[]), msig(hs, "clear", JType::Void, &[]), msig(hs, "iterator", refr(it), &[]),
    ];
    add(hsi, &mut m);
    let arr = "java.util.Arrays";
    let mut arri = TypeInfo::empty(arr, TypeKind::Class, true);
    arri.methods = vec![
        msig(arr, "asList", refr("java.util.List"), &[JType::Array(Box::new(refr(obj)))]),
        msig(arr, "sort", JType::Void, &[JType::Array(Box::new(prim("int")))]),
        msig(arr, "sort", JType::Void, &[JType::Array(Box::new(refr(obj)))]),
        msig(arr, "equals", prim("boolean"), &[JType::Array(Box::new(prim("int"))), JType::Array(Box::new(prim("int")))]),
        msig(arr, "equals", prim("boolean"), &[JType::Array(Box::new(refr(obj))), JType::Array(Box::new(refr(obj)))]),
        msig(arr, "toString", refr(s), &[JType::Array(Box::new(prim("int")))]),
        msig(arr, "copyOf", refr(obj), &[JType::Array(Box::new(prim("int"))), prim("int")]),
    ];
    add(arri, &mut m);
    let cols = "java.util.Collections";
    let mut colsi = TypeInfo::empty(cols, TypeKind::Class, true);
    colsi.methods = vec![
        msig(cols, "sort", JType::Void, &[refr("java.util.List")]),
        msig(cols, "reverse", JOptionVoid(), &[refr("java.util.List")]),
        msig(cols, "singletonList", refr("java.util.List"), &[refr(obj)]),
        msig(cols, "emptyList", refr("java.util.List"), &[]),
        msig(cols, "unmodifiableList", refr("java.util.List"), &[refr("java.util.List")]),
        msig(cols, "max", refr(obj), &[refr(coll)]), msig(cols, "min", refr(obj), &[refr(coll)]),
        msig(cols, "fill", JType::Void, &[refr("java.util.List"), refr(obj)]),
    ];
    add(colsi, &mut m);
    let objs = "java.util.Objects";
    let mut oi2 = TypeInfo::empty(objs, TypeKind::Class, true);
    oi2.methods = vec![
        msig(objs, "equals", prim("boolean"), &[refr(obj), refr(obj)]),
        msig(objs, "hashCode", prim("int"), &[refr(obj)]),
        msig(objs, "requireNonNull", refr(obj), &[refr(obj)]),
        msig(objs, "toString", refr(s), &[refr(obj)]),
    ];
    add(oi2, &mut m);
    let opt = "java.util.Optional";
    let mut opti = TypeInfo::empty(opt, TypeKind::Class, true);
    opti.methods = vec![
        msig(opt, "of", refr(opt), &[refr(obj)]), msig(opt, "ofNullable", refr(opt), &[refr(obj)]),
        msig(opt, "empty", refr(opt), &[]), msig(opt, "get", refr(obj), &[]),
        msig(opt, "isPresent", prim("boolean"), &[]), msig(opt, "orElse", refr(obj), &[refr(obj)]),
    ];
    add(opti, &mut m);
    let rnd = "java.util.Random";
    let mut rndi = TypeInfo::empty(rnd, TypeKind::Class, true);
    rndi.methods = vec![
        msig(rnd, "nextInt", prim("int"), &[]), msig(rnd, "nextInt", prim("int"), &[prim("int")]),
        msig(rnd, "nextLong", prim("long"), &[]), msig(rnd, "nextDouble", prim("double"), &[]),
        msig(rnd, "nextBoolean", prim("boolean"), &[]),
    ];
    add(rndi, &mut m);
    let comp = "java.lang.Comparable";
    let mut compi = TypeInfo::empty(comp, TypeKind::Interface, true);
    compi.methods = vec![msig(comp, "compareTo", prim("int"), &[refr(obj)])];
    add(compi, &mut m);
    // exception hierarchy (subset)
    let throwable_q = "java.lang.Throwable";
    let mut throwable = TypeInfo::empty(throwable_q, TypeKind::Class, true);
    throwable.extends = Some(refr(obj));
    throwable.methods = vec![
        msig(throwable_q, "toString", refr(s), &[]),
        msig(throwable_q, "getMessage", refr(s), &[]),
    ];
    add(throwable, &mut m);
    let excs = [
        ("java.lang.Exception", "java.lang.Throwable"),
        ("java.lang.RuntimeException", "java.lang.Exception"), ("java.lang.Error", "java.lang.Throwable"),
        ("java.lang.ArithmeticException", "java.lang.RuntimeException"),
        ("java.lang.NullPointerException", "java.lang.RuntimeException"),
        ("java.lang.IllegalStateException", "java.lang.RuntimeException"),
        ("java.lang.IllegalArgumentException", "java.lang.RuntimeException"),
        ("java.lang.NumberFormatException", "java.lang.IllegalArgumentException"),
        ("java.lang.ClassCastException", "java.lang.RuntimeException"),
        ("java.lang.ArrayIndexOutOfBoundsException", "java.lang.IndexOutOfBoundsException"),
        ("java.lang.IndexOutOfBoundsException", "java.lang.RuntimeException"),
        ("java.lang.NoSuchElementException", "java.lang.RuntimeException"),
        ("java.lang.UnsupportedOperationException", "java.lang.RuntimeException"),
        ("java.io.IOException", "java.lang.Exception"),
        ("java.lang.InterruptedException", "java.lang.Exception"),
        ("java.lang.ExceptionInInitializerError", "java.lang.LinkageError"),
        ("java.lang.LinkageError", "java.lang.Error"),
    ];
    for (q, parent) in excs {
        let mut ei = TypeInfo::empty(q, TypeKind::Class, true);
        ei.extends = Some(refr(parent));
        add(ei, &mut m);
    }
    m
}
fn JOptionVoid() -> JType { JType::Void }

struct Ctx {
    file_pkg: String,
    imports: Vec<String>,
    wildcard_pkgs: Vec<String>,
    cur_type: Option<String>,
    cur_type_params: Vec<String>,
    method_type_params: Vec<String>,
    scopes: Vec<HashMap<String, JType>>,
    assigned: Vec<HashSet<String>>,
    switch_stack: Vec<bool>, // true = expression switch
    in_static: bool,
}

pub fn analyze(units: &[CompilationUnit], _ctx: &ProjectContext) -> AnalysisOutcome {
    let mut prog = ResolvedProgram::default();
    for (q, info) in builtin_catalog() { prog.types.insert(q, info); }
    let mut diags: Vec<Diagnostic> = Vec::new();
    // index source types (top-level + nested)
    fn index_type(prog: &mut ResolvedProgram, td: &TypeDecl, pkg: &str, outer: Option<&str>, diags: &mut Vec<Diagnostic>) {
        let qualified = match outer {
            Some(o) => format!("{o}${}", td.name), // nested key uses $ internally; display name uses .
            None => if pkg.is_empty() { td.name.clone() } else { format!("{pkg}.{}", td.name) },
        };
        let display = qualified.replace('$', ".");
        if prog.types.contains_key(&display) && !prog.types[&display].built_in {
            diags.push(Diagnostic::error("JTR-E0201", format!("duplicate type {display}"), Some(td.span)));
        }
        let mut info = TypeInfo::empty(&display, td.kind, false);
        info.package = pkg.to_string();
        info.type_params = td.type_params.iter().map(|t| t.name.clone()).collect();
        info.extends = td.extends.clone();
        info.implements = td.implements.clone();
        info.outer = outer.map(|o| o.replace('$', "."));
        info.is_static_nested = outer.is_some() && td.modifiers.iter().any(|m| m == "static");
        for c in &td.enum_consts { info.enum_consts.push(c.name.clone()); }
        if td.kind == TypeKind::Enum {
            info.methods.push(MethodSig { name: "values".into(), ret: JType::Array(Box::new(JType::r#ref(&display))), params: vec![], type_params: vec![], varargs: false, mods: vec!["public".into(), "static".into()], owner: display.clone(), is_ctor: false });
            info.methods.push(MethodSig { name: "valueOf".into(), ret: JType::r#ref(&display), params: vec![JType::r#ref("java.lang.String")], type_params: vec![], varargs: false, mods: vec!["public".into(), "static".into()], owner: display.clone(), is_ctor: false });
        }
        prog.types.insert(display.clone(), info);
        for m in &td.members {
            if let Member::Nested(n) = m { index_type(prog, n, pkg, Some(&qualified), diags); }
        }
    }
    for u in units {
        let pkg = u.package.clone().unwrap_or_default();
        for td in &u.types { index_type(&mut prog, td, &pkg, None, &mut diags); }
    }
    // fill members/signatures
    fn fill_members(prog: &mut ResolvedProgram, td: &TypeDecl, pkg: &str, outer: Option<&str>) {
        let qualified = match outer { Some(o) => format!("{o}.${}", td.name), None => if pkg.is_empty() { td.name.clone() } else { format!("{pkg}.{}", td.name) } };
        let mut nested_pending: Vec<(TypeDecl, bool)> = Vec::new();
        if let Some(info) = prog.types.get_mut(&qualified) {
            for m in &td.members {
                match m {
                    Member::Field { ty, name, mods, .. } => info.fields.push(FieldSig { name: name.clone(), ty: ty.clone(), mods: mods.clone(), owner: qualified.clone() }),
                    Member::Method { ret, name, params, type_params, mods, .. } => {
                        info.methods.push(MethodSig { name: name.clone(), ret: ret.clone(), params: params.iter().map(|p| p.0.clone()).collect(), type_params: type_params.iter().map(|t| t.name.clone()).collect(), varargs: params.last().map(|p| p.2).unwrap_or(false), mods: mods.clone(), owner: qualified.clone(), is_ctor: false });
                    }
                    Member::Ctor { params, mods, .. } => {
                        info.methods.push(MethodSig { name: "<init>".into(), ret: JType::Void, params: params.iter().map(|p| p.0.clone()).collect(), type_params: vec![], varargs: params.last().map(|p| p.2).unwrap_or(false), mods: mods.clone(), owner: qualified.clone(), is_ctor: true });
                    }
                    Member::Nested(n) => {
                        let is_static = n.modifiers.iter().any(|x| x == "static");
                        nested_pending.push(((**n).clone(), is_static));
                    }
                    Member::InitBlock { .. } => {}
                }
            }
        }
        for (n, is_static) in nested_pending {
            let nq = format!("{qualified}.${}", n.name);
            if let Some(ni) = prog.types.get_mut(&nq) { ni.is_static_nested = is_static; ni.outer = Some(qualified.clone()); }
            fill_members(prog, &n, pkg, Some(&qualified));
        }
    }
    for u in units {
        let pkg = u.package.clone().unwrap_or_default();
        for td in &u.types { fill_members(&mut prog, td, &pkg, None); }
    }
    // resolve supertype refs + check bodies
    let mut checker = Checker { prog: &mut prog, diags: &mut diags };
    checker.run(units);
    AnalysisOutcome { program: prog, diagnostics: diags }
}

struct Checker<'a> { prog: &'a mut ResolvedProgram, diags: &'a mut Vec<Diagnostic> }

impl<'a> Checker<'a> {
    fn diag(&mut self, code: &str, msg: String, span: Option<jtr_model::Span>) {
        self.diags.push(Diagnostic::error(code, msg, span));
    }
    fn run(&mut self, units: &[CompilationUnit]) {
        for u in units {
            if let Some(m) = &u.module {
                self.diag("JTR-E0202", "JPMS module declarations are outside the v1 subset".to_string(), Some(m.span));
            }
            for imp in &u.imports {
                if imp.ends_with(".*") { continue; }
                let last = imp.rsplit('.').next().unwrap_or(imp.as_str());
                let looks_like_type = last.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false);
                if looks_like_type && !self.prog.types.contains_key(imp.as_str()) {
                    self.diag("JTR-E0201", format!("unresolved import {imp}"), None);
                }
            }
            let pkg = u.package.clone().unwrap_or_default();
            for td in &u.types { self.check_type(td, &pkg, u); }
        }
    }
    fn resolve_name(&self, name: &str, pkg: &str, imports: &[String], wildcards: &[String]) -> Option<String> {
        if name.contains('.') {
            if self.prog.types.contains_key(name) { return Some(name.to_string()); }
            // try last segment in pkg/imports
            let last = name.rsplit('.').next().unwrap_or(name);
            if let Some(r) = self.resolve_name(last, pkg, imports, wildcards) { return Some(r); }
            return None;
        }
        // same package / same simple name anywhere (small programs: search by suffix)
        let cand = if pkg.is_empty() { name.to_string() } else { format!("{pkg}.{name}") };
        if self.prog.types.contains_key(&cand) { return Some(cand); }
        for imp in imports {
            if imp.ends_with(&format!(".{name}")) { return Some(imp.clone()); }
        }
        for w in wildcards {
            let c = format!("{w}.{name}");
            if self.prog.types.contains_key(&c) { return Some(c); }
        }
        if self.prog.types.contains_key(name) { return Some(name.to_string()); }
        // java.lang implicit
        let jl = format!("java.lang.{name}");
        if self.prog.types.contains_key(&jl) { return Some(jl); }
        // any type with this simple name (nested types, single-main programs)
        for q in self.prog.types.keys() {
            if q.rsplit('.').next() == Some(name) { return Some(q.clone()); }
        }
        None
    }
    fn resolve_type(&mut self, ty: &JType, pkg: &str, imports: &[String], wildcards: &[String], type_params: &[String], span: Option<jtr_model::Span>) -> JType {
        match ty {
            JType::Primitive(_) | JType::Void | JType::Null | JType::Error => ty.clone(),
            JType::TypeVar(n) => {
                if type_params.iter().any(|t| t == n) { JType::TypeVar(n.clone()) } else { ty.clone() }
            }
            JType::Ref { qualified, args } => {
                if type_params.iter().any(|t| t == qualified) { return JType::TypeVar(qualified.clone()); }
                match self.resolve_name(qualified, pkg, imports, wildcards) {
                    Some(q) => JType::Ref { qualified: q, args: args.iter().map(|a| self.resolve_type(a, pkg, imports, wildcards, type_params, span)).collect() },
                    None => {
                        self.diag("JTR-E0201", format!("unresolved type {qualified}"), span);
                        JType::Ref { qualified: qualified.clone(), args: vec![] }
                    }
                }
            }
            JType::Array(e) => JType::Array(Box::new(self.resolve_type(e, pkg, imports, wildcards, type_params, span))),
            JType::Wildcard { upper, bound } => {
                if !upper { self.diag("JTR-E0202", "'? super' wildcards are outside the v1 subset".to_string(), span); }
                JType::Wildcard { upper: *upper, bound: Box::new(self.resolve_type(bound, pkg, imports, wildcards, type_params, span)) }
            }
            JType::Intersection(v) => JType::Intersection(v.iter().map(|t| self.resolve_type(t, pkg, imports, wildcards, type_params, span)).collect()),
        }
    }
    fn is_subtype(&self, from: &JType, to: &JType) -> bool {
        if from == to { return true; }
        if matches!(from, JType::Error) || matches!(to, JType::Error) { return true; }
        if matches!(from, JType::Null) { return !to.is_primitive() && !matches!(to, JType::Void); }
        if let JType::TypeVar(_) = from { return true; }
        if let JType::TypeVar(_) = to { return true; }
        match (from, to) {
            (JType::Primitive(a), JType::Primitive(b)) => widening_primitive(a, b),
            (JType::Primitive(p), JType::Ref { qualified, .. }) => boxing_equiv(p, to) || qualified == "java.lang.Object",
            (JType::Ref { .. }, JType::Primitive(_)) => boxing_equiv(&to.type_name(), from),
            (JType::Array(a), JType::Array(b)) => self.is_subtype(a, b),
            (JType::Array(_), JType::Ref { qualified, .. }) => qualified == "java.lang.Object" || qualified == "java.io.Serializable" || qualified == "java.lang.Cloneable",
            (JType::Ref { qualified: fq, .. }, JType::Ref { qualified: tq, .. }) => {
                if tq == "java.lang.Object" { return true; }
                let mut cur: Option<String> = Some(fq.clone());
                let mut seen = HashSet::new();
                while let Some(c) = cur {
                    if c == *tq { return true; }
                    if !seen.insert(c.clone()) { break; }
                    let info = match self.prog.types.get(&c) { Some(i) => i, None => break };
                    let mut next = None;
                    if let Some(JType::Ref { qualified: s, .. }) = &info.extends { next = Some(s.clone()); }
                    for it in &info.implements {
                        if let JType::Ref { qualified: iq, .. } = it { if *iq == *tq { return true; } }
                    }
                    // also interfaces of supertype handled next iteration via extends; interface-to-interface via extends field
                    cur = next;
                }
                // interface inheritance: extends stored as extends for interfaces too (index_type keeps extends)
                false
            }
            (JType::Wildcard { bound, .. }, _) => self.is_subtype(bound, to),
            (_, JType::Wildcard { bound, .. }) => self.is_subtype(from, bound),
            _ => false,
        }
    }
    fn assignable(&self, from: &JType, to: &JType) -> bool {
        if self.is_subtype(from, to) { return true; }
        // unchecked generic: Ref with same qualified name regardless args
        if let (JType::Ref { qualified: a, .. }, JType::Ref { qualified: b, .. }) = (from, to) {
            if a == b { return true; }
            // subtype via erasure
            return self.is_subtype(&JType::r#ref(a), &JType::r#ref(b));
        }
        false
    }
    fn all_methods(&self, qualified: &str) -> Vec<MethodSig> {
        let mut out: Vec<MethodSig> = Vec::new();
        let mut seen_sig: HashSet<String> = HashSet::new();
        let mut queue = vec![qualified.to_string()];
        let mut visited: HashSet<String> = HashSet::new();
        while let Some(q) = queue.pop() {
            if !visited.insert(q.clone()) { continue; }
            let info = match self.prog.types.get(&q) { Some(i) => i.clone(), None => continue };
            for mth in &info.methods {
                let sig = format!("{}({})", mth.name, mth.params.iter().map(|p| p.erasure().type_name()).collect::<Vec<_>>().join(","));
                if seen_sig.insert(sig) { out.push(mth.clone()); }
            }
            if let Some(JType::Ref { qualified: s, .. }) = info.extends { queue.push(s); }
            for it in &info.implements { if let JType::Ref { qualified: iq, .. } = it { queue.push(iq.clone()); } }
        }
        out
    }
    fn all_fields(&self, qualified: &str) -> Vec<FieldSig> {
        let mut out = Vec::new();
        let mut queue = vec![qualified.to_string()];
        let mut visited = HashSet::new();
        while let Some(q) = queue.pop() {
            if !visited.insert(q.clone()) { continue; }
            let info = match self.prog.types.get(&q) { Some(i) => i.clone(), None => continue };
            for f in &info.fields { if !out.iter().any(|x: &FieldSig| x.name == f.name) { out.push(f.clone()); } }
            if let Some(JType::Ref { qualified: s, .. }) = info.extends { queue.push(s); }
            for it in &info.implements { if let JType::Ref { qualified: iq, .. } = it { queue.push(iq.clone()); } }
        }
        out
    }
    fn subst(&self, ty: &JType, tparams: &[String], targs: &[JType]) -> JType {
        match ty {
            JType::TypeVar(n) => {
                if let Some(i) = tparams.iter().position(|t| t == n) { targs.get(i).cloned().unwrap_or_else(|| JType::r#ref("java.lang.Object")) } else { ty.clone() }
            }
            JType::Ref { qualified, args } => JType::Ref { qualified: qualified.clone(), args: args.iter().map(|a| self.subst(a, tparams, targs)).collect() },
            JType::Array(e) => JType::Array(Box::new(self.subst(e, tparams, targs))),
            JType::Wildcard { upper, bound } => JType::Wildcard { upper: *upper, bound: Box::new(self.subst(bound, tparams, targs)) },
            other => other.clone(),
        }
    }

    fn check_type(&mut self, td: &TypeDecl, pkg: &str, unit: &CompilationUnit) {
        let qualified = if pkg.is_empty() { td.name.clone() } else { format!("{pkg}.{}", td.name) };
        let mut imports: Vec<String> = Vec::new();
        let mut wildcards: Vec<String> = Vec::new();
        for imp in &unit.imports {
            if let Some(pfx) = imp.strip_suffix(".*") { wildcards.push(pfx.to_string()); } else { imports.push(imp.clone()); }
        }
        let tparams: Vec<String> = td.type_params.iter().map(|t| t.name.clone()).collect();
        if td.kind == TypeKind::Record {
            self.diag("JTR-E0202", format!("record {} is outside the v1 subset", td.name), Some(td.span));
        }
        if td.kind == TypeKind::AnnotationType {
            self.diag("JTR-E0202", format!("annotation type {} is outside the v1 subset", td.name), Some(td.span));
        }
        for member in &td.members {
            if let Member::Method { name, span: mspan, .. } = member {
                if name == "finalize" {
                    self.diag("JTR-E0202", format!("finalize() in {} is outside the v1 subset", td.name), Some(*mspan));
                }
            }
        }
        // resolve supertype refs (store back resolved in prog.types)
        let ext_res = td.extends.as_ref().map(|e| self.resolve_type(e, pkg, &imports, &wildcards, &tparams, Some(td.span)));
        let impl_res: Vec<JType> = td.implements.iter().map(|t| self.resolve_type(t, pkg, &imports, &wildcards, &tparams, Some(td.span))).collect();
        if let Some(info) = self.prog.types.get_mut(&qualified) {
            info.extends = ext_res.clone();
            info.implements = impl_res.clone();
        }
        // resolve member types in stored signatures (borrow released above)
        let mut fields_taken: Vec<FieldSig> = Vec::new();
        let mut meths_taken: Vec<MethodSig> = Vec::new();
        if let Some(info) = self.prog.types.get_mut(&qualified) {
            fields_taken = std::mem::take(&mut info.fields);
            meths_taken = std::mem::take(&mut info.methods);
        }
        for f in fields_taken.iter_mut() { let t = f.ty.clone(); f.ty = self.resolve_type(&t, pkg, &imports, &wildcards, &tparams, Some(td.span)); }
        for mth in meths_taken.iter_mut() {
            let r = mth.ret.clone(); mth.ret = self.resolve_type(&r, pkg, &imports, &wildcards, &tparams, Some(td.span));
            let mut ps: Vec<JType> = Vec::new();
            for p in mth.params.iter() { ps.push(self.resolve_type(p, pkg, &imports, &wildcards, &tparams, Some(td.span))); }
            mth.params = ps;
        }
        if let Some(info) = self.prog.types.get_mut(&qualified) {
            info.fields = fields_taken;
            info.methods = meths_taken;
        }
        // check bodies
        for member in &td.members {
            match member {
                Member::Method { ret: _, name, params, body, type_params, .. } => {
                    if let Some(stmts) = body {
                        let mtps: Vec<String> = type_params.iter().map(|t| t.name.clone()).collect();
                        let mut ctx = Ctx { file_pkg: pkg.to_string(), imports: imports.clone(), wildcard_pkgs: wildcards.clone(),
                            cur_type: Some(qualified.clone()), cur_type_params: tparams.clone(), method_type_params: mtps,
                            scopes: vec![HashMap::new()], assigned: vec![HashSet::new()], switch_stack: vec![], in_static: false };
                        for (pty, pname, _) in params { ctx.scopes[0].insert(pname.clone(), pty.clone()); ctx.assigned[0].insert(pname.clone()); }
                        let mut c = Checker2 { prog: &mut *self.prog, ctx: &mut ctx, diags: self.diags };
                        c.check_stmts(stmts, &qualified);
                    }
                }
                Member::Ctor { params, body, .. } => {
                    let mut ctx = Ctx { file_pkg: pkg.to_string(), imports: imports.clone(), wildcard_pkgs: wildcards.clone(),
                        cur_type: Some(qualified.clone()), cur_type_params: tparams.clone(), method_type_params: vec![],
                        scopes: vec![HashMap::new()], assigned: vec![HashSet::new()], switch_stack: vec![], in_static: false };
                    for (pty, pname, _) in params { ctx.scopes[0].insert(pname.clone(), pty.clone()); ctx.assigned[0].insert(pname.clone()); }
                    let mut c = Checker2 { prog: &mut *self.prog, ctx: &mut ctx, diags: self.diags };
                    c.check_stmts(body, &qualified);
                    
                }
                Member::Field { init, ty, .. } => {
                    if let Some(init) = init {
                        let mut ctx = Ctx { file_pkg: pkg.to_string(), imports: imports.clone(), wildcard_pkgs: wildcards.clone(),
                            cur_type: Some(qualified.clone()), cur_type_params: tparams.clone(), method_type_params: vec![],
                            scopes: vec![HashMap::new()], assigned: vec![HashSet::new()], switch_stack: vec![], in_static: ty.is_primitive() };
                        let mut c = Checker2 { prog: &mut *self.prog, ctx: &mut ctx, diags: self.diags };
                        let _ = c.check_expr(init);
                    }
                }
                Member::InitBlock { body, .. } => {
                    let mut ctx = Ctx { file_pkg: pkg.to_string(), imports: imports.clone(), wildcard_pkgs: wildcards.clone(),
                        cur_type: Some(qualified.clone()), cur_type_params: tparams.clone(), method_type_params: vec![],
                        scopes: vec![HashMap::new()], assigned: vec![HashSet::new()], switch_stack: vec![], in_static: false };
                    let mut c = Checker2 { prog: &mut *self.prog, ctx: &mut ctx, diags: self.diags };
                    c.check_stmts(body, &qualified);
                    
                }
                Member::Nested(nested) => {
                    // nested types share package/imports; qualified check via recursive path
                    let nested_pkg = pkg.to_string();
                    self.check_type(nested, &nested_pkg, unit);
                }
            }
        }
    }
}

struct Checker2<'a> { prog: &'a mut ResolvedProgram, ctx: &'a mut Ctx, diags: &'a mut Vec<Diagnostic> }
impl<'a> Checker2<'a> {
    fn diag(&mut self, code: &str, msg: String, span: Option<jtr_model::Span>) {
        self.diags.push(Diagnostic::error(code, msg, span));
    }
    fn lookup_var(&self, name: &str) -> Option<JType> {
        for sc in self.ctx.scopes.iter().rev() { if let Some(t) = sc.get(name) { return Some(t.clone()); } }
        None
    }
    fn is_assigned(&self, name: &str) -> bool {
        for s in self.ctx.assigned.iter().rev() { if s.contains(name) { return true; } }
        false
    }
    fn mark_assigned(&mut self, name: &str) {
        if let Some(s) = self.ctx.assigned.last_mut() { s.insert(name.to_string()); }
    }
    fn record(&mut self, e: &Expr, ty: JType) {
        self.prog.expr_types.insert((e.span().file, e.span().start, e.span().end), ty);
    }
    fn resolve(&mut self, ty: &JType, span: Option<jtr_model::Span>) -> JType {
        // delegate through a temp Checker-like resolution using prog types directly
        let pkg = self.ctx.file_pkg.clone();
        let imports = self.ctx.imports.clone();
        let wilds = self.ctx.wildcard_pkgs.clone();
        let mut tps = self.ctx.cur_type_params.clone();
        tps.extend(self.ctx.method_type_params.clone());
        // reuse Checker::resolve_type logic via standalone helper on prog
        resolve_type_in(self.prog, ty, &pkg, &imports, &wilds, &tps, span, self.diags)
    }
    fn check_stmts(&mut self, stmts: &[Stmt], owner: &str) {
        for s in stmts { self.check_stmt(s, owner); }
    }
    fn check_stmt(&mut self, s: &Stmt, owner: &str) {
        match s {
            Stmt::Block(body, _) => {
                self.ctx.scopes.push(HashMap::new()); self.ctx.assigned.push(HashSet::new());
                self.check_stmts(body, owner);
                self.ctx.scopes.pop(); self.ctx.assigned.pop();
            }
            Stmt::LocalDecl { ty, name, init, span } => {
                let rty = self.resolve(ty, Some(*span));
                if matches!(s, Stmt::LocalDecl { ty: t, .. } if t == &JType::r#ref("var")) {
                    // var: type from initializer
                }
                let mut final_ty = rty;
                if let Some(init) = init {
                    let ity = self.check_expr(init);
                    if final_ty == JType::r#ref("var") { final_ty = ity.clone(); }
                    else if !assignable_in(self.prog, &ity, &final_ty) && !const_narrowing_ok(init, &ity, &final_ty) {
                        self.diag("JTR-E0203", format!("type mismatch initializing {name}: {} vs {}", ity.type_name(), final_ty.type_name()), Some(init.span()));
                    }
                    self.mark_assigned(name);
                }
                if let Some(sc) = self.ctx.scopes.last_mut() { sc.insert(name.clone(), final_ty); }
                if init.is_none() {
                    // declared but not assigned: ensure not in assigned sets (shadow handling: remove from inner)
                    if let Some(a) = self.ctx.assigned.last_mut() { a.remove(name); }
                }
            }
            Stmt::ExprStmt(e) => { let _ = self.check_expr(e); }
            Stmt::If { cond, then, els, .. } => {
                let ct = self.check_expr(cond);
                if ct != prim("boolean") && ct != JType::Error && ct != refr("java.lang.Boolean") {
                    self.diag("JTR-E0203", format!("if condition must be boolean, got {}", ct.type_name()), Some(cond.span()));
                }
                let before: Vec<HashSet<String>> = self.ctx.assigned.clone();
                self.check_stmt(then, owner);
                let then_assigned = self.ctx.assigned.clone();
                self.ctx.assigned = before.clone();
                if let Some(els) = els {
                    self.check_stmt(els, owner);
                    // intersect then/else assigned
                    for (i, set) in self.ctx.assigned.iter_mut().enumerate() {
                        if i < then_assigned.len() { *set = set.intersection(&then_assigned[i]).cloned().collect(); }
                    }
                }
            }
            Stmt::While { cond, body, .. } => { let _ = self.check_expr(cond); self.check_stmt(body, owner); }
            Stmt::DoWhile { body, cond, .. } => { self.check_stmt(body, owner); let _ = self.check_expr(cond); }
            Stmt::For { init, cond, update, body, .. } => {
                self.ctx.scopes.push(HashMap::new()); self.ctx.assigned.push(HashSet::new());
                if let Some(i) = init { self.check_stmt(i, owner); }
                if let Some(c) = cond { let _ = self.check_expr(c); }
                for u in update { let _ = self.check_expr(u); }
                self.check_stmt(body, owner);
                self.ctx.scopes.pop(); self.ctx.assigned.pop();
            }
            Stmt::ForEach { ty, name, iter, body, span } => {
                let ity = self.check_expr(iter);
                let elem = match &ity {
                    JType::Array(e) => (**e).clone(),
                    JType::Ref { qualified, args } if qualified.contains("Collection") || qualified.contains("List") || qualified.contains("Iterable") => {
                        args.get(0).cloned().unwrap_or_else(|| refr("java.lang.Object"))
                    }
                    _ => refr("java.lang.Object"),
                };
                let rty = self.resolve(ty, Some(*span));
                self.ctx.scopes.push(HashMap::new()); self.ctx.assigned.push(HashSet::new());
                if let Some(sc) = self.ctx.scopes.last_mut() { sc.insert(name.clone(), if rty == JType::Error { elem } else { rty }); }
                self.mark_assigned(name);
                self.check_stmt(body, owner);
                self.ctx.scopes.pop(); self.ctx.assigned.pop();
            }
            Stmt::SwitchStmt { selector, form, arms, span } => {
                self.ctx.switch_stack.push(false); // statement context
                let sty = self.check_expr(selector);
                self.check_switch_arms(arms, &sty, form == "colon", *span, owner);
                self.ctx.switch_stack.pop();
            }
            Stmt::Return(e, _) => {
                if let Some(e) = e { let _ = self.check_expr(e); }
            }
            Stmt::Throw(e, _) => { let _ = self.check_expr(e); }
            Stmt::Try { body, resources, catches, finally, span } => {
                let mut catch_names = Vec::new();
                for (_ty, rn, init) in resources {
                    let it = self.check_expr(init);
                    let rty = self.resolve(ty_resolve_placeholder(_ty), Some(init.span()));
                    let _ = rty;
                    self.ctx.scopes.last_mut().map(|sc| sc.insert(rn.clone(), it.clone()));
                    self.mark_assigned(rn);
                    // AutoCloseable close() in finally generated by lowering; exceptions from close are unchecked-modeled
                    let _ = _ty;
                }
                for (tys, _, _) in catches {
                    for t in tys { catch_names.push(t.type_name()); }
                }
                let mut resolved_catch: Vec<String> = Vec::new();
                for (tys, _, _) in catches { for t in tys { resolved_catch.push(self.resolve(t, Some(*span)).type_name()); } }
                self.prog.catch_scopes.push((span.start, if resolved_catch.is_empty() { catch_names } else { resolved_catch }));
                self.ctx.scopes.push(HashMap::new()); self.ctx.assigned.push(HashSet::new());
                self.check_stmts(body, owner);
                self.ctx.scopes.pop(); self.ctx.assigned.pop();
                for (tys, pname, cbody) in catches {
                    self.ctx.scopes.push(HashMap::new()); self.ctx.assigned.push(HashSet::new());
                    let ct = tys.get(0).cloned().unwrap_or_else(|| refr("java.lang.Exception"));
                    let rct = self.resolve(&ct, Some(*span));
                    if let Some(sc) = self.ctx.scopes.last_mut() { sc.insert(pname.clone(), rct); }
                    self.mark_assigned(pname);
                    self.check_stmts(cbody, owner);
                    self.ctx.scopes.pop(); self.ctx.assigned.pop();
                }
                if let Some(fin) = finally { self.check_stmts(fin, owner); }
            }
            Stmt::Break(_, _) | Stmt::Continue(_, _) => {}
            Stmt::Yield(e, span) => {
                // C1: target = innermost enclosing switch *expression* in stack
                let has_target = self.ctx.switch_stack.iter().rev().any(|is_expr| *is_expr);
                if !has_target {
                    self.diag("JTR-E0204", "yield outside switch expression".into(), Some(*span));
                }
                let _ = self.check_expr(e);
            }
            Stmt::Labeled { stmt, .. } => self.check_stmt(stmt, owner),
            Stmt::Synchronized { span, .. } => {
                self.diag("JTR-E0202", "synchronized is outside the v1 subset".into(), Some(*span));
            }
            Stmt::Empty(_) | Stmt::Error(_) => {}
        }
    }
    fn check_switch_arms(&mut self, arms: &[java_parser::SwitchArm], selector_ty: &JType, is_colon: bool, _span: jtr_model::Span, owner: &str) {
        let mut seen_default = false;
        let mut seen_consts: HashSet<String> = HashSet::new();
        let mut enum_labels: HashSet<String> = HashSet::new();
        for arm in arms {
            for lab in &arm.labels {
                match lab {
                    SwitchLabel::Default(_) => {
                        if seen_default { self.diag("JTR-E0205", "duplicate default label".into(), None); }
                        seen_default = true;
                    }
                    SwitchLabel::Const(e) => {
                        let lt = self.check_expr(e);
                        let key = format!("const:{}", lt.type_name());
                        let _ = key;
                        // duplicate detection by literal text approximation via span expr debug is skipped;
                        // constant-fold duplicate check implemented for literal ints/strings:
                        let litkey = match e { Expr::Lit(Lit::Int(s), _) => Some(format!("int:{s}")), Expr::Lit(Lit::Str(s), _) => Some(format!("str:{s}")), _ => None };
                        if let Some(k) = litkey { if !seen_consts.insert(k) { self.diag("JTR-E0205", "duplicate case label".into(), Some(e.span())); } }
                        let _ = lt;
                    }
                    SwitchLabel::EnumName(n, sp) => {
                        if !enum_labels.insert(n.clone()) { self.diag("JTR-E0205", format!("duplicate enum label {n}"), Some(*sp)); }
                    }
                    SwitchLabel::Pattern { span, .. } => {
                        self.diag("JTR-E0202", "pattern switch labels are outside the v1 subset".into(), Some(*span));
                    }
                }
            }
            match &arm.body {
                SwitchBody::Colon(stmts) => { if !is_colon { self.diag("JTR-E0205", "colon arms only in statement switches".into(), Some(arm.span)); } self.check_stmts(stmts, owner); }
                SwitchBody::ArrowExpr(e) => { let _ = self.check_expr(e); }
                SwitchBody::ArrowBlock(stmts) => { self.check_stmts(stmts, owner); }
                SwitchBody::ArrowThrow(e) => { let _ = self.check_expr(e); }
            }
        }
        let _ = selector_ty;
    }
    fn check_expr(&mut self, e: &Expr) -> JType {
        let ty = self.check_expr_inner(e);
        self.record(e, ty.clone());
        ty
    }
    fn check_expr_inner(&mut self, e: &Expr) -> JType {
        match e {
            Expr::Lit(lit, _) => match lit {
                Lit::Int(_) => prim("int"), Lit::Long(_) => prim("long"), Lit::Float(_) => prim("float"),
                Lit::Double(_) => prim("double"), Lit::Bool(_) => prim("boolean"), Lit::Char(_, _) => prim("char"),
                Lit::Str(_) => refr("java.lang.String"), Lit::Null => JType::Null,
            },
            Expr::Name(parts, span) => self.check_name(parts, *span),
            Expr::This(_) => self.ctx.cur_type.as_ref().map(|q| refr(q)).unwrap_or(JType::Error),
            Expr::Super(_, span) => {
                let cur = self.ctx.cur_type.clone().unwrap_or_default();
                match self.prog.types.get(&cur).and_then(|i| i.extends.clone()) {
                    Some(t) => t, None => { self.diag("JTR-E0201", "super used in type with no superclass".into(), Some(*span)); JType::Error }
                }
            }
            Expr::FieldAccess { target, name, span } => {
                // TypeName.field (static / enum constant)
                if let Expr::Name(parts, _) = &**target {
                    let joined = parts.join(".");
                    if let Some(q) = self.prog.resolve_simple(&joined, &self.ctx.file_pkg, &self.ctx.imports, &self.ctx.wildcard_pkgs) {
                        if let Some(info) = self.prog.types.get(&q) {
                            if info.enum_consts.iter().any(|c| c == name) { return refr(&q); }
                            if let Some(f) = self.prog.all_fields_of(self.prog, &q).into_iter().find(|f| f.name == *name) { return f.ty; }
                        }
                    }
                }
                let tt = self.check_expr(target);
                self.field_type(&tt, name, *span)
            }
            Expr::ArrayAccess { target, index, span } => {
                let tt = self.check_expr(target); let _ = self.check_expr(index);
                match tt { JType::Array(es) => *es, JType::Ref { qualified, args } if qualified == "java.util.ArrayList" || qualified.contains("List") => args.get(0).cloned().unwrap_or_else(|| refr("java.lang.Object")), _ => { self.diag("JTR-E0203", "array access on non-array".into(), Some(*span)); JType::Error } }
            }
            Expr::ArrayCreate { ty, dims, init, span } => {
                for d in dims.iter().flatten() { let _ = self.check_expr(d); }
                if let Some(items) = init { for it in items { let _ = self.check_expr(it); } }
                if ty == &JType::Null {
                    // array initializer without creation type (standalone {..}) — type from context unknown here
                    return JType::Array(Box::new(JType::Error));
                }
                let et = self.resolve(ty, Some(*span));
                // dims count determines nesting: ty already includes one [] level from parser when written T[n];
                // parser builds Array(Array(...)) via repeated [] — trust ty as element-or-array base then wrap dims-1
                let mut result = et.clone();
                for _ in 0..dims.len() { result = JType::Array(Box::new(result)); }
                let _ = span;
                result
            }
            Expr::Cast { ty, expr, span } => {
                let et = self.check_expr(expr);
                let rt = self.resolve(ty, Some(*span));
                let et_is_object = et.type_name() == "java.lang.Object" || et.simple_name() == "Object" && !self.prog.types.contains_key(&et.type_name());
                let rt_is_object = rt.type_name() == "java.lang.Object" || rt.simple_name() == "Object" && !self.prog.types.contains_key(&rt.type_name());
                let unrelated_refs = matches!((&et, &rt),
                    (JType::Ref { .. }, JType::Ref { .. }))
                    && !et_is_object && !rt_is_object
                    && !assignable_in(self.prog, &et, &rt) && !assignable_in(self.prog, &rt, &et);
                if unrelated_refs && et != JType::Error && rt != JType::Error {
                    self.diag("JTR-E0203", format!("inconvertible cast {} -> {}", et.type_name(), rt.type_name()), Some(*span));
                }
                rt
            }
            Expr::Instanceof { expr, ty, pattern_var, span } => {
                let _ = self.check_expr(expr);
                let rt = self.resolve(ty, Some(*span));
                if let Some(pv) = pattern_var {
                    if let Some(sc) = self.ctx.scopes.last_mut() { sc.insert(pv.clone(), rt.clone()); }
                    self.mark_assigned(pv);
                }
                prim("boolean")
            }
            Expr::Binary { op, left, right, span } => {
                let lt = self.check_expr(left); let rt = self.check_expr(right);
                if op == "+" && (lt == refr("java.lang.String") || rt == refr("java.lang.String")) { return refr("java.lang.String"); }
                match op.as_str() {
                    "==" | "!=" | "<" | ">" | "<=" | ">=" | "&&" | "||" => prim("boolean"),
                    "&" | "|" | "^" => if lt == prim("boolean") && rt == prim("boolean") { prim("boolean") } else { numeric_promote(&lt, &rt) },
                    _ => numeric_promote(&lt, &rt),
                }
            }
            Expr::Unary { op, expr, .. } => {
                let et = self.check_expr(expr);
                match op.as_str() { "!" => prim("boolean"), _ => et }
            }
            Expr::Ternary { cond, a, b, .. } => {
                let _ = self.check_expr(cond);
                let at = self.check_expr(a); let bt = self.check_expr(b);
                if at == bt { at } else if assignable_in(self.prog, &at, &bt) { bt } else if assignable_in(self.prog, &bt, &at) { at } else { numeric_promote(&at, &bt) }
            }
            Expr::Assign { place, value, span } => {
                let vt = self.check_expr(value);
                let pt = self.check_expr(place);
                if let Expr::Name(parts, _) = &**place {
                    if parts.len() == 1 {
                        let n = &parts[0];
                        if self.lookup_var(n).is_some() && !self.is_assigned(n) {
                            // assignment defines it (definite assignment satisfied by this statement for later uses)
                        }
                        if self.lookup_var(n).is_some() { self.mark_assigned(n); }
                    }
                }
                if !assignable_in(self.prog, &vt, &pt) && vt != JType::Error && pt != JType::Error {
                    self.diag("JTR-E0203", format!("assignment type mismatch {} vs {}", vt.type_name(), pt.type_name()), Some(*span));
                }
                pt
            }
            Expr::CompoundAssign { place, value, .. } => {
                let _ = self.check_expr(place); self.check_expr(value)
            }
            Expr::IncDec { expr, .. } => self.check_expr(expr),
            Expr::ClassLit(ty, span) => { let _ = self.resolve(ty, Some(*span)); refr("java.lang.Class") }
            Expr::New { ty, args, anon, span } => {
                if anon.is_some() {
                    self.diag("JTR-E0202", "anonymous classes are outside the v1 subset".into(), Some(*span));
                    return JType::Error;
                }
                let rt = self.resolve(ty, Some(*span));
                let arg_tys: Vec<JType> = args.iter().map(|a| self.check_expr(a)).collect();
                // record ctor target by name
                let q = rt.erasure().type_name();
                self.prog.call_targets.insert((span.file, span.start, span.end), format!("{q}#<init>({})", arg_tys.iter().map(|t| t.erasure().type_name()).collect::<Vec<_>>().join(",")));
                rt
            }
            Expr::AnonymousClassNew { span, .. } => {
                self.diag("JTR-E0202", "anonymous classes are outside the v1 subset".into(), Some(*span));
                JType::Error
            }
            Expr::InnerNew { span, .. } => {
                self.diag("JTR-E0202", "non-static inner classes are outside the v1 subset".into(), Some(*span));
                JType::Error
            }
            Expr::Call { receiver, name, type_args: _, args, span } => {
                let arg_tys: Vec<JType> = args.iter().map(|a| self.check_expr(a)).collect();
                // static call via TypeName.name(...)
                if receiver.is_none() {
                    // try current type methods
                    if let Some(cur) = self.ctx.cur_type.clone() {
                        if let Some(sig) = self.resolve_call(&refr(&cur), name, &arg_tys, *span) { return sig.ret.clone(); }
                    }
                    // unqualified static via type name in name? Name exprs are receiver=None with name only
                    self.diag("JTR-E0201", format!("unresolved method {name}"), Some(*span));
                    return JType::Error;
                }
                let recv = receiver.as_ref().unwrap();
                // TypeName.method static access: receiver is Name resolving to a type with static method
                if let Expr::Name(parts, _) = &**recv {
                    let joined = parts.join(".");
                    if let Some(q) = self.prog.resolve_simple(&joined, &self.ctx.file_pkg, &self.ctx.imports, &self.ctx.wildcard_pkgs) {
                        if let Some(sig) = self.resolve_call(&refr(&q), name, &arg_tys, *span) {
                            // record static target with qualified owner for translator
                            self.prog.call_targets.insert((span.file, span.start, span.end), sig.key());
                            return sig.ret.clone();
                        }
                    }
                }
                let rt = self.check_expr(recv);
                match self.resolve_call(&rt, name, &arg_tys, *span) {
                    Some(sig) => sig.ret.clone(),
                    None => {
                        self.diag("JTR-E0201", format!("unresolved method {}.{}", rt.type_name(), name), Some(*span));
                        JType::Error
                    }
                }
            }
            Expr::SwitchExpr { selector, arms, span } => {
                self.ctx.switch_stack.push(true);
                let sty = self.check_expr(selector);
                let owner_s = self.ctx.cur_type.clone().unwrap_or_default();
                self.check_switch_arms(arms, &sty, false, *span, &owner_s);
                self.ctx.switch_stack.pop();
                // common type = first non-void arm expr type (approximation; semantic validation of exhaustiveness in check_switch_arms caller)
                let mut result = JType::Error;
                for arm in arms {
                    if let SwitchBody::ArrowExpr(e) = &arm.body { result = self.prog.expr_types.get(&(e.span().file, e.span().start, e.span().end)).cloned().unwrap_or(JType::Error); break; }
                }
                // exhaustiveness for enum selectors without default
                let has_default = arms.iter().any(|a| a.labels.iter().any(|l| matches!(l, SwitchLabel::Default(_))));
                if !has_default {
                    if let JType::Ref { qualified, .. } = &sty {
                        if let Some(info) = self.prog.types.get(qualified) {
                            if info.kind == TypeKind::Enum {
                                let covered: HashSet<String> = arms.iter().flat_map(|a| a.labels.iter().filter_map(|l| if let SwitchLabel::EnumName(n, _) = l { Some(n.clone()) } else { None })).collect();
                                if info.enum_consts.iter().any(|c| !covered.contains(c)) {
                                    self.diag("JTR-E0205", "switch expression not exhaustive over enum".into(), Some(*span));
                                }
                            }
                        }
                    }
                }
                result
            }
            Expr::LambdaUnsupported { span } => {
                self.diag("JTR-E0202", "lambdas/method references are outside the v1 subset".into(), Some(*span));
                JType::Error
            }
            Expr::Error(_) => JType::Error,
        }
    }
    fn check_name(&mut self, parts: &[String], span: jtr_model::Span) -> JType {
        if parts.len() == 1 {
            let n = &parts[0];
            if n == "var" { return JType::Error; }
            if let Some(t) = self.lookup_var(n) {
                if !self.is_assigned(n) {
                    self.diag("JTR-E0204", format!("variable {n} may not have been initialized"), Some(span));
                }
                return t;
            }
            if let Some(cur) = self.ctx.cur_type.clone() {
                if let Some(f) = self.prog.all_fields_of(self.prog, &cur).into_iter().find(|f| &f.name == n) {
                    return f.ty;
                }
                // enum constant of current type
                if let Some(info) = self.prog.types.get(&cur) {
                    if info.enum_consts.iter().any(|c| c == n) { return refr(&cur); }
                }
            }
            // type name used as value (e.g. class literal handled elsewhere; treat unresolved)
            self.diag("JTR-E0201", format!("unresolved name {n}"), Some(span));
            return JType::Error;
        }
        // qualified: TypeName.member or a.b.field chain
        let joined = parts.join(".");
        if let Some(q) = self.prog.resolve_simple(&joined, &self.ctx.file_pkg, &self.ctx.imports, &self.ctx.wildcard_pkgs) {
            // a type name used as value -> error type (class literals handled in parser)
            let _ = q;
            return JType::Error;
        }
        // split: longest type prefix + field chain
        for split in (1..parts.len()).rev() {
            let prefix = parts[..split].join(".");
            if let Some(q) = self.prog.resolve_simple(&prefix, &self.ctx.file_pkg, &self.ctx.imports, &self.ctx.wildcard_pkgs) {
                if let Some(info) = self.prog.types.get(&q) {
                    if info.enum_consts.iter().any(|c| c == &parts[split]) && split + 1 == parts.len() {
                        return refr(&q);
                    }
                }
                if let Some(f) = self.prog.all_fields_of(self.prog, &q).into_iter().find(|f| f.name == parts[split]) {
                    let mut t = f.ty;
                    for extra in &parts[split + 1..] {
                        t = self.field_type(&t, extra, span);
                    }
                    return t;
                }
            }
        }
        self.diag("JTR-E0201", format!("unresolved name {joined}"), Some(span));
        JType::Error
    }
    fn field_type(&mut self, recv: &JType, name: &str, span: jtr_model::Span) -> JType {
        if let JType::Array(_) = recv {
            if name == "length" { return prim("int"); }
        }
        let q = recv.erasure().type_name();
        if let Some(f) = self.prog.all_fields_of(self.prog, &q).into_iter().find(|f| f.name == name) {
            // substitute type args of receiver
            if let JType::Ref { args, .. } = recv {
                if let Some(info) = self.prog.types.get(&f.owner).cloned() {
                    return prog_subst_free(&f.ty, &info.type_params, args);
                }
            }
            return f.ty;
        }
        self.diag("JTR-E0201", format!("unresolved field {}.{}", recv.type_name(), name), Some(span));
        JType::Error
    }
    fn resolve_call(&mut self, recv: &JType, name: &str, arg_tys: &[JType], span: jtr_model::Span) -> Option<MethodSig> {
        let prog = &mut *self.prog;
        let candidates = prog.all_methods_of(prog, recv);
        let mut best: Option<(i32, MethodSig)> = None;
        let mut ambiguous = false;
        for cand in candidates.iter().filter(|m| m.name == name) {
            let score = prog.score_call(prog, cand, arg_tys, recv);
            match score {
                Some(s) => {
                    match &best {
                        None => best = Some((s, cand.clone())),
                        Some((bs, _)) if s < *bs => { best = Some((s, cand.clone())); ambiguous = false; }
                        Some((bs, _)) if s == *bs => { ambiguous = true; }
                        _ => {}
                    }
                }
                None => {}
            }
        }
        if ambiguous {
            self.diag("JTR-E0201", format!("ambiguous method call {name}"), Some(span));
            return None;
        }
        if let Some((_, sig)) = best {
            // substitute receiver type args into ret/params
            let mut out = sig.clone();
            if sig.owner == "java.util.Objects" && name == "requireNonNull" && !arg_tys.is_empty() { out.ret = arg_tys[0].clone(); }
            if out.ret == JType::r#ref("java.lang.Object") {
                if let JType::Ref { qualified, args } = recv {
                    let pick = match qualified.as_str() {
                        "java.util.HashMap" | "java.util.Map" => args.get(1),
                        _ => args.get(0),
                    };
                    if let Some(t) = pick { out.ret = t.clone(); }
                }
            }
            if let JType::Ref { qualified, args } = recv {
                if let Some(info) = prog.types.get(qualified).cloned() {
                    if !info.type_params.is_empty() && !args.is_empty() {
                        out.ret = prog_subst_free(&out.ret, &info.type_params, args);
                    }
                }
            }
            prog.call_targets.insert((span.file, span.start, span.end), out.key());
            return Some(out);
        }
        None
    }
}

fn ty_resolve_placeholder(t: &JType) -> &JType { t }

fn widening_primitive(from: &str, to: &str) -> bool {
    let order = ["byte", "short", "int", "long", "float", "double"];
    if from == "char" { return matches!(to, "int" | "long" | "float" | "double"); }
    if to == "char" { return false; }
    match (order.iter().position(|x| *x == from), order.iter().position(|x| *x == to)) {
        (Some(a), Some(b)) => a <= b,
        _ => from == to,
    }
}
fn boxing_equiv(prim_name: &str, ty: &JType) -> bool {
    let q = ty.erasure().type_name();
    matches!((prim_name, q.as_str()),
        ("int", "java.lang.Integer") | ("long", "java.lang.Long") | ("double", "java.lang.Double")
        | ("float", "java.lang.Float") | ("boolean", "java.lang.Boolean") | ("char", "java.lang.Character")
        | ("byte", "java.lang.Byte") | ("short", "java.lang.Short"))
}
fn numeric_promote(a: &JType, b: &JType) -> JType {
    let (x, y) = (a.type_name(), b.type_name());
    let (x, y) = (x.as_str(), y.as_str());
    if x == "double" || y == "double" { return prim("double"); }
    if x == "float" || y == "float" { return prim("float"); }
    if x == "long" || y == "long" { return prim("long"); }
    prim("int")
}

fn resolve_type_in(prog: &ResolvedProgram, ty: &JType, pkg: &str, imports: &[String], wildcards: &[String], type_params: &[String], span: Option<jtr_model::Span>, diags: &mut Vec<Diagnostic>) -> JType {
    match ty {
        JType::Primitive(_) | JType::Void | JType::Null | JType::Error => ty.clone(),
        JType::Ref { qualified, args } => {
            if type_params.iter().any(|t| t == qualified) { return JType::TypeVar(qualified.clone()); }
            match prog.resolve_simple(qualified, pkg, imports, wildcards) {
                Some(q) => JType::Ref { qualified: q, args: args.iter().map(|a| resolve_type_in(prog, a, pkg, imports, wildcards, type_params, span, diags)).collect() },
                None => { diags.push(Diagnostic::error("JTR-E0201", format!("unresolved type {qualified}"), span)); JType::Ref { qualified: qualified.clone(), args: vec![] } }
            }
        }
        JType::Array(e) => JType::Array(Box::new(resolve_type_in(prog, e, pkg, imports, wildcards, type_params, span, diags))),
        JType::Wildcard { upper, bound } => {
            if !upper { diags.push(Diagnostic::error("JTR-E0202", "'? super' wildcards are outside the v1 subset".to_string(), span)); }
            JType::Wildcard { upper: *upper, bound: Box::new(resolve_type_in(prog, bound, pkg, imports, wildcards, type_params, span, diags)) }
        }
        JType::Intersection(v) => JType::Intersection(v.iter().map(|t| resolve_type_in(prog, t, pkg, imports, wildcards, type_params, span, diags)).collect()),
        JType::TypeVar(n) => if type_params.iter().any(|t| t == n) { JType::TypeVar(n.clone()) } else { ty.clone() },
    }
}

fn prog_subst_free(ty: &JType, tparams: &[String], targs: &[JType]) -> JType {
    match ty {
        JType::TypeVar(n) => tparams.iter().position(|t| t == n).and_then(|i| targs.get(i).cloned()).unwrap_or_else(|| ty.clone()),
        JType::Ref { qualified, args } => JType::Ref { qualified: qualified.clone(), args: args.iter().map(|a| prog_subst_free(a, tparams, targs)).collect() },
        JType::Array(e) => JType::Array(Box::new(prog_subst_free(e, tparams, targs))),
        JType::Wildcard { upper, bound } => JType::Wildcard { upper: *upper, bound: Box::new(prog_subst_free(bound, tparams, targs)) },
        other => other.clone(),
    }
}

// Free helpers operating on ResolvedProgram (methods can't be added to foreign impl in same crate? same crate fine via inherent impl below)
impl ResolvedProgram {
    pub fn resolve_simple(&self, name: &str, pkg: &str, imports: &[String], wildcards: &[String]) -> Option<String> {
        if name.contains('.') {
            if self.types.contains_key(name) { return Some(name.to_string()); }
            let last = name.rsplit('.').next().unwrap_or(name);
            return self.resolve_simple(last, pkg, imports, wildcards);
        }
        let cand = if pkg.is_empty() { name.to_string() } else { format!("{pkg}.{name}") };
        if self.types.contains_key(&cand) { return Some(cand); }
        for imp in imports { if imp.ends_with(&format!(".{name}")) { return Some(imp.clone()); } }
        for w in wildcards { let c = format!("{w}.{name}"); if self.types.contains_key(&c) { return Some(c); } }
        if self.types.contains_key(name) { return Some(name.to_string()); }
        let jl = format!("java.lang.{name}");
        if self.types.contains_key(&jl) { return Some(jl); }
        None
    }
    pub fn all_fields_of(&self, prog: &ResolvedProgram, qualified: &str) -> Vec<FieldSig> {
        // delegate to Checker logic duplicated here via free fn to avoid borrow cycles in signatures
        let mut out = Vec::new();
        let mut queue = vec![qualified.to_string()];
        let mut visited = HashSet::new();
        while let Some(q) = queue.pop() {
            if !visited.insert(q.clone()) { continue; }
            let info = match prog.types.get(&q) { Some(i) => i.clone(), None => continue };
            for f in &info.fields { if !out.iter().any(|x: &FieldSig| x.name == f.name) { out.push(f.clone()); } }
            if let Some(JType::Ref { qualified: s, .. }) = info.extends { queue.push(s); }
            for it in &info.implements { if let JType::Ref { qualified: iq, .. } = it { queue.push(iq.clone()); } }
        }
        out
    }
    pub fn all_methods_of(&self, prog: &ResolvedProgram, recv: &JType) -> Vec<MethodSig> {
        let qualified = recv.erasure().type_name();
        let mut out: Vec<MethodSig> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut queue = vec![qualified.clone()];
        let mut visited = HashSet::new();
        while let Some(q) = queue.pop() {
            if !visited.insert(q.clone()) { continue; }
            let info = match prog.types.get(&q) { Some(i) => i.clone(), None => continue };
            for mth in &info.methods {
                let sig = format!("{}({})", mth.name, mth.params.iter().map(|p| p.erasure().type_name()).collect::<Vec<_>>().join(","));
                if seen.insert(sig) { out.push(mth.clone()); }
            }
            if let Some(JType::Ref { qualified: s, .. }) = info.extends { queue.push(s); }
            for it in &info.implements { if let JType::Ref { qualified: iq, .. } = it { queue.push(iq.clone()); } }
        }
        out
    }
    pub fn prog_assignable(&self, from: &JType, to: &JType) -> bool {
        assignable_in(self, from, to)
    }
    pub fn prog_subst(&self, ty: &JType, tparams: &[String], targs: &[JType]) -> JType {
        prog_subst_free(ty, tparams, targs)
    }
    pub fn score_call(&self, prog: &ResolvedProgram, cand: &MethodSig, arg_tys: &[JType], recv: &JType) -> Option<i32> {
        score_call_in(prog, cand, arg_tys, recv)
    }
}

/// Java §5.2 assignment conversion includes narrowing of constant
/// expressions to byte/short/char when the value fits.
fn const_narrowing_ok(init: &Expr, ity: &JType, target: &JType) -> bool {
    fn int_const(e: &Expr) -> Option<i64> {
        match e {
            Expr::Lit(crate::Lit::Int(s), _) => s.replace('_', "").parse::<i64>().ok(),
            Expr::Lit(crate::Lit::Char(v, _), _) => Some(*v as i64),
            Expr::Unary { op, expr, .. } if op == "-" => int_const(expr).map(|v| -v),
            Expr::Unary { op, expr, .. } if op == "+" => int_const(expr),
            _ => None,
        }
    }
    let (lo, hi) = match target {
        JType::Primitive(p) if p == "byte" => (-128i64, 127i64),
        JType::Primitive(p) if p == "short" => (-32768i64, 32767i64),
        JType::Primitive(p) if p == "char" => (0i64, 65535i64),
        _ => return false,
    };
    if *ity != prim("int") && *ity != prim("char") { return false; }
    match int_const(init) { Some(v) => (lo..=hi).contains(&v), None => false }
}

fn assignable_in(prog: &ResolvedProgram, from: &JType, to: &JType) -> bool {
    if from == to { return true; }
    if matches!(from, JType::Error) || matches!(to, JType::Error) { return true; }
    if matches!(from, JType::Null) { return !to.is_primitive() && !matches!(to, JType::Void); }
    if matches!(from, JType::TypeVar(_)) || matches!(to, JType::TypeVar(_)) { return true; }
    match (from, to) {
        (JType::Primitive(a), JType::Primitive(b)) => widening_primitive(a, b),
        (JType::Primitive(p), JType::Ref { qualified, .. }) => boxing_equiv(p, to) || qualified == "java.lang.Object",
        (JType::Ref { .. }, JType::Primitive(_)) => boxing_equiv(&to.type_name(), from),
        (JType::Array(a), JType::Array(b)) => assignable_in(prog, a, b),
        (JType::Ref { qualified: fq, .. }, JType::Ref { qualified: tq, .. }) => {
            if fq == tq { return true; }
            if tq == "java.lang.Object" { return true; }
            let mut cur: Option<String> = Some(fq.clone());
            let mut seen = HashSet::new();
            while let Some(c) = cur {
                if c == *tq { return true; }
                if !seen.insert(c.clone()) { break; }
                let info = match prog.types.get(&c) { Some(i) => i, None => break };
                let mut next = None;
                if let Some(JType::Ref { qualified: s, .. }) = &info.extends { next = Some(s.clone()); }
                for it in &info.implements { if let JType::Ref { qualified: iq, .. } = it { if *iq == *tq { return true; } } }
                cur = next;
            }
            false
        }
        (JType::Wildcard { bound, .. }, _) => assignable_in(prog, bound, to),
        (_, JType::Wildcard { bound, .. }) => assignable_in(prog, from, bound),
        _ => false,
    }
}

fn score_call_in(prog: &ResolvedProgram, cand: &MethodSig, arg_tys: &[JType], recv: &JType) -> Option<i32> {
    // substitute receiver type args into candidate params for scoring
    let targs: Vec<JType> = if let JType::Ref { args, .. } = recv { args.clone() } else { vec![] };
    let owner_params: Vec<String> = prog.types.get(&cand.owner).map(|i| i.type_params.clone()).unwrap_or_default();
    let params: Vec<JType> = cand.params.iter().map(|p| prog_subst_free(p, &owner_params, &targs)).collect();
    let variadic = cand.varargs || (cand.owner == "java.util.Arrays" && cand.name == "asList") || (cand.owner == "java.lang.String" && cand.name == "join");
    if variadic {
        if arg_tys.len() < params.len().saturating_sub(1) { return None; }
    } else if arg_tys.len() != params.len() { return None; }
    let mut score = 0i32;
    for (i, at) in arg_tys.iter().enumerate() {
        let pt = if variadic && i >= params.len() - 1 && !params.is_empty() {
            match &params[params.len() - 1] { JType::Array(e) => (**e).clone(), other => other.clone() }
        } else { params.get(i).cloned().unwrap_or(JType::Error) };
        if at == &pt { score += 0; }
        else if pt.erasure() == JType::r#ref("java.lang.Object") && assignable_in(prog, at, &pt) { score += 2; }
        else if assignable_in(prog, at, &pt) { score += 1; }
        else { return None; }
    }
    Some(score)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inherited_methods(prog: &mut ResolvedProgram, qualified: &str) -> Vec<MethodSig> {
        let mut diags: Vec<Diagnostic> = Vec::new();
        let checker = Checker { prog, diags: &mut diags };
        checker.all_methods(qualified)
    }

    fn catalog_prog() -> ResolvedProgram {
        ResolvedProgram { types: builtin_catalog(), expr_types: HashMap::new(), call_targets: HashMap::new(), catch_scopes: vec![] }
    }

    fn named<'a>(methods: &'a [MethodSig], name: &str) -> Vec<&'a MethodSig> {
        methods.iter().filter(|m| m.name == name).collect()
    }

    #[test]
    fn throwable_inherited_to_string_and_get_message() {
        // Throwable declares toString()/getMessage(); every builtin
        // exception subclass inherits exactly one of each (owner =
        // Throwable), shadowing Object.toString.
        let mut prog = catalog_prog();
        for q in ["java.lang.Throwable", "java.lang.Exception", "java.lang.RuntimeException",
                  "java.lang.IllegalStateException", "java.lang.InterruptedException",
                  "java.lang.LinkageError", "java.lang.ExceptionInInitializerError"] {
            let ms = inherited_methods(&mut prog, q);
            let ts = named(&ms, "toString");
            assert_eq!(ts.len(), 1, "{q}: expected exactly one inherited toString, got {:?}", ts.iter().map(|m| &m.owner).collect::<Vec<_>>());
            assert_eq!(ts[0].owner, "java.lang.Throwable", "{q}: toString owner");
            assert_eq!(ts[0].ret, refr("java.lang.String"), "{q}: toString return");
            let gm = named(&ms, "getMessage");
            assert_eq!(gm.len(), 1, "{q}: expected exactly one inherited getMessage");
            assert_eq!(gm[0].owner, "java.lang.Throwable", "{q}: getMessage owner");
            assert_eq!(gm[0].ret, refr("java.lang.String"), "{q}: getMessage return");
        }
    }

    #[test]
    fn throwable_subclass_override_wins() {
        // A user subclass override shadows Throwable's declaration (exactly
        // one sig survives); the non-overridden sibling still inherits.
        let mut prog = catalog_prog();
        let s = "java.lang.String";

        let mut a = TypeInfo::empty("com.example.MyEx", TypeKind::Class, false);
        a.extends = Some(refr("java.lang.Exception"));
        a.methods = vec![msig("com.example.MyEx", "toString", refr(s), &[])];
        prog.types.insert(a.qualified.clone(), a);

        let mut b = TypeInfo::empty("com.example.MyOther", TypeKind::Class, false);
        b.extends = Some(refr("java.lang.RuntimeException"));
        b.methods = vec![msig("com.example.MyOther", "getMessage", refr(s), &[])];
        prog.types.insert(b.qualified.clone(), b);

        let ma = inherited_methods(&mut prog, "com.example.MyEx");
        let ta = named(&ma, "toString");
        assert_eq!(ta.len(), 1);
        assert_eq!(ta[0].owner, "com.example.MyEx", "own toString must shadow Throwable's");
        let ga = named(&ma, "getMessage");
        assert_eq!(ga.len(), 1);
        assert_eq!(ga[0].owner, "java.lang.Throwable", "getMessage still inherited");

        let mb = inherited_methods(&mut prog, "com.example.MyOther");
        let gb = named(&mb, "getMessage");
        assert_eq!(gb.len(), 1);
        assert_eq!(gb[0].owner, "com.example.MyOther", "own getMessage must shadow Throwable's");
        let tb = named(&mb, "toString");
        assert_eq!(tb.len(), 1);
        assert_eq!(tb[0].owner, "java.lang.Throwable", "toString still inherited");
    }

    #[test]
    fn exception_catalog_spelling_and_hierarchy() {
        let prog = catalog_prog();
        assert!(prog.types.contains_key("java.lang.InterruptedException"), "correct InterruptedException spelling must be catalogued");
        assert!(!prog.types.contains_key("java.langInterruptedException"), "misspelled key must not exist");

        let parent = |q: &str| -> String {
            match &prog.types.get(q).unwrap_or_else(|| panic!("{q} missing from catalog")).extends {
                Some(JType::Ref { qualified, .. }) => qualified.clone(),
                other => panic!("{q}: expected Ref parent, got {other:?}"),
            }
        };
        assert_eq!(parent("java.lang.Throwable"), "java.lang.Object");
        assert_eq!(parent("java.lang.Exception"), "java.lang.Throwable");
        assert_eq!(parent("java.lang.Error"), "java.lang.Throwable");
        assert_eq!(parent("java.lang.InterruptedException"), "java.lang.Exception");
        assert_eq!(parent("java.lang.LinkageError"), "java.lang.Error");
        assert_eq!(parent("java.lang.ExceptionInInitializerError"), "java.lang.LinkageError");
    }
}
