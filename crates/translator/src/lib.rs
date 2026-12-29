//! Translator: typed Java IR -> Rust-oriented code (syn items).
//! Memory model B (OD-02 spike winner by rubric): concrete objects are
//! `Rc<Struct>` with per-field `RefCell`s; supertype/interface-typed
//! values are `Rc<dyn Trait>`. See gate-1 spike report in completion pkg.

use compatibility::{base_rust_type, sanitize_ident, sanitize_ty_name, trait_name, CallMap};
use java_ir::*;
use jtr_model::{Diagnostic, JType};
use semantic::ResolvedProgram;
use std::collections::HashMap;

pub struct GeneratedFile { pub items: Vec<syn::Item> }
pub struct TranslateOutcome {
    pub lib_items: Vec<syn::Item>,
    pub binaries: Vec<(String, Vec<syn::Item>)>,
    pub diagnostics: Vec<Diagnostic>,
}

fn pe(s: &str) -> syn::Expr {
    syn::parse_str(s).unwrap_or_else(|_| syn::parse_str("panic!(\"internal codegen failure\")").expect("fallback expr must parse"))
}
fn pt(s: &str) -> syn::Type { syn::parse_str(s).unwrap_or_else(|_| syn::parse_str("i32").unwrap()) }
fn pitem(s: &str) -> syn::Item {
    syn::parse_str(s).unwrap_or_else(|_| syn::parse_str("compile_error!(\"internal codegen item parse failure\");").expect("fallback item must parse"))
}
fn pstmts(s: &str) -> Vec<syn::Stmt> {
    // Parse as a function body rather than a bare block. syn's Block parser
    // treats a leading block-like statement as the potential start of a
    // longer expression statement and can silently stop there; a fn body
    // is parsed to its closing brace, so the full generated sequence is
    // preserved.
    //
    // Glue containing `break 'label` / `continue 'label` to labels defined
    // by the *caller* fails fn-body parsing in syn ("cannot parse string
    // into token stream" from the lifetime lexer when the arm body is a
    // bare labeled break). Parse such glue as a single expression instead:
    // an expression context accepts labeled breaks, and the resulting
    // ExprMatch/ExprIfLet becomes one statement.
    // Expression-first: the completion dispatch (an `if let` containing
    // labeled breaks to caller-defined labels) fails the fn-body wrapper
    // parse in syn, while a direct expression parse accepts it.
    if let Ok(expr) = syn::parse_str::<syn::Expr>(s) {
        return vec![syn::Stmt::Expr(expr, None)];
    }
    let wrapped = format!("fn __jtr_parse {{ {s} }}");
    if let Ok(item) = syn::parse_str::<syn::ItemFn>(&wrapped) {
        return item.block.stmts;
    }
    syn::parse_str::<syn::Block>(&format!("{{ {s} }}")).map(|b| b.stmts).unwrap_or_default()
}

/// Append already-constructed statements for one generated try lowering.
/// Prefer the original `syn::Stmt` values; only the small amount of glue
/// around them (result match, finally, completion dispatch) is parsed from
/// text, one statement at a time so no sequence can be truncated.
fn push_parsed_stmt(out: &mut Vec<syn::Stmt>, s: &str) {
    let stmts = pstmts(s);
    debug_assert!(!stmts.is_empty(), "generated try glue must parse: {s}");
    out.extend(stmts);
}

pub fn translate(doc: &IrDocument, prog: &ResolvedProgram) -> TranslateOutcome {
    register_ir_types(doc);
    let mut tr = Translator { prog, diags: Vec::new(), counter: 0 };
    let mut items: Vec<syn::Item> = Vec::new();
    items.push(pitem("use std::cell::RefCell;"));
    items.push(pitem("use std::rc::Rc;"));
    let mut binaries: Vec<(String, Vec<syn::Item>)> = Vec::new();
    for module in &doc.modules {
        if !module.complete { continue; }
        let mut mod_items: Vec<syn::Item> = Vec::new();
        for ty in &module.types {
            mod_items.extend(tr.gen_type(ty));
            if let Some(main_ty) = ty.methods.iter().find(|m| m.name == "main") {
                let _ = main_ty;
                let class_simple = ty.qualified.rsplit('.').next().unwrap_or(&ty.qualified).to_string();
                let path = module_path(&module.package, &class_simple);
                let bin_name = sanitize_ty_name(&class_simple);
                let static_calls: Vec<String> = module.types.iter()
                    .filter(|t| t.initializers.iter().any(|i| i.is_static) || t.fields.iter().any(|f| f.mods.iter().any(|m| m == "static") && f.init.is_some()))
                    .map(|t| format!("{}::java_static_init();", module_path(&module.package, t.qualified.rsplit('.').next().unwrap_or(&t.qualified))))
                    .collect();
                binaries.push((bin_name, vec![pitem(&format!("fn main() {{ {} {path}::java_main(); }}", static_calls.join(" ")))]));
            }
        }
        if module.package.is_empty() {
            items.extend(mod_items);
        } else {
            let mut inner = String::new();
            inner.push_str("pub mod __pkg {\n");
            for it in &mod_items { inner.push_str(&quote::ToTokens::to_token_stream(it).to_string()); inner.push('\n'); }
            inner.push('}');
            // nested modules by package segments
            let segs: Vec<String> = module.package.split('.').map(|s| sanitize_ident(s)).collect();
            let mut wrapped = inner;
            for seg in segs.iter().rev() { wrapped = format!("pub mod {seg} {{ {wrapped} }}"); }
            items.push(pitem(&wrapped));
        }
    }
    TranslateOutcome { lib_items: items, binaries, diagnostics: tr.diags }
}

fn module_path(pkg: &str, class: &str) -> String {
    if pkg.is_empty() { sanitize_ty_name(class) } else {
        format!("{}::{}", pkg.split('.').map(sanitize_ident).collect::<Vec<_>>().join("::"), sanitize_ty_name(class))
    }
}

struct Translator<'a> {
    prog: &'a ResolvedProgram,
    diags: Vec<Diagnostic>,
    counter: u32,
}
#[derive(Clone, PartialEq)]
enum CtxKind { Loop(Option<String>), SwitchStmt(String), SwitchExpr(String), TryCatch }
struct GenCtx {
    owner: String,
    type_params: Vec<String>,
    method_params: Vec<String>,
    ret_ty: JType,
    throws: bool,
    labels: Vec<String>,
    breakables: Vec<CtxKind>,
    in_try_closure: bool,
    fresh: u32,
    locals: Vec<String>,
    in_ctor: bool,
    continue_targets: Vec<Option<String>>,
    in_trait: bool,
    in_static: bool,
    /// Name of the try-completion slot variable when generating a try body
    /// that contains return/break/continue crossing statements.
    try_slot: Option<String>,
    /// Number of enclosing breakable constructs (loops/switches) at the
    /// point where the current try body began; crossing = targets outside.
    try_boundary_depth: usize,
    /// Number of labels in scope when the current try body began; a labeled
    /// break/continue crosses iff its label is at or before this depth.
    try_label_depth: usize,
}

#[derive(Clone, PartialEq)]
enum TryCompletion { Normal, Return, Break(String), Continue(String) }

impl<'a> Translator<'a> {
    fn diag(&mut self, code: &str, msg: String) { self.diags.push(Diagnostic::error(code, msg, None)); }
    fn fresh(&mut self, ctx: &mut GenCtx) -> String { self.counter += 1; ctx.fresh += 1; format!("__t{}", ctx.fresh) }

    // ---------- type mapping ----------
    fn stored_type(&self, ty: &JType) -> String {
        match ty {
            JType::Primitive(_) | JType::Void => base_rust_type(ty, self.prog),
            JType::Null | JType::Error => "i32".into(),
            JType::TypeVar(n) => sanitize_ty_name(n),
            JType::Array(e) => {
                let inner = if matches!(**e, JType::Array(_)) { format!("Option<{}>", self.stored_type(e)) } else { self.stored_type(e) };
                format!("java_compat::JavaArray<{inner}>")
            }
            JType::Wildcard { bound, .. } => self.stored_type(bound),
            JType::Intersection(v) => v.first().map(|t| self.stored_type(t)).unwrap_or_else(|| "i32".into()),
            JType::Ref { qualified, args } => self.ref_stored(qualified, args),
        }
    }
    fn ref_stored(&self, qualified: &str, args: &[JType]) -> String {
        match qualified {
            "java.lang.String" => "String".into(),
            "java.lang.Integer" | "java.lang.Long" | "java.lang.Double" | "java.lang.Float"
            | "java.lang.Boolean" | "java.lang.Character" | "java.lang.Byte" | "java.lang.Short" => base_rust_type(&JType::r#ref(qualified), self.prog),
            "java.lang.Object" => "Rc<dyn std::any::Any>".into(),
            "java.util.ArrayList" | "java.util.List" | "java.util.Collection" => {
                let a = args.get(0).map(|t| self.stored_type(t)).unwrap_or_else(|| "i32".into());
                format!("java_compat::JavaArrayList<{a}>")
            }
            "java.util.HashMap" | "java.util.Map" => {
                let k = args.get(0).map(|t| self.stored_type(t)).unwrap_or_else(|| "String".into());
                let v = args.get(1).map(|t| self.stored_type(t)).unwrap_or_else(|| "i32".into());
                format!("java_compat::JavaHashMap<{k}, {v}>")
            }
            "java.util.HashSet" | "java.util.Set" => {
                let a = args.get(0).map(|t| self.stored_type(t)).unwrap_or_else(|| "String".into());
                format!("java_compat::JavaHashSet<{a}>")
            }
            "java.util.Optional" => { let a = args.get(0).map(|t| self.stored_type(t)).unwrap_or_else(|| "String".into()); format!("Option<{a}>") }
            "java.util.Random" => "java_compat::JavaRandom".into(),
            "java.lang.StringBuilder" => "java_compat::JavaStringBuilder".into(),
            _ => {
                if self.is_enum(qualified) { return sanitize_ty_name(qualified.rsplit('.').next().unwrap_or(qualified)); }
                if self.is_dyn_type(qualified) {
                    format!("Rc<dyn {}>", trait_name(qualified))
                } else {
                    let simple = sanitize_ty_name(qualified.rsplit('.').next().unwrap_or(qualified));
                    let targs: Vec<String> = args.iter().map(|a| self.stored_type(a)).collect();
                    if targs.is_empty() { format!("Rc<{simple}>") } else { format!("Rc<{}<{}>>", simple, targs.join(", ")) }
                }
            }
        }
    }
    fn handle_type(&self, ty: &JType) -> String {
        // variable/parameter/return type
        match ty {
            JType::Ref { qualified, args } => {
                match qualified.as_str() {
                    "java.lang.String" | "java.util.ArrayList" | "java.util.List" | "java.util.Collection" | "java.util.HashMap" | "java.util.Map" | "java.util.HashSet" | "java.util.Set"
                    | "java.util.Optional" | "java.util.Random" | "java.lang.StringBuilder"
                    | "java.lang.Integer" | "java.lang.Long" | "java.lang.Double" | "java.lang.Float"
                    | "java.lang.Boolean" | "java.lang.Character" | "java.lang.Byte" | "java.lang.Short"
                    | "java.lang.Object" => {
                        // containers/strings are values in generated code; ref-stored wraps objects but
                        // top-level locals of concrete class types use Rc handles; compat types are values.
                        if self.is_enum(qualified) { self.stored_type(ty) } else { self.stored_type(ty) }
                    }
                    _ => {
                        if self.is_enum(qualified) { self.stored_type(ty) }
                        else if self.is_dyn_type(qualified) { format!("Rc<dyn {}>", trait_name(qualified)) }
                        else { self.ref_stored(qualified, args) }
                    }
                }
            }
            _ => self.stored_type(ty),
        }
    }
    fn is_enum(&self, q: &str) -> bool {
        self.prog.types.get(q).map(|i| i.kind == java_parser::TypeKind::Enum).unwrap_or(false)
    }
    fn is_dyn_type(&self, q: &str) -> bool {
        // interface or non-final class -> trait object; final class -> concrete handle
        match self.prog.types.get(q) {
            Some(info) => {
                if info.kind == java_parser::TypeKind::Interface { return true; }
                if info.kind == java_parser::TypeKind::Class {
                    // final-ness not stored in TypeInfo; treat classes with subclasses as dyn, others concrete.
                    // Conservative: class with any subclass in prog OR named in extends of another type -> dyn.
                    return self.prog.types.values().any(|t| {
                        matches!(&t.extends, Some(JType::Ref { qualified, .. }) if qualified == q)
                    });
                }
                false
            }
            None => false,
        }
    }
    fn is_final_class(&self, q: &str) -> bool { !self.is_dyn_type(q) && !self.is_enum(q) }

    fn super_chain(&self, qualified: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = qualified.to_string();
        let mut seen = std::collections::HashSet::new();
        while seen.insert(cur.clone()) {
            let info = match self.prog.types.get(&cur) { Some(i) => i, None => break };
            match &info.extends {
                Some(JType::Ref { qualified: s, .. }) => { out.push(s.clone()); cur = s.clone(); }
                _ => break,
            }
        }
        out
    }
    fn effective_fields(&self, qualified: &str) -> Vec<(String, JType, Vec<String>)> {
        // (owner, field) flattened own-then-supers for lookup; generation uses embedded super_ separately.
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for q in std::iter::once(qualified.to_string()).chain(self.super_chain(qualified)) {
            if let Some(info) = self.prog.types.get(&q) {
                for f in &info.fields {
                    if seen.insert(f.name.clone()) { out.push((q.clone(), f.ty.clone(), f.mods.clone())); }
                }
            }
        }
        out
    }

    fn gen_type(&mut self, ty: &IrTypeDecl) -> Vec<syn::Item> {
        if ty.kind == "enum" { return self.gen_enum(ty); }
        if ty.kind == "interface" { return self.gen_trait(ty, true); }
        if ty.kind == "record" || ty.kind == "annotation" {
            self.diag("JTR-E0502", format!("type {} kind unsupported in v1", ty.qualified));
            return vec![];
        }
        let mut items = Vec::new();
        let simple = sanitize_ty_name(ty.qualified.rsplit('.').next().unwrap_or(&ty.qualified));
        let tparams_decl = if ty.type_params.is_empty() { String::new() } else {
            format!("<{}>", ty.type_params.iter().map(|t| format!("{}: Clone + Default + 'static", sanitize_ty_name(&t.name))).collect::<Vec<_>>().join(", "))
        };
        let tparams_use = if ty.type_params.is_empty() { String::new() } else {
            format!("<{}>", ty.type_params.iter().map(|t| sanitize_ty_name(&t.name)).collect::<Vec<_>>().join(", "))
        };
        // struct with own fields (+ embedded super_)
        let mut field_defs = String::new();
        if let Some(sup) = &ty.extends {
            let sup_handle = self.stored_type(sup);
            let sup_base = if sup_handle.starts_with("Rc<dyn") {
                sanitize_ty_name(&sup.simple_name())
            } else {
                sup_handle.trim_start_matches("Rc<").trim_end_matches('>').to_string()
            };
            field_defs.push_str(&format!("pub super_: RefCell<{sup_base}>,\n"));
        }
        for f in &ty.fields {
            if f.mods.iter().any(|m| m == "static") { continue; }
            let ft = self.stored_type(&f.ty);
            // stored_type for refs already includes Rc<>/Option wrappers; fields of ref type hold Option<handle>
            let ft = if matches!(f.ty, JType::Ref { .. }) && !matches!(f.ty.simple_name().as_str(), "String" | "ArrayList" | "List" | "Collection" | "HashMap" | "Map" | "HashSet" | "Set" | "Optional" | "Random" | "StringBuilder") && !self.is_enum(&f.ty.type_name()) && !matches!(f.ty, JType::Ref { ref qualified, .. } if ["java.lang.Integer","java.lang.Long","java.lang.Double","java.lang.Float","java.lang.Boolean","java.lang.Character","java.lang.Byte","java.lang.Short","java.lang.Object"].contains(&qualified.as_str())) {
                if ft.starts_with("Option<") { ft } else { format!("Option<{ft}>") }
            } else { ft };
            field_defs.push_str(&format!("pub {}: RefCell<{}>,\n", sanitize_ident(&f.name), ft));
        }
        items.push(pitem(&format!("pub struct {simple}{tparams_decl} {{ {field_defs} }}")));
        // static fields as thread_locals (+ once-only init guard)
        items.push(pitem(&format!("thread_local! {{ pub static {}__STATIC_INITED: RefCell<bool> = const {{ RefCell::new(false) }}; }}", simple.to_uppercase())));
        for f in &ty.fields {
            if !f.mods.iter().any(|m| m == "static") { continue; }
            let ft = self.stored_type(&f.ty);
            let init = default_expr_for(&f.ty, self);
            items.push(pitem(&format!("thread_local! {{ pub static {}__{}: RefCell<{ft}> = const {{ RefCell::new({init}) }}; }}", simple.to_uppercase(), sanitize_ident(&f.name).to_uppercase())));
        }
        // inherent impl: ctors + own methods (+ inherited delegating wrappers)
        items.extend(self.gen_inherent_impl(ty, &simple, &tparams_decl, &tparams_use));
        // trait impls: own trait (if dyn-capable) + each dyn-capable ancestor trait
        {
            let mut trait_qs: Vec<String> = Vec::new();
            if self.is_dyn_type(&ty.qualified) { trait_qs.push(ty.qualified.clone()); }
            for sup in self.super_chain(&ty.qualified) {
                if self.is_dyn_type(&sup) && !trait_qs.contains(&sup) { trait_qs.push(sup); }
            }
            // implemented interfaces (own + inherited) also need dyn trait impls
            let mut impl_sources: Vec<IrTypeDecl> = vec![ty.clone()];
            for sup in self.super_chain(&ty.qualified) {
                if let Some(st) = self.find_ir_type(&sup) { impl_sources.push(st); }
            }
            for src in &impl_sources {
                for imp in &src.implements {
                    let iq = imp.type_name();
                    if !trait_qs.contains(&iq) { trait_qs.push(iq); }
                }
            }
            for tq in &trait_qs {
                let trait_ty = if tq == &ty.qualified { ty.clone() } else { self.find_ir_type(tq).unwrap_or_else(|| ty.clone()) };
                if tq == &ty.qualified { items.extend(self.gen_trait_for_class(ty)); }
                let depth = if tq == &ty.qualified { 0 } else { self.super_chain(&ty.qualified).iter().position(|s| s == tq).map(|p| p + 1).unwrap_or(0) };
                items.push(pitem(&self.gen_dyn_impl(ty, &trait_ty, depth, &simple, &tparams_decl, &tparams_use)));
            }
        }
        items
    }

    fn gen_enum(&mut self, ty: &IrTypeDecl) -> Vec<syn::Item> {
        let simple = sanitize_ty_name(ty.qualified.rsplit('.').next().unwrap_or(&ty.qualified));
        let variants: Vec<String> = ty.enum_consts.iter().map(|c| sanitize_ty_name(&c.name)).collect();
        let mut items = vec![pitem(&format!("#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum {simple} {{ {} }}", variants.join(",")))];
        let vals: Vec<String> = variants.iter().map(|v| format!("{simple}::{v}")).collect();
        items.push(pitem(&format!("impl {simple} {{ pub fn values() -> Vec<Self> {{ vec![{}] }} pub fn valueOf(name: &str) -> Self {{ match name {{ {} _ => panic!(\"java.lang.IllegalArgumentException: No enum constant {{}}\", name) }} }} pub fn java_ordinal(&self) -> i32 {{ match self {{ {} }} }} }}",
            vals.join(","), variants.iter().map(|v| format!("\"{v}\" => Self::{v},")).collect::<Vec<_>>().join(" "),
            variants.iter().enumerate().map(|(i, v)| format!("Self::{v} => {i},")).collect::<Vec<_>>().join(" "))));
        items
    }

    fn trait_method_sigs(&self, ty: &IrTypeDecl) -> Vec<String> {
        let mut out = Vec::new();
        for m in &ty.methods {
            if m.kind == "ctor" || m.mods.iter().any(|x| x == "static") || !m.type_params.is_empty() || m.bridge { continue; }
            out.push(self.method_sig_string(m, true));
        }
        out.push(format!("fn as_any(&self) -> &dyn std::any::Any;"));
        out
    }
    fn method_has_body(m: &IrMethod) -> bool {
        !m.mods.iter().any(|x| x == "abstract") && !m.body.is_empty()
    }
    fn gen_trait_method_entry(&mut self, ty: &IrTypeDecl, m: &IrMethod) -> String {
        if !Self::method_has_body(m) { return self.method_sig_string(m, true); }
        // default body: calls to own methods dispatch through the trait (virtual)
        let name = sanitize_ident(&m.name);
        let params: Vec<String> = m.params.iter().map(|p| format!("mut {}: {}", sanitize_ident(&p.name), self.handle_type(&p.ty))).collect();
        let ret = self.wrap_ret(&m.ret, m);
        let mut ctx = GenCtx { owner: ty.qualified.clone(), type_params: ty.type_params.iter().map(|t| t.name.clone()).collect(), method_params: m.type_params.iter().map(|t| t.name.clone()).collect(), ret_ty: m.ret.clone(), throws: !m.throws.is_empty(), labels: vec![], breakables: vec![], in_try_closure: false, fresh: 0, locals: m.params.iter().map(|p| p.name.clone()).collect(), in_ctor: false, continue_targets: vec![], in_trait: true, in_static: false, try_slot: None, try_boundary_depth: 0, try_label_depth: 0 };
        let body_stmts = self.gen_stmts(&m.body, &mut ctx);
        let mut body_s = stmts_to_string(&body_stmts);
        if m.ret != JType::Void { body_s.push_str("\n unreachable!()\n"); }
        format!("fn {name}(&self{}) -> {ret} {{ {body_s} }}", if params.is_empty() { String::new() } else { format!(", {}", params.join(", ")) })
    }
    fn method_sig_string(&self, m: &IrMethod, trait_mode: bool) -> String {
        let name = if trait_mode { sanitize_ident(&m.name) } else { format!("java_{}", sanitize_ident(&m.name)) };
        let params: Vec<String> = m.params.iter().map(|p| format!("mut {}: {}", sanitize_ident(&p.name), self.handle_type(&p.ty))).collect();
        let ret = self.wrap_ret(&m.ret, m);
        format!("fn {name}(&self{}) -> {ret};", if params.is_empty() { String::new() } else { format!(", {}", params.join(", ")) })
    }
    fn wrap_ret(&self, ret: &JType, m: &IrMethod) -> String {
        let base = self.handle_type(ret);
        if !m.throws.is_empty() { format!("Result<{base}, Box<java_compat::JavaThrowable>>") } else { base }
    }
    fn gen_trait(&mut self, ty: &IrTypeDecl, _is_iface: bool) -> Vec<syn::Item> {
        let simple = sanitize_ty_name(ty.qualified.rsplit('.').next().unwrap_or(&ty.qualified));
        let tname = trait_name(&ty.qualified);
        let _ = simple;
        let mut supers: Vec<String> = Vec::new();
        if let Some(JType::Ref { qualified, .. }) = &ty.extends { supers.push(trait_name(qualified)); }
        for it in &ty.implements { if let JType::Ref { qualified, .. } = it { supers.push(trait_name(qualified)); } }
        let bound = if supers.is_empty() { String::new() } else { format!(": {}", supers.join(" + ")) };
        let mut sigs: Vec<String> = Vec::new();
        for m in &ty.methods {
            if m.kind == "ctor" || m.mods.iter().any(|x| x == "static") || !m.type_params.is_empty() || m.bridge { continue; }
            let entry = self.gen_trait_method_entry(ty, m);
            sigs.push(entry);
        }
        if !ty.methods.iter().any(|m| m.name == "toString") {
            sigs.push("fn toString(&self) -> String { \"Object\".to_string() }".to_string());
        }
        sigs.push("fn as_any(&self) -> &dyn std::any::Any;".to_string());
        // field getters: class traits expose own instance fields; interfaces expose static-final constants
        for f in &ty.fields {
            if ty.kind == "class" && !f.mods.iter().any(|m| m == "static") {
                sigs.push(format!("fn get_{}(&self) -> {};", sanitize_ident(&f.name), self.stored_type(&f.ty)));
            } else if f.mods.iter().any(|m| m == "static") && f.mods.iter().any(|m| m == "final") {
                sigs.push(format!("fn get_{}(&self) -> {};", sanitize_ident(&f.name), self.handle_type(&f.ty)));
            }
        }
        vec![pitem(&format!("pub trait {tname}{bound} {{ {} }}", sigs.join("\n")))]
    }
    fn gen_trait_for_class(&mut self, ty: &IrTypeDecl) -> Vec<syn::Item> {
        // trait declaration (same shape as interface trait, from class methods)
        self.gen_trait(ty, false)
    }
    fn gen_dyn_impl(&mut self, ty: &IrTypeDecl, trait_ty: &IrTypeDecl, depth: usize, simple: &str, tparams_decl: &str, tparams_use: &str) -> String {
        let tname = trait_name(&trait_ty.qualified);
        let mut body = String::new();
        body.push_str("fn as_any(&self) -> &dyn std::any::Any { self }\n");
        for m in &trait_ty.methods {
            if m.kind == "ctor" || m.mods.iter().any(|x| x == "static") || !m.type_params.is_empty() || m.bridge { continue; }
            // methods with a trait default body are inherited from the trait, unless
            // this class overrides them (then delegate to its own inherent body)
            if Self::method_has_body(m) && trait_ty.qualified != ty.qualified {
                let overridden_here = ty.methods.iter().any(|x| x.kind != "ctor" && x.name == m.name && x.erasure_params == m.erasure_params);
                if !overridden_here { continue; }
            }
            if Self::method_has_body(m) && trait_ty.qualified == ty.qualified { continue; }
            let name = sanitize_ident(&m.name);
            let args: Vec<String> = m.params.iter().map(|p| sanitize_ident(&p.name)).collect();
            let call_args = args.join(", ");
            let prefix = if trait_ty.qualified == ty.qualified && m.mods.iter().any(|x| x == "abstract") {
                "panic!(\"abstract method\"); unreachable!()".to_string()
            } else if call_args.is_empty() { format!("self.java_{name}()") } else { format!("self.java_{name}({call_args})") };
            body.push_str(&format!("fn {name}(&self{}) -> {} {{ {prefix} }}\n",
                if args.is_empty() { String::new() } else { format!(", {}", m.params.iter().map(|p| format!("mut {}: {}", sanitize_ident(&p.name), self.handle_type(&p.ty))).collect::<Vec<_>>().join(", ")) },
                self.wrap_ret(&m.ret, m)));
        }
        if !trait_ty.methods.iter().any(|m| m.name == "toString") {
            body.push_str("fn toString(&self) -> String { self.java_toString() }\n");
        }
        for f in &trait_ty.fields {
            if f.mods.iter().any(|m| m == "static") { continue; }
            let prefix = ".super_.borrow()".repeat(depth);
            body.push_str(&format!("fn get_{}(&self) -> {} {{ self{}.{} .borrow().clone() }}\n", sanitize_ident(&f.name), self.stored_type(&f.ty), prefix, sanitize_ident(&f.name)));
        }
        format!("impl{tparams_decl} {tname} for {simple}{tparams_use} {{ {body} }}", tparams_decl = {
            if ty.type_params.is_empty() { String::new() } else { format!("<{}>", ty.type_params.iter().map(|t| format!("{}: Clone + Default", sanitize_ty_name(&t.name))).collect::<Vec<_>>().join(", ")) }
        })
    }

    fn gen_inherent_impl(&mut self, ty: &IrTypeDecl, simple: &str, tparams_decl: &str, tparams_use: &str) -> Vec<syn::Item> {
        let mut items = Vec::new();
        let mut body = String::new();
        // constructors (new_default is always generated: explicit ctors build on it,
        // and inherited-object construction for subclasses needs it too)
        let ctors: Vec<&IrMethod> = ty.methods.iter().filter(|m| m.kind == "ctor").collect();
        {
            let mut dctx = GenCtx { owner: ty.qualified.clone(), type_params: ty.type_params.iter().map(|t| t.name.clone()).collect(), method_params: vec![], ret_ty: JType::Void, throws: false, labels: vec![], breakables: vec![], in_try_closure: false, fresh: 0, locals: vec![], in_ctor: false, continue_targets: vec![], in_trait: false, in_static: false, try_slot: None, try_boundary_depth: 0, try_label_depth: 0 };
            body.push_str(&self.default_ctor_body(ty, simple, tparams_use, &mut dctx));
        }
        // java_super_ctor is always emitted: superclass chain → own field
        // initializers → instance blocks (+ no-arg ctor body if one exists).
        {
            let mut sctx2 = GenCtx { owner: ty.qualified.clone(), type_params: ty.type_params.iter().map(|t| t.name.clone()).collect(), method_params: vec![], ret_ty: JType::Void, throws: false, labels: vec![], breakables: vec![], in_try_closure: false, fresh: 0, locals: vec![], in_ctor: true, continue_targets: vec![], in_trait: false, in_static: false, try_slot: None, try_boundary_depth: 0, try_label_depth: 0 };
            let chain = self.super_ctor_body(ty, &mut sctx2);
            let extra = if let Some(c0) = ctors.iter().find(|c| c.params.is_empty()) {
                let skip = matches!(c0.body.get(0), Some(IrStmt::ExprStmt(e)) if matches!(&e.kind, IrExprKind::Call { invocation, .. } if invocation == "super"));
                let bs: &[IrStmt] = if skip { &c0.body[1..] } else { &c0.body };
                let mut x = String::new();
                let mut cctx2 = GenCtx { owner: ty.qualified.clone(), type_params: ty.type_params.iter().map(|t| t.name.clone()).collect(), method_params: vec![], ret_ty: JType::Void, throws: !c0.throws.is_empty(), labels: vec![], breakables: vec![], in_try_closure: false, fresh: 0, locals: c0.params.iter().map(|p| p.name.clone()).collect(), in_ctor: true, continue_targets: vec![], in_trait: false, in_static: false, try_slot: None, try_boundary_depth: 0, try_label_depth: 0 };
                for s in self.gen_stmts(bs, &mut cctx2) { x.push_str(&quote::ToTokens::to_token_stream(&s).to_string()); x.push_str(";\n"); }
                x
            } else { String::new() };
            body.push_str(&format!("pub fn java_super_ctor(&self) {{ let this_rc = self; let this = self;\n{chain}{extra} }}\n"));
        }
        if ctors.is_empty() {
            body.push_str(&format!("pub fn new() -> Rc<{simple}{tparams_use}> {{ Rc::new(Self::new_default()) }}\n"));
        } else {
            for (idx, c) in ctors.iter().enumerate() {
                let cname = if idx == 0 { "new".to_string() } else { format!("new__{idx}") };
                body.push_str(&self.gen_ctor(ty, simple, c, &cname));
            }
        }
        // static initializers (field inits + blocks, source order) -> java_static_init,
        // guarded so each class initializes exactly once per process.
        {
            let has_static_work = ty.initializers.iter().any(|i| i.is_static)
                || ty.fields.iter().any(|f| f.mods.iter().any(|m| m == "static") && f.init.is_some());
            if has_static_work {
                let mut sctx = GenCtx { owner: ty.qualified.clone(), type_params: ty.type_params.iter().map(|t| t.name.clone()).collect(), method_params: vec![], ret_ty: JType::Void, throws: false, labels: vec![], breakables: vec![], in_try_closure: false, fresh: 0, locals: vec![], in_ctor: false, continue_targets: vec![], in_trait: false, in_static: true, try_slot: None, try_boundary_depth: 0, try_label_depth: 0 };
                let mut sbody = String::new();
                // superclass static init first (Java <clinit> order)
                for sup_q in self.super_chain(&ty.qualified).iter().rev() {
                    let sup_simple = sanitize_ty_name(sup_q.rsplit('.').next().unwrap_or(sup_q));
                    sbody.push_str(&format!("{sup_simple}::java_static_init();\n"));
                }
                let guard_name = format!("{}__STATIC_INITED", simple.to_uppercase());
                sbody.push_str(&format!("if {}__STATIC_INITED.with(|c| *c.borrow()) {{ return; }}\n", simple.to_uppercase()));
                sbody.push_str(&format!("{}__STATIC_INITED.with(|c| *c.borrow_mut() = true);\n", simple.to_uppercase()));
                // static field initializers in declaration order
                for f in &ty.fields {
                    if !f.mods.iter().any(|m| m == "static") { continue; }
                    if let Some(init) = &f.init {
                        let s0 = expr_str(&self.gen_expr(init, &mut sctx));
                        let (from_ty, to_ty) = (init.ty.clone(), f.ty.clone());
                        let s = self.coerce_to(s0, &from_ty, &to_ty);
                        sbody.push_str(&format!("{}__{}.with(|c| *c.borrow_mut() = {});\n", simple.to_uppercase(), sanitize_ident(&f.name).to_uppercase(), s));
                    }
                }
                let static_blocks: Vec<&IrInit> = ty.initializers.iter().filter(|i| i.is_static).collect();
                for init in &static_blocks {
                    for s in self.gen_stmts(&init.body, &mut sctx) { sbody.push_str(&quote::ToTokens::to_token_stream(&s).to_string()); sbody.push_str(";\n"); }
                }
                let _ = guard_name;
                body.push_str(&format!("pub fn java_static_init() {{ {sbody} }}\n"));
            }
        }
        // own methods as java_<name>
        for m in &ty.methods {
            if m.kind == "ctor" { continue; }
            if m.bridge { continue; }
            body.push_str(&self.gen_method(ty, m));
        }
        // inherited method wrappers (excluding overridden)
        let own_sigs: std::collections::HashSet<String> = ty.methods.iter().filter(|m| m.kind != "ctor").map(|m| m.signature.clone()).collect();
        for sup_q in self.super_chain(&ty.qualified) {
            if let Some(sup_ty) = self.find_ir_type(&sup_q) {
                for sm in &sup_ty.methods {
                    if sm.kind == "ctor" || sm.bridge || sm.mods.iter().any(|x| x == "static") { continue; }
                    // override check by name+erased params
                    let overridden = ty.methods.iter().any(|m| m.name == sm.name && m.erasure_params == sm.erasure_params);
                    if overridden { continue; }
                    let _ = &own_sigs;
                    let sup_simple = sanitize_ty_name(sup_q.rsplit('.').next().unwrap_or(&sup_q));
                    let params_decl: Vec<String> = sm.params.iter().map(|p| format!("mut {}: {}", sanitize_ident(&p.name), self.handle_type(&p.ty))).collect();
                    let call_args: Vec<String> = sm.params.iter().map(|p| sanitize_ident(&p.name)).collect();
                    let ret = self.wrap_ret(&sm.ret, sm);
                    body.push_str(&format!("pub fn java_{}(&self{}) -> {ret} {{ {} }}\n",
                        sanitize_ident(&sm.name),
                        if params_decl.is_empty() { String::new() } else { format!(", {}", params_decl.join(", ")) },
                        format!("{sup_simple}::java_{}(&self.super_.borrow(){})", sanitize_ident(&sm.name), if call_args.is_empty() { String::new() } else { format!(", {}", call_args.join(", ")) })));
                }
            }
        }
        // default Object methods (only when not overridden anywhere in chain)
        let chain_has = |n: &str| {
            ty.methods.iter().any(|m| m.name == n)
                || self.super_chain(&ty.qualified).iter().any(|q| self.find_ir_type(q).map(|st| st.methods.iter().any(|m| m.name == n)).unwrap_or(false))
        };
        if !chain_has("toString") { body.push_str(&format!("pub fn java_toString(&self) -> String {{ \"{simple}\".to_string() }}\n")); }
        if !chain_has("hashCode") { body.push_str("pub fn java_hashCode(&self) -> i32 { java_compat::identity_hash(std::ptr::addr_of!(*self) as *const () as usize) }\n"); }
        if !chain_has("equals") { body.push_str("pub fn java_equals(&self, other: &dyn std::any::Any) -> bool { matches!(other.downcast_ref::<Self>(), Some(o) if std::ptr::eq(self, o)) }\n"); }
        items.push(pitem(&format!("impl{tparams_decl} {simple}{tparams_use} {{ {body} }}")));
        items
    }
    fn find_ir_type(&self, qualified: &str) -> Option<IrTypeDecl> {
        // search prog types converted? we need IR decl; store cache via thread-local hack avoided:
        // caller passes through translate() doc search each time O(n) acceptable for v1 sizes.
        // Implemented via static registry set in translate().
        IR_REGISTRY.with(|r| r.borrow().iter().find(|t| t.qualified == qualified).cloned())
    }
    fn default_ctor_body(&mut self, ty: &IrTypeDecl, simple: &str, tparams_use: &str, ctx: &mut GenCtx) -> String {
        ctx.in_static = true;
        // Raw allocation only (no user-code side effects): Java-default field
        // values, superclass embedded raw. Field initializers, instance
        // blocks, and ctor bodies run via java_super_ctor / explicit ctors,
        // in Java order, exactly once.
        let mut fields_init = String::new();
        if let Some(sup) = &ty.extends {
            let sup_q = sup.type_name();
            let sup_simple = sanitize_ty_name(sup_q.rsplit('.').next().unwrap_or(&sup_q));
            fields_init.push_str(&format!("super_: RefCell::new({sup_simple}::new_raw()),"));
        }
        for f in &ty.fields {
            if f.mods.iter().any(|m| m == "static") { continue; }
            let init = default_expr_for(&f.ty, self);
            fields_init.push_str(&format!("{}: RefCell::new({init}),", sanitize_ident(&f.name)));
        }
        let lit_path = if tparams_use.is_empty() { simple.to_string() } else { format!("{simple}::{tparams_use}") };
        format!("pub fn new_raw() -> {simple}{tparams_use} {{ {lit_path} {{ {fields_init} }} }}\n\
                 pub fn new_default() -> {simple}{tparams_use} {{ let __r = Self::new_raw(); __r.java_super_ctor(); __r }}\n")
    }
    /// Java-order instance initialization for the implicit/explicit super
    /// path: superclass ctor (recursively) → own field initializers →
    /// instance blocks. Explicit ctor bodies run afterwards in `new*`.
    fn super_ctor_body(&mut self, ty: &IrTypeDecl, ctx: &mut GenCtx) -> String {
        let mut s = String::new();
        if let Some(sup) = &ty.extends {
            let sup_q = sup.type_name();
            let sup_simple = sanitize_ty_name(sup_q.rsplit('.').next().unwrap_or(&sup_q));
            if self.find_ir_type(&sup_q).is_some() {
                s.push_str(&format!("{sup_simple}::java_super_ctor(&self.super_.borrow());\n"));
            }
        }
        for f in &ty.fields {
            if f.mods.iter().any(|m| m == "static") { continue; }
            if let Some(init) = &f.init {
                let s0 = expr_str(&self.gen_expr(init, ctx));
                let (from_ty, to_ty) = (init.ty.clone(), f.ty.clone());
                let v = self.coerce_to(s0, &from_ty, &to_ty);
                s.push_str(&format!("*self.{}.borrow_mut() = {};\n", sanitize_ident(&f.name), v));
            }
        }
        for init in ty.initializers.iter().filter(|i| !i.is_static) {
            for st in self.gen_stmts(&init.body, ctx) {
                s.push_str(&quote::ToTokens::to_token_stream(&st).to_string());
                s.push_str(";\n");
            }
        }
        s
    }
    /// Java constructor prologue for `self` (an `Rc<Self>` handle already
    /// built by new_default): superclass explicit ctor, then this class's
    /// instance initializer blocks. Field initializers already ran in
    /// new_default (declaration order).
    fn ctor_prologue(&mut self, ty: &IrTypeDecl, ctor: &IrMethod, ctx: &mut GenCtx) -> String {
        let mut pro = String::new();
        // explicit super(...) call is the first statement of the ctor body
        let mut start = 0usize;
        if let Some(first) = ctor.body.get(0) {
            if let IrStmt::ExprStmt(e) = first {
                if let IrExprKind::Call { invocation, .. } = &e.kind {
                    if invocation == "super" {
                        let ev = self.gen_expr(e, ctx);
                        pro.push_str(&format!("{};\n", expr_str(&ev)));
                        start = 1;
                    }
                }
            }
        }
        if start == 0 {
            // implicit super(): run the superclass constructor chain
            // (super_ctor_body inlines fields+blocks; explicit ctors use
            // java_super_ctor via their own prologue).
            pro.push_str(&self.super_ctor_body(ty, ctx));
        }
        let _ = start;
        pro
    }
    fn gen_ctor(&mut self, ty: &IrTypeDecl, simple: &str, ctor: &IrMethod, cname: &str) -> String {
        let params_decl: Vec<String> = ctor.params.iter().map(|p| format!("mut {}: {}", sanitize_ident(&p.name), self.handle_type(&p.ty))).collect();
        let mut body = String::new();
        body.push_str(&format!("pub fn {cname}({}) -> Rc<Self> {{\n", params_decl.join(", ")));
        body.push_str("let this_rc: Rc<Self> = Rc::new(Self::new_raw());\n");
        body.push_str("let this = this_rc.clone();\n");
        let mut ctx = GenCtx { owner: ty.qualified.clone(), type_params: ty.type_params.iter().map(|t| t.name.clone()).collect(), method_params: vec![], ret_ty: JType::Void, throws: !ctor.throws.is_empty(), labels: vec![], breakables: vec![], in_try_closure: false, fresh: 0, locals: ctor.params.iter().map(|p| p.name.clone()).collect(), in_ctor: true, continue_targets: vec![], in_trait: false, in_static: false, try_slot: None, try_boundary_depth: 0, try_label_depth: 0 };
        // Java order: super() [explicit, or implicit no-arg superclass ctor],
        // then instance initializer blocks, then ctor body. The prologue is
        // expressed against `this_rc` (an Rc handle), not `self`.
        let pro = self.ctor_prologue(ty, ctor, &mut ctx);
        body.push_str(&pro.replace("self.", "this_rc."));
        let skip_first = matches!(ctor.body.get(0), Some(IrStmt::ExprStmt(e)) if matches!(&e.kind, IrExprKind::Call { invocation, .. } if invocation == "super"));
        let body_stmts: &[IrStmt] = if skip_first { &ctor.body[1..] } else { &ctor.body };
        let stmts = self.gen_stmts(body_stmts, &mut ctx);
        for s in &stmts { body.push_str(&quote::ToTokens::to_token_stream(s).to_string()); body.push_str(";\n"); }
        body.push_str("this_rc\n}\n");
        body
    }
    fn gen_method(&mut self, ty: &IrTypeDecl, m: &IrMethod) -> String {
        if m.mods.iter().any(|x| x == "abstract") {
            // stub so concrete supertype method bodies that call this (virtually) compile;
            // real dispatch goes through the trait (see gen_trait default bodies)
            let is_static = m.mods.iter().any(|x| x == "static");
            let name = sanitize_ident(&m.name);
            let params_decl: Vec<String> = m.params.iter().map(|p| format!("mut {}: {}", sanitize_ident(&p.name), self.handle_type(&p.ty))).collect();
            let ret = self.wrap_ret(&m.ret, m);
            let self_param = if is_static { String::new() } else { "&self, ".to_string() };
            let all = format!("{}{}", self_param, params_decl.join(", "));
            return format!("pub fn java_{name}({all}) -> {ret} {{ panic!(\"abstract method\"); }}\n");
        }
        let is_static = m.mods.iter().any(|x| x == "static");
        let name = sanitize_ident(&m.name);
        let generics = if m.type_params.is_empty() { String::new() } else { format!("<{}>", m.type_params.iter().map(|t| format!("{}: Clone", sanitize_ty_name(&t.name))).collect::<Vec<_>>().join(", ")) };
        let params_decl: Vec<String> = if m.name == "main" && is_static { vec![] } else {
            m.params.iter().map(|p| {
                if m.name == "equals" && (p.ty.type_name() == "java.lang.Object" || p.ty.simple_name() == "Object") {
                    // equals(Object) override: accept the erased handle, downcast at entry
                    format!("mut {}: Rc<dyn std::any::Any>", sanitize_ident(&p.name))
                } else {
                    format!("mut {}: {}", sanitize_ident(&p.name), self.handle_type(&p.ty))
                }
            }).collect()
        };
        let ret = self.wrap_ret(&m.ret, m);
        let mut ctx = GenCtx { owner: ty.qualified.clone(), type_params: ty.type_params.iter().map(|t| t.name.clone()).collect(), method_params: m.type_params.iter().map(|t| t.name.clone()).collect(), ret_ty: m.ret.clone(), throws: !m.throws.is_empty(), labels: vec![], breakables: vec![], in_try_closure: false, fresh: 0, locals: m.params.iter().map(|p| p.name.clone()).collect(), in_ctor: false, continue_targets: vec![], in_trait: false, in_static: is_static, try_slot: None, try_boundary_depth: 0, try_label_depth: 0 };
        let self_param = if is_static { String::new() } else { "&self".to_string() };
        let mut sig_params = params_decl.clone();
        if !self_param.is_empty() { sig_params.insert(0, self_param); }
        // main special: Java main(String[]) -> java_main() no args storage
        let body_stmts = self.gen_stmts(&m.body, &mut ctx);
        let mut body = String::new();
        for s in &body_stmts { body.push_str(&quote::ToTokens::to_token_stream(s).to_string()); body.push_str(";\n"); }
        if m.ret == JType::Void && !m.throws.is_empty() { body.push_str("Ok(())\n"); }
        format!("pub fn java_{name}{generics}({}) -> {ret} {{ {body} }}\n", sig_params.join(", "))
    }

    fn is_object_ty(&self, t: &JType) -> bool {
        t.type_name() == "java.lang.Object" || (t.simple_name() == "Object" && !self.prog.types.contains_key(&t.type_name()))
    }
    /// Java passes references by value: the callee receives its own handle.
    /// Generated non-`Copy` value types (arrays, strings, collections,
    /// builders, Random, Option, Rc handles) must therefore be cloned at
    /// call boundaries so a Rust parameter (which takes ownership) cannot
    /// move a caller local that Java would retain.
    fn value_clone_wrap(&self, s: &str, ty: &JType) -> String {
        if self.needs_call_clone(ty) {
            format!("({s}).clone()")
        } else {
            s.to_string()
        }
    }
    fn needs_call_clone(&self, ty: &JType) -> bool {
        match ty {
            JType::Primitive(_) | JType::Void | JType::Null | JType::Error => false,
            JType::Array(_) => true,
            JType::TypeVar(_) => true,
            JType::Wildcard { bound, .. } => self.needs_call_clone(bound),
            JType::Intersection(v) => v.first().map(|t| self.needs_call_clone(t)).unwrap_or(false),
            JType::Ref { qualified, args } => {
                let q = qualified.as_str();
                if q == "java.lang.String" || q == "java.util.ArrayList" || q == "java.util.List"
                    || q == "java.util.Collection" || q == "java.util.HashMap" || q == "java.util.Map"
                    || q == "java.util.HashSet" || q == "java.util.Set" || q == "java.util.Optional"
                    || q == "java.util.Random" || q == "java.lang.StringBuilder" || q == "java.lang.Object" {
                    return true;
                }
                if ["java.lang.Integer", "java.lang.Long", "java.lang.Double", "java.lang.Float",
                    "java.lang.Boolean", "java.lang.Character", "java.lang.Byte", "java.lang.Short"]
                    .contains(&q) {
                    return false; // boxed primitives are Copy in generated code
                }
                if self.is_enum(q) { return false; } // enums derive Copy
                let _ = args;
                true // Rc handles and dyn trait objects: clone the handle
            }
        }
    }
    fn coerce_to(&self, s: String, from: &JType, to: &JType) -> String {
        if self.is_object_ty(to) && !self.is_object_ty(from) {
            // Box as the concrete value type erased to dyn Any. Rc values
            // coerce directly; String/primitive values need Rc::new.
            let concrete = self.handle_type(from);
            if concrete.starts_with("Rc<") {
                return format!("{{ let __c: Rc<dyn std::any::Any> = ({s}).clone(); __c }}");
            }
            return format!("{{ let __c: Rc<dyn std::any::Any> = Rc::new(({s}).clone()); __c }}");
        }
        if self.is_object_ty(from) && !self.is_object_ty(to) {
            let concrete = self.handle_type(to);
            if concrete.starts_with("Rc<") {
                let inner = concrete.trim_start_matches("Rc<").trim_end_matches('>');
                return format!("{{ let __a: Rc<dyn std::any::Any> = ({s}).clone(); Rc::downcast::<{inner}>(__a).unwrap_or_else(|_| panic!(\"java.lang.ClassCastException\")) }}");
            }
            return format!("{{ let __a: Rc<dyn std::any::Any> = ({s}).clone(); (*Rc::downcast::<{concrete}>(__a).unwrap_or_else(|_| panic!(\"java.lang.ClassCastException\"))).clone() }}");
        }
        self.widen_expr(s, from, to)
    }

    fn widen_expr(&self, s: String, from: &JType, to: &JType) -> String {
        let (fp, tp) = match (from, to) {
            (JType::Primitive(a), JType::Primitive(b)) => (a.as_str(), b.as_str()),
            _ => return s,
        };
        let numeric = |p: &str| matches!(p, "byte" | "short" | "int" | "long" | "float" | "double" | "char");
        if !numeric(fp) || !numeric(tp) || fp == tp { return s; }
        let target: Option<&str> = match tp {
            "double" => Some("f64"),
            "float" if matches!(fp, "byte" | "short" | "int" | "long" | "char") => Some("f32"),
            "long" if matches!(fp, "byte" | "short" | "int" | "char") => Some("i64"),
            "int" if matches!(fp, "byte" | "short" | "char") => Some("i32"),
            // constant narrowing to byte/short/char: cast the int value down
            "byte" if fp == "int" || fp == "char" => Some("i8"),
            "short" if fp == "int" || fp == "char" => Some("i16"),
            "char" if fp == "int" => Some("u16"),
            _ => None,
        };
        match target { Some(t) => format!("({s} as {t})"), None => s }
    }

    // ---------- statements ----------
    fn gen_stmts(&mut self, stmts: &[IrStmt], ctx: &mut GenCtx) -> Vec<syn::Stmt> {
        let mut out = Vec::new();
        for s in stmts { out.extend(self.gen_stmt(s, ctx)); }
        out
    }
    fn gen_stmt(&mut self, s: &IrStmt, ctx: &mut GenCtx) -> Vec<syn::Stmt> {
        match s {
            IrStmt::Block(inner) => vec![syn::parse_str::<syn::Stmt>(&format!("{{ {} }}", stmts_to_string(&self.gen_stmts(inner, ctx)))).unwrap()],
            IrStmt::LocalDecl { ty, name, init } => {
                ctx.locals.push(name.clone());
                let rt = self.handle_type(ty);
                match init {
                    Some(e) => {
                        let ev = self.gen_expr(e, ctx);
                        let ev_s = expr_str(&ev);
                        let ev_s = if rt.starts_with("Rc<") && !ev_s.starts_with("Rc::new") { format!("({ev_s}).clone()") } else { ev_s };
                        let ev_s = if self.is_get_message_call(e) { format!("({ev_s}).clone().unwrap_or_default()") } else { ev_s };
                        let ev_s = self.coerce_to(ev_s, &e.ty, ty);
                        let ev_s = self.value_clone_wrap(&ev_s, &e.ty);
                        vec![syn::parse_str(&format!("let mut {}: {} = {};", sanitize_ident(name), rt, ev_s)).unwrap()]
                    }
                    None => vec![syn::parse_str(&format!("let mut {}: {} = Default::default();", sanitize_ident(name), rt)).unwrap()],
                }
            }
            IrStmt::ExprStmt(e) => {
                if let IrExprKind::Call { .. } = &e.kind {
                    let ev = self.gen_expr(e, ctx);
                    vec![syn::parse_str(&format!("{};", expr_str(&ev))).unwrap()]
                } else if let IrExprKind::Assign { place, value } = &e.kind {
                    self.gen_assign_stmt(place, value, ctx)
                } else if let IrExprKind::CompoundAssign { op, place, value } = &e.kind {
                    self.gen_compound_stmt(op, place, value, ctx)
                } else if let IrExprKind::IncDec { .. } = &e.kind {
                    let ev = self.gen_expr(e, ctx);
                    vec![syn::parse_str(&format!("{};", expr_str(&ev))).unwrap()]
                } else {
                    let ev = self.gen_expr(e, ctx);
                    vec![syn::parse_str(&format!("{};", expr_str(&ev))).unwrap()]
                }
            }
            IrStmt::If { cond, then, els } => {
                // pattern-var instanceof special-case
                if let IrExprKind::Instanceof { expr, ty, pattern_var: Some(pv) } = &cond.kind {
                    let recv = self.gen_expr(expr, ctx);
                    let bind = self.pattern_bind_expr(&recv, expr, ty, pv, ctx);
                    let then_s = stmts_to_string(&self.gen_stmts(then, ctx));
                    let else_s = els.as_ref().map(|e| format!("else {{ {} }}", stmts_to_string(&self.gen_stmts(e, ctx)))).unwrap_or_default();
                    return vec![syn::parse_str(&format!("if let Some({}) = {} {{ {} }} {}", sanitize_ident(pv), expr_str(&bind), then_s, else_s)).unwrap()];
                }
                let c = self.gen_expr(cond, ctx);
                let t = stmts_to_string(&self.gen_stmts(then, ctx));
                let el = els.as_ref().map(|e| format!("else {{ {} }}", stmts_to_string(&self.gen_stmts(e, ctx)))).unwrap_or_default();
                vec![syn::parse_str(&format!("if {} {{ {} }} {}", expr_str(&c), t, el)).unwrap()]
            }
            IrStmt::While { cond, body } => {
                let c = self.gen_expr(cond, ctx);
                ctx.breakables.push(CtxKind::Loop(None));
                ctx.continue_targets.push(None);
                let b = stmts_to_string(&self.gen_stmts(body, ctx));
                ctx.continue_targets.pop();
                ctx.breakables.pop();
                vec![syn::parse_str(&format!("while {} {{ {} }}", expr_str(&c), b)).unwrap()]
            }
            IrStmt::DoWhile { body, cond } => {
                let c = self.gen_expr(cond, ctx);
                ctx.continue_targets.push(None);
                let b = stmts_to_string(&self.gen_stmts(body, ctx));
                ctx.continue_targets.pop();
                vec![syn::parse_str(&format!("loop {{ {} if !({}) {{ break; }} }}", b, expr_str(&c))).unwrap()]
            }
            IrStmt::For { init, cond, update, body } => {
                let mut out: Vec<syn::Stmt> = Vec::new();
                for i in init { out.extend(self.gen_stmt(i, ctx)); }
                let cond_s = cond.as_ref().map(|c| expr_str(&self.gen_expr(c, ctx))).unwrap_or_else(|| "true".into());
                let lbl = format!("forbody{}", self.fresh(ctx));
                ctx.continue_targets.push(Some(lbl.clone()));
                let body_s = stmts_to_string(&self.gen_stmts(body, ctx));
                ctx.continue_targets.pop();
                let mut upd = String::new();
                for u in update { let ue = self.gen_expr(u, ctx); upd.push_str(&format!("{};\n", expr_str(&ue))); }
                out.push(syn::parse_str(&format!("loop {{ if !({cond_s}) {{ break; }} '{lbl}: {{ {body_s} }} {upd} }}")).unwrap());
                out
            }
            IrStmt::SwitchStmt { selector, form, arms } => self.gen_switch_stmt(selector, form, arms, ctx),
            IrStmt::Return(e) => {
                // inside a try-closure with a completion slot: record + early-exit
                if let Some(slot) = ctx.try_slot.clone() {
                    match e {
                        None => return pstmts(&format!("{slot} = Some(java_compat::TryCompletion::ReturnUnit); return Ok(java_compat::TryCompletion::ReturnUnit);")),
                        Some(e2) => {
                            let ev = self.gen_expr(e2, ctx);
                            let raw_s = expr_str(&ev);
                            let raw_s = if self.is_get_message_call(e2) { format!("({raw_s}).clone().unwrap_or_default()") } else { raw_s };
                            let ev_s = self.coerce_to(raw_s, &e2.ty, &ctx.ret_ty.clone());
                            return pstmts(&format!("{slot} = Some(java_compat::TryCompletion::ReturnValue({ev_s})); return Ok(java_compat::TryCompletion::ReturnUnit);"));
                        }
                    }
                }
                match e {
                    None => vec![syn::parse_str(if ctx.throws { "return Ok(());" } else { "return;" }).unwrap()],
                    Some(e) => {
                        let ev = self.gen_expr(e, ctx);
                        let raw_s = expr_str(&ev);
                        let raw_s = if self.is_get_message_call(e) { format!("({raw_s}).clone().unwrap_or_default()") } else { raw_s };
                        let ev_s = self.coerce_to(raw_s, &e.ty, &ctx.ret_ty.clone());
                        if ctx.throws { vec![syn::parse_str(&format!("return Ok({ev_s});")).unwrap()] }
                        else { vec![syn::parse_str(&format!("return {ev_s};")).unwrap()] }
                    }
                }
            }
            IrStmt::Throw(e) => {
                vec![syn::parse_str(&self.throw_stmt_string(e, ctx)).unwrap()]
            }
            IrStmt::Try { body, resources, catches, finally, .. } => self.gen_try(body, resources, catches, finally, ctx),
            IrStmt::Break(label) => {
                if let Some(slot) = ctx.try_slot.clone() {
                    if self.break_crosses(ctx, label) {
                        return pstmts(&format!("{slot} = Some(java_compat::TryCompletion::Break(\"{}\".to_string())); return Ok(java_compat::TryCompletion::ReturnUnit);", label));
                    }
                }
                if let Some(b) = self.break_target(ctx, label) { vec![syn::parse_str(&format!("break {b};")).unwrap()] } else { vec![syn::parse_str("break;").unwrap()] }
            }
            IrStmt::Continue(label) => {
                if let Some(slot) = ctx.try_slot.clone() {
                    if self.continue_crosses(ctx, label) {
                        return pstmts(&format!("{slot} = Some(java_compat::TryCompletion::Continue(\"{}\".to_string())); return Ok(java_compat::TryCompletion::ReturnUnit);", label));
                    }
                }
                if label.is_empty() {
                    match ctx.continue_targets.last() {
                        Some(Some(l)) => vec![syn::parse_str(&format!("break '{l};")).unwrap()],
                        _ => vec![syn::parse_str("continue;").unwrap()],
                    }
                }
                else { vec![syn::parse_str(&format!("continue {};", sanitize_ident(label))).unwrap()] }
            }
            IrStmt::Yield(e) => {
                let ev = self.gen_expr(e, ctx);
                if ctx.in_try_closure {
                    pstmts(&format!("__result_slot = Some({}); return Ok(());", expr_str(&ev)))
                } else {
                    pstmts(&format!("__result_slot = Some({}); break 'jswitch;", expr_str(&ev)))
                }
            }
            IrStmt::Labeled(label, inner) => {
                let lname = sanitize_ident(label);
                ctx.labels.push(label.clone());
                // Loops: attach the label to the loop itself (parse the
                // generated loop statement and wrap its expression in a
                // labeled ExprLoop/While). Other statements: one labeled
                // block wrapping the complete inner sequence.
                if let [only] = inner.as_slice() {
                    match only {
                        IrStmt::For { init, cond, update, body } => {
                            let mut out: Vec<syn::Stmt> = Vec::new();
                            for i in init { out.extend(self.gen_stmt(i, ctx)); }
                            let cond_s = cond.as_ref().map(|c| expr_str(&self.gen_expr(c, ctx))).unwrap_or_else(|| "true".into());
                            let lbl = format!("forbody{}", self.fresh(ctx));
                            ctx.continue_targets.push(Some(lbl.clone()));
                            let body_s = stmts_to_string(&self.gen_stmts(body, ctx));
                            ctx.continue_targets.pop();
                            let mut upd = String::new();
                            for u in update { let ue = self.gen_expr(u, ctx); upd.push_str(&format!("{};\n", expr_str(&ue))); }
                            out.push(syn::parse_str(&format!("'{l}: loop {{ if !({cond_s}) {{ break; }} '{lbl}: {{ {body_s} }} {upd} }}", l = lname)).unwrap());
                            ctx.labels.pop();
                            return out;
                        }
                        IrStmt::While { cond, body } => {
                            let c = self.gen_expr(cond, ctx);
                            ctx.breakables.push(CtxKind::Loop(None));
                            ctx.continue_targets.push(None);
                            let b = stmts_to_string(&self.gen_stmts(body, ctx));
                            ctx.continue_targets.pop();
                            ctx.breakables.pop();
                            ctx.labels.pop();
                            return vec![syn::parse_str(&format!("'{l}: while {} {{ {} }}", expr_str(&c), b, l = lname)).unwrap()];
                        }
                        IrStmt::DoWhile { body, cond } => {
                            let c = self.gen_expr(cond, ctx);
                            ctx.continue_targets.push(None);
                            let b = stmts_to_string(&self.gen_stmts(body, ctx));
                            ctx.continue_targets.pop();
                            ctx.labels.pop();
                            return vec![syn::parse_str(&format!("'{l}: loop {{ {} if !({}) {{ break; }} }}", b, expr_str(&c), l = lname)).unwrap()];
                        }
                        _ => {}
                    }
                }
                let inner_s = stmts_to_string(&self.gen_stmts(inner, ctx));
                ctx.labels.pop();
                vec![syn::parse_str::<syn::Stmt>(&format!("'{l}: {{ {inner_s} }}", l = lname)).unwrap()]
            }
            IrStmt::Synchronized { body, .. } => {
                self.diag("JTR-E0502", "synchronized outside v1 subset".into());
                self.gen_stmts(body, ctx)
            }
        }
    }
    fn break_target(&self, ctx: &GenCtx, label: &str) -> Option<String> {
        if !label.is_empty() { return Some(format!("'{}", sanitize_ident(label))); }
        for b in ctx.breakables.iter().rev() {
            match b {
                CtxKind::Loop(_) => return Some(String::new()),
                CtxKind::SwitchStmt(l) => return Some(l.clone()),
                CtxKind::SwitchExpr(_) => continue,
                CtxKind::TryCatch => continue,
            }
        }
        None
    }
    fn pattern_bind_expr(&mut self, recv: &syn::Expr, recv_e: &IrExpr, ty: &JType, _pv: &str, ctx: &mut GenCtx) -> syn::Expr {
        let target_simple = self.handle_type(ty);
        let _ = ctx;
        if recv_e.ty == *ty || recv_e.ty.erasure() == ty.erasure() {
            return pe(&format!("Some({})", expr_str(recv)));
        }
        if let JType::Ref { qualified, .. } = ty {
            if qualified == "java.lang.String" || qualified == "String" {
                if self.is_object_ty(&recv_e.ty) {
                    return pe(&format!("{{ let __a: Rc<dyn std::any::Any> = ({}).clone(); (Rc::downcast::<String>(__a).ok().map(|__r| (*__r).clone())) }}", expr_str(recv)));
                }
                return pe(&format!("Some({}.to_string())", expr_str(recv)));
            }
            let simple = sanitize_ty_name(qualified.rsplit('.').next().unwrap_or(qualified));
            let _ = target_simple;
            if self.is_object_ty(&recv_e.ty) {
                return pe(&format!("{{ let __a: Rc<dyn std::any::Any> = ({}).clone(); Rc::downcast::<{simple}>(__a).ok() }}", expr_str(recv)));
            }
            return pe(&format!("java_compat::downcast_rc::<{simple}>({})", expr_str(recv)));
        }
        pe(&format!("Some({})", expr_str(recv)))
    }

    fn gen_assign_stmt(&mut self, place: &IrExpr, value: &IrExpr, ctx: &mut GenCtx) -> Vec<syn::Stmt> {
        let v = self.gen_expr(value, ctx);
        let raw_s = expr_str(&v);
        let raw_s = if self.is_get_message_call(value) { format!("({raw_s}).clone().unwrap_or_default()") } else { raw_s };
        let val_s = self.coerce_to(raw_s, &value.ty, &place.ty);
        let val_s = self.value_clone_wrap(&val_s, &value.ty);
        match &place.kind {
            IrExprKind::Local(name) => {
                if self.is_field_of_owner(name, ctx) && !ctx.locals.iter().any(|l| l == name) {
                    let base = if ctx.in_ctor { "this" } else { "self" };
                    vec![syn::parse_str(&format!("*{base}.{}.borrow_mut() = {};", sanitize_ident(name), val_s)).unwrap()]
                } else {
                    vec![syn::parse_str(&format!("{} = {};", sanitize_ident(name), val_s)).unwrap()]
                }
            }
            IrExprKind::FieldAccess { target, name, .. } => {
                let recv = self.gen_expr(target, ctx);
                let recv_ty = target.ty.clone();
                let path = self.field_path_str(&recv, &recv_ty, name, ctx);
                vec![syn::parse_str(&format!("{{ *{path}.borrow_mut() = {val_s}; }}")).unwrap()]
            }
            IrExprKind::ArrayAccess { target, index } => {
                let idx = self.gen_expr(index, ctx);
                if let IrExprKind::Local(lname) = &target.kind {
                    vec![syn::parse_str(&format!("{}.set({}, {});", sanitize_ident(lname), expr_str(&idx), val_s)).unwrap()]
                } else if let IrExprKind::ArrayAccess { target: inner_t, index: inner_i } = &target.kind {
                    if let IrExprKind::Local(lname) = &inner_t.kind {
                        let idx1 = self.gen_expr(inner_i, ctx);
                        let ln = sanitize_ident(lname);
                        vec![syn::parse_str(&format!("{{ let mut __inner = java_compat::unwrap_ref({ln}.get({}).clone()); __inner.set({}, {}); {ln}.set({}, Some(__inner)); }}", expr_str(&idx1), expr_str(&idx), val_s, expr_str(&idx1))).unwrap()]
                    } else {
                        let recv = self.gen_expr(target, ctx);
                        vec![syn::parse_str(&format!("{{ let mut __a = {}; __a.set({}, {}); }}", expr_str(&recv), expr_str(&idx), val_s)).unwrap()]
                    }
                } else {
                    let recv = self.gen_expr(target, ctx);
                    vec![syn::parse_str(&format!("{{ let mut __a = {}; __a.set({}, {}); }}", expr_str(&recv), expr_str(&idx), val_s)).unwrap()]
                }
            }
            _ => vec![syn::parse_str(&format!("{};", expr_str(&self.gen_expr(place, ctx)))).unwrap()],
        }
    }
    fn is_field_of_owner(&self, name: &str, ctx: &GenCtx) -> bool {
        self.prog.types.get(&ctx.owner).map(|i| i.fields.iter().any(|f| f.name == name)).unwrap_or(false)
            || self.super_chain(&ctx.owner).iter().any(|q| self.prog.types.get(q).map(|i| i.fields.iter().any(|f| f.name == name)).unwrap_or(false))
    }
    fn gen_compound_stmt(&mut self, op: &str, place: &IrExpr, value: &IrExpr, ctx: &mut GenCtx) -> Vec<syn::Stmt> {
        // Java compound assignment: E1 op= E2 ≡ E1 = (T)((E1) op (E2)) with
        // binary numeric promotion, then a cast back to T (wrapping for int/long).
        let oper = match op { "+=" => "+", "-=" => "-", "*=" => "*", "/=" => "/", "%=" => "%", "&=" => "&", "|=" => "|", "^=" => "^", _ => "+" };
        if let IrExprKind::Local(name) = &place.kind {
            let v = self.gen_expr(value, ctx);
            let vs = expr_str(&v);
            let n = sanitize_ident(name);
            let promoted = compound_promoted(&place.ty, &value.ty);
            let new_s = compound_new_value(&n, &vs, oper, &promoted, &place.ty, &value.ty);
            if self.is_field_of_owner(name, ctx) {
                let base = if ctx.in_ctor { "this" } else { "self" };
                return vec![syn::parse_str(&format!("*{{{base}.{n}.borrow_mut()}} = {};", new_s)).unwrap()];
            }
            return vec![syn::parse_str(&format!("{n} = {};", new_s)).unwrap()];
        }
        let v = self.gen_expr(value, ctx);
        let p = self.gen_expr(place, ctx);
        vec![syn::parse_str(&format!("{{ let __cur = {}; let __nv = __cur {oper} {}; let _ = __nv; }}", expr_str(&p), expr_str(&v))).unwrap()]
    }
    fn assign_place_str(&self, _p: &syn::Expr, _ctx: &GenCtx, _v: &str) -> String { String::new() }

    fn field_path_str(&mut self, recv: &syn::Expr, recv_ty: &JType, field: &str, ctx: &GenCtx) -> String {
        // returns Rust path string to the RefCell field (without .borrow())
        let recv_s = expr_str(recv);
        let recv_q = recv_ty.erasure().type_name();
        // find owner in chain
        let mut chain: Vec<String> = vec![recv_q.clone()];
        chain.extend(self.super_chain(&recv_q));
        for (depth, owner_q) in chain.iter().enumerate() {
            if let Some(info) = self.prog.types.get(owner_q) {
                if info.fields.iter().any(|f| f.name == field) {
                    let supers = "super_.borrow().".repeat(depth);
                    // super_ is RefCell<Super>; path: recv.super_.borrow().super_.borrow()...field  (RefCell deref)
                    let mut path = recv_s.clone();
                    for _ in 0..depth { path = format!("{path}.super_.borrow()"); }
                    let _ = supers;
                    return format!("{path}.{}", sanitize_ident(field));
                }
            }
        }
        let _ = ctx;
        format!("{recv_s}.{}", sanitize_ident(field))
    }

    fn throw_stmt_string(&mut self, e: &IrExpr, ctx: &mut GenCtx) -> String {
        let ev = self.gen_expr(e, ctx);
        let tn = e.ty.erasure().type_name();
        // (use_nullable_ctor, message_expr): a null detail message (no-arg
        // construction, rethrown local, or a getMessage() argument) must
        // stay null (Option) rather than materializing as "".
        let (use_nullable_ctor, msg_s): (bool, String) = match &e.kind {
            IrExprKind::NewInstance { ty: nty, args: nargs, .. } => {
                if self.find_ir_type(&nty.erasure().type_name()).is_none() {
                    match nargs.get(0) {
                        None => (true, "None".to_string()),
                        Some(a) if self.is_get_message_call(a) => (true, expr_str(&self.gen_expr(a, ctx))),
                        Some(a) => (false, expr_str(&self.gen_expr(a, ctx))),
                    }
                } else if matches!(nargs.get(0).map(|a| a.ty.erasure()), Some(t) if t == JType::r#ref("java.lang.String")) {
                    let a = &nargs[0];
                    if self.is_get_message_call(a) { (true, expr_str(&self.gen_expr(a, ctx))) }
                    else { (false, expr_str(&self.gen_expr(a, ctx))) }
                } else {
                    (false, format!("{}.java_toString()", expr_str(&ev)))
                }
            }
            IrExprKind::Local(_) => (true, format!("{}.java_getMessage_nullable()", expr_str(&ev))),
            _ => (false, format!("({}).to_string()", expr_str(&ev))),
        };
        let ctor = if use_nullable_ctor { "with_chain_nullable" } else { "with_chain" };
        if ctx.throws {
            let mut chain = vec![tn.clone()];
            chain.extend(self.super_chain(&tn));
            if !chain.iter().any(|c| c == "java.lang.Throwable") { chain.push("java.lang.Throwable".into()); }
            if !chain.iter().any(|c| c == "java.lang.Object") { chain.push("java.lang.Object".into()); }
            format!("return Err(Box::new(java_compat::JavaThrowable::{ctor}(vec![{}], {})));", chain.iter().map(|c| format!("\"{c}\".to_string()")).collect::<Vec<_>>().join(", "), msg_s)
        } else {
            // No `throws` clause: inside a try body propagate as Err so the
            // catch dispatch can handle it; otherwise report like an uncaught
            // Java exception (JVM-style stderr) and exit 1. Internal Rust
            // panics are untouched and stay distinguishable.
            let mut chain = vec![tn.clone()];
            chain.extend(self.super_chain(&tn));
            if !chain.iter().any(|c| c == "java.lang.Throwable") { chain.push("java.lang.Throwable".into()); }
            if !chain.iter().any(|c| c == "java.lang.Object") { chain.push("java.lang.Object".into()); }
            let chain_s = chain.iter().map(|c| format!("\"{c}\".to_string()")).collect::<Vec<_>>().join(", ");
            let throwable = format!("Box::new(java_compat::JavaThrowable::{ctor}(vec![{chain_s}], {msg_s}))");
            if ctx.in_try_closure {
                format!("return Err({throwable});")
            } else {
                format!("java_compat::uncaught_throw({throwable});")
            }
        }
    }
    /// Does this break cross the try boundary (target outside the try body)?
    fn break_crosses(&self, ctx: &GenCtx, label: &str) -> bool {
        if ctx.try_slot.is_none() { return false; }
        if !label.is_empty() {
            // The label stack is [outer..., inside...] where try_label_depth
            // is the number of labels in scope when the try began. A labeled
            // break crosses iff the innermost matching label is outer.
            return match ctx.labels.iter().rposition(|l| l == label) {
                Some(pos) => pos < ctx.try_label_depth,
                None => true,
            };
        }
        // unlabeled break crosses iff no breakable was pushed inside the try
        ctx.breakables.len() <= ctx.try_boundary_depth
    }
    fn continue_crosses(&self, ctx: &GenCtx, label: &str) -> bool {
        if ctx.try_slot.is_none() { return false; }
        if !label.is_empty() {
            return match ctx.labels.iter().rposition(|l| l == label) {
                Some(pos) => pos < ctx.try_label_depth,
                None => true,
            };
        }
        ctx.continue_targets.len() <= ctx.try_boundary_depth
    }

    fn gen_try(&mut self, body: &[IrStmt], resources: &[(JType, String, IrExpr)], catches: &[(Vec<JType>, String, Vec<IrStmt>)], finally: &Option<Vec<IrStmt>>, ctx: &mut GenCtx) -> Vec<syn::Stmt> {
        let mut out: Vec<syn::Stmt> = Vec::new();
        // resource declarations before closure
        for (_t, rname, init) in resources {
            let iv = self.gen_expr(init, ctx);
            out.push(syn::parse_str(&format!("let {} = {};", sanitize_ident(rname), expr_str(&iv))).unwrap());
        }
        // Crossing completions (return / break / continue targeting outside
        // the try body) are lowered through a completion channel so they
        // survive the try closure; finally always runs before dispatch.
        let crossing_needed = body_contains_crossing(body, ctx);
        let ret_rust = self.handle_type(&ctx.ret_ty.clone());
        let slot_name = format!("__try_slot{}", self.fresh(ctx));
        if crossing_needed {
            out.push(syn::parse_str(&format!("let mut {slot_name}: Option<java_compat::TryCompletion<{ret_rust}>> = None;\n")).unwrap());
        }
        let prev_closure = ctx.in_try_closure;
        let prev_slot = ctx.try_slot.clone();
        let prev_depth = ctx.try_boundary_depth;
        let prev_label_depth = ctx.try_label_depth;
        ctx.in_try_closure = true;
        if crossing_needed {
            ctx.try_slot = Some(slot_name.clone());
            ctx.try_boundary_depth = ctx.breakables.len();
            ctx.try_label_depth = ctx.labels.len();
        }
        ctx.breakables.push(CtxKind::TryCatch);
        let body_stmts = self.gen_stmts(body, ctx);
        ctx.breakables.pop();
        ctx.in_try_closure = prev_closure;
        ctx.try_slot = prev_slot;
        ctx.try_boundary_depth = prev_depth;
        ctx.try_label_depth = prev_label_depth;
        // Build the lowering from the already-constructed body statements
        // plus individually parsed glue statements. Never round-trip the
        // whole try through generated text: a bare-block first statement
        // makes block parsing stop early and silently drop the rest.
        let closure_ty = if crossing_needed { format!("java_compat::TryCompletion<{ret_rust}>") } else { "()".to_string() };
        let tail_expr = if crossing_needed { "Ok(java_compat::TryCompletion::ReturnUnit)" } else { "Ok(())" };
        let body_s = stmts_to_string(&body_stmts);
        push_parsed_stmt(&mut out, &format!("let __try_res: Result<{closure_ty}, Box<java_compat::JavaThrowable>> = (|| {{ {body_s} {tail_expr} }} )();"));
        // Catch dispatch as a single match statement (parsed on its own).
        let mut arms = String::from("match __try_res { Ok(_) => {}, Err(__e) => {");
        let mut first = true;
        for (tys, pname, cbody) in catches {
            for ty in tys {
                let tname = ty.erasure().type_name();
                let cbody_s = stmts_to_string(&self.gen_stmts(cbody, ctx));
                if first {
                    arms.push_str(&format!("if __e.is_a(\"{tname}\") {{ let {} = (*__e).clone(); {} }} else ", sanitize_ident(pname), cbody_s));
                    first = false;
                } else {
                    arms.push_str(&format!("if __e.is_a(\"{tname}\") {{ let {} = (*__e).clone(); {} }} else ", sanitize_ident(pname), cbody_s));
                }
            }
        }
        if ctx.throws {
            arms.push_str("{ return Err(__e); } } }");
        } else {
            arms.push_str("{ java_compat::uncaught_throw(__e); } } }");
        }
        push_parsed_stmt(&mut out, &arms);
        if let Some(fin) = finally {
            out.extend(self.gen_stmts(fin, ctx));
        }
        if crossing_needed {
            // Build the dispatch by quoting each inner match separately
            // (proven to parse) and splicing the token streams into the
            // outer match. Text-parsing the whole nested dispatch fails in
            // syn at the labeled-break arms.
            let break_ts = break_dispatch_ts(ctx);
            let cont_ts = continue_dispatch_ts(ctx);
            let slot_ident: proc_macro2::TokenStream = slot_name.parse().expect("slot ident");
            let ret_stmt: proc_macro2::TokenStream = if ctx.throws {
                quote::quote! { return Ok(__v) }
            } else {
                quote::quote! { return __v }
            };
            let unit_stmt: proc_macro2::TokenStream = if ctx.throws {
                quote::quote! { return Ok(()) }
            } else if ctx.ret_ty == JType::Void {
                quote::quote! { return }
            } else {
                quote::quote! { return Default::default() }
            };
            let dispatch_stmt: syn::Stmt = syn::parse_quote! {
                if let Some(__comp) = #slot_ident {
                    match __comp {
                        java_compat::TryCompletion::ReturnValue(__v) => { #ret_stmt }
                        java_compat::TryCompletion::ReturnUnit => { #unit_stmt }
                        java_compat::TryCompletion::Break(__l) => { #break_ts },
                        java_compat::TryCompletion::Continue(__l) => { #cont_ts },
                    }
                }
            };
            out.push(dispatch_stmt);
        }
        out
    }

    fn gen_switch_stmt(&mut self, selector: &IrExpr, form: &str, arms: &[IrSwitchArm], ctx: &mut GenCtx) -> Vec<syn::Stmt> {
        let sel = self.gen_expr(selector, ctx);
        let sel_ty = selector.ty.clone();
        let mut code = String::new();
        code.push_str(&format!("let __sel = {};\n", expr_str(&sel)));
        if !sel_ty.is_primitive() && sel_ty != JType::Null {
            code.push_str("java_compat::require_selector_nonnull(&__sel);\n");
        }
        if form == "colon" {
            code.push_str("let mut __matched = false;\n");
            code.push_str("'jswitch: {\n");
            ctx.breakables.push(CtxKind::SwitchStmt("'jswitch".to_string()));
            for arm in arms {
                let conds = self.match_conds(arm, &sel_ty, ctx);
                let body_s = match &arm.body { IrSwitchBody::Colon(stmts) => stmts_to_string(&self.gen_stmts(stmts, ctx)), _ => String::new() };
                code.push_str(&format!("if !__matched && ({}) {{ __matched = true; }}\n", conds), );
                code.push_str(&format!("if __matched {{ {body_s} }}\n"));
            }
            ctx.breakables.pop();
            code.push_str("}\n");
            return pstmts(&code);
        }
        // arrow statement switch
        ctx.breakables.push(CtxKind::SwitchStmt("'jswitch".to_string()));
        code.push_str("'jswitch: {\n");
        let mut first = true;
        for arm in arms {
            let conds = self.match_conds(arm, &sel_ty, ctx);
            let arm_body = match &arm.body {
                IrSwitchBody::Expr(e) => { let ev = self.gen_expr(e, ctx); format!("{};", expr_str(&ev)) }
                IrSwitchBody::Block(stmts) => stmts_to_string(&self.gen_stmts(stmts, ctx)),
                IrSwitchBody::Throw(e) => self.throw_stmt_string(e, ctx),
                IrSwitchBody::Colon(stmts) => stmts_to_string(&self.gen_stmts(stmts, ctx)),
            };
            if first { code.push_str(&format!("if {conds} {{ {arm_body} }}")); first = false; }
            else { code.push_str(&format!(" else if {conds} {{ {arm_body} }}")); }
        }
        ctx.breakables.pop();
        code.push_str("\n}\n");
        pstmts(&code)
    }
    fn match_conds(&mut self, arm: &IrSwitchArm, sel_ty: &JType, ctx: &mut GenCtx) -> String {
        let mut parts = Vec::new();
        for lab in &arm.labels {
            match lab {
                IrSwitchLabel::Default => parts.push("true".into()),
                IrSwitchLabel::Const(e) => {
                    let ev = self.gen_expr(e, ctx);
                    if sel_ty.erasure() == JType::r#ref("java.lang.String") {
                        parts.push(format!("java_compat::string_equals(&__sel, &{})", expr_str(&ev)));
                    } else {
                        parts.push(format!("__sel == {}", expr_str(&ev)));
                    }
                }
                IrSwitchLabel::EnumConst { enum_ty, name } => {
                    let en = sanitize_ty_name(&enum_ty.simple_name());
                    parts.push(format!("__sel == {}::{}", en, sanitize_ty_name(name)));
                }
            }
        }
        if parts.is_empty() { "false".into() } else { parts.join(" || ") }
    }

    // ---------- expressions ----------
    fn gen_expr(&mut self, e: &IrExpr, ctx: &mut GenCtx) -> syn::Expr {
        match &e.kind {
            IrExprKind::Lit(lit) => self.lit_expr(lit),
            IrExprKind::Local(name) => {
                if ctx.locals.iter().any(|l| l == name) {
                    pe(&sanitize_ident(name))
                } else if ctx.in_trait && self.is_field_of_owner(name, ctx) {
                    pe(&format!("self.get_{}()", sanitize_ident(name)))
                } else if self.is_field_of_owner(name, ctx) {
                    let base = if ctx.in_ctor { "this" } else { "self" };
                    let owner_ty = JType::r#ref(&ctx.owner);
                    let path = self.field_path_str(&pe(base), &owner_ty, name, ctx);
                    pe(&format!("{{ {path}.borrow().clone() }}"))
                } else {
                    pe(&sanitize_ident(name))
                }
            }
            IrExprKind::This => pe(if ctx.in_ctor { "this" } else { "self" }),
            IrExprKind::SuperThis => pe("self.super_.borrow()"),
            IrExprKind::FieldAccess { target, name, .. } => self.gen_field_access(target, name, e, ctx),
            IrExprKind::StaticField { owner, name } => {
                if let Some(v) = builtin_const_value(owner, name) { return pe(&v); }
                let o = sanitize_ty_name(owner.rsplit('.').next().unwrap_or(owner));
                pe(&format!("{}__{}.with(|c| c.borrow().clone())", o.to_uppercase(), sanitize_ident(name).to_uppercase()))
            }
            IrExprKind::ArrayAccess { target, index } => {
                let t = self.gen_expr(target, ctx); let i = self.gen_expr(index, ctx);
                let inner_is_array = matches!(&target.ty, JType::Array(inner) if matches!(**inner, JType::Array(_)));
                if inner_is_array {
                    pe(&format!("{{ let __a = ({}).clone(); java_compat::unwrap_ref(__a.get({}).clone()) }}", expr_str(&t), expr_str(&i)))
                    // note: unwrapped JavaArray value; outer .get applied by enclosing ArrayAccess via its own clone
                } else {
                    pe(&format!("{{ let __a = ({}).clone(); __a.get({}).clone() }}", expr_str(&t), expr_str(&i)))
                }
            }
            IrExprKind::ArrayLength(t) => {
                let te = self.gen_expr(t, ctx);
                match &t.ty {
                    JType::Ref { qualified, .. } if qualified == "java.lang.String" => pe(&format!("java_compat::utf16_len(&{})", expr_str(&te))),
                    _ => pe(&format!("{{ let __a = ({}).clone(); __a.len() }}", expr_str(&te))),
                }
            }
            IrExprKind::ArrayCreate { ty, dims, init } => self.gen_array_create(ty, dims, init, e, ctx),
            IrExprKind::Cast { ty, expr } => self.gen_cast(ty, expr, ctx),
            IrExprKind::Instanceof { expr, ty, pattern_var } => {
                let _ = pattern_var;
                let recv = self.gen_expr(expr, ctx);
                let target_q = ty.erasure().type_name();
                if ty.erasure() == JType::r#ref("java.lang.String") {
                    return pe("true");
                }
                if let Some(tv) = self.prog.types.get(&target_q) {
                    let _ = tv;
                    let simple = sanitize_ty_name(target_q.rsplit('.').next().unwrap_or(&target_q));
                    return pe(&format!("java_compat::instanceof_check::<{}>(&*({}))", simple, expr_str(&recv)));
                }
                pe(&format!("{{ let _ = {}; false }}", expr_str(&recv)))
            }
            IrExprKind::Binary { op, left, right } => self.gen_binary(op, left, right, e, ctx),
            IrExprKind::Unary { op, expr, prefix } => {
                let inner = self.gen_expr(expr, ctx);
                if *prefix && (op == "-" || op == "+" || op == "!" || op == "~") {
                    pe(&format!("({}{})", op, expr_str(&inner)))
                } else { pe(&format!("({}{})", op, expr_str(&inner))) }
            }
            IrExprKind::Ternary { cond, a, b } => {
                let c = self.gen_expr(cond, ctx);
                let a_e = self.gen_expr(a, ctx);
                let a_s = self.value_clone_wrap(&expr_str(&a_e), &a.ty);
                let b_e = self.gen_expr(b, ctx);
                let b_s = self.value_clone_wrap(&expr_str(&b_e), &b.ty);
                pe(&format!("if {} {{ {} }} else {{ {} }}", expr_str(&c), a_s, b_s))
            }
            IrExprKind::Assign { place, value } => {
                // as expression: statement form handled in gen_stmt; here produce assignment expr for locals
                let v = self.gen_expr(value, ctx);
                match &place.kind {
                    IrExprKind::Local(name) => pe(&format!("{{ let __v = {}; {} = __v.clone(); __v }}", expr_str(&v), sanitize_ident(name))),
                    _ => {
                        let p = self.gen_expr(place, ctx);
                        pe(&format!("{{ let __v = {}; {} = __v.clone(); __v }}", expr_str(&v), expr_str(&p)))
                    }
                }
            }
            IrExprKind::CompoundAssign { op, place, value } => {
                let v = self.gen_expr(value, ctx);
                let oper = match op.as_str() { "+=" => "+", "-=" => "-", "*=" => "*", "/=" => "/", "%=" => "%", "&=" => "&", "|=" => "|", "^=" => "^", _ => "+" };
                match &place.kind {
                    IrExprKind::Local(name) => pe(&format!("{{ let __v = {} {oper} {}; {} = __v.clone(); __v }}", sanitize_ident(name), expr_str(&v), sanitize_ident(name))),
                    _ => { let p = self.gen_expr(place, ctx); pe(&format!("{{ let __cur = {}; let __nv = __cur {oper} {}; __nv }}", expr_str(&p), expr_str(&v))) }
                }
            }
            IrExprKind::IncDec { op, expr, prefix } => {
                let inner = self.gen_expr(expr, ctx);
                let delta_op = if op == "inc" { "+" } else { "-" };
                if let IrExprKind::Local(name) = &expr.kind {
                    let n = sanitize_ident(name);
                    if *prefix { pe(&format!("{{ {n} = {n} {delta_op} 1; {n} }}")) } else { pe(&format!("{{ let __old = {n}; {n} = {n} {delta_op} 1; __old }}")) }
                } else {
                    pe(&expr_str(&inner))
                }
            }
            IrExprKind::ClassLit(ty) => {
                let q = ty.erasure().type_name();
                pe(&format!("\"{q}\".to_string()"))
            }
            IrExprKind::NewInstance { ty, args, ctor_target } => self.gen_new(ty, args, ctor_target, e, ctx),
            IrExprKind::Call { receiver, target, type_args: _, args, invocation } => self.gen_call(receiver, target, args, invocation, e, ctx),
            IrExprKind::SwitchExpr { selector, arms } => self.gen_switch_expr(selector, arms, e, ctx),
            IrExprKind::Unsupported { feature } => {
                self.diag("JTR-E0502", format!("unsupported construct in v1 lowering: {feature}"));
                pe("panic!(\"unsupported construct\")")
            }
        }
    }
    fn lit_expr(&self, lit: &java_parser::Lit) -> syn::Expr {
        use java_parser::Lit as JL;
        match lit {
            JL::Int(s) => pe(&format!("{}i32", clean_int(s))),
            JL::Long(s) => pe(&format!("{}i64", clean_int(s))),
            JL::Float(s) => pe(&format!("{}f32", clean_float(s))),
            JL::Double(s) => pe(&format!("{}f64", clean_float(s))),
            JL::Bool(b) => pe(if *b { "true" } else { "false" }),
            JL::Char(v, _) => pe(&format!("{v}u16")),
            JL::Str(s) => pe(&format!("{}.to_string()", syn::LitStr::new(s, proc_macro2::Span::call_site()).token())),
            JL::Null => pe("None"),
        }
    }
    fn gen_field_access(&mut self, target: &IrExpr, name: &str, _e: &IrExpr, ctx: &mut GenCtx) -> syn::Expr {
        if ctx.in_trait && matches!(target.kind, IrExprKind::This) {
            return pe(&format!("self.get_{}()", sanitize_ident(name)));
        }
        if name == "length" && matches!(target.ty, JType::Array(_)) {
            let te = self.gen_expr(target, ctx);
            // enum values() is generated as Vec<Self>; .len() also works there
            return pe(&format!("{{ let __a = {}.clone(); __a.len() as i32 }}", expr_str(&te)));
        }
        // static field via TypeName target handled by StaticField in IR? parser FieldAccess on Name type:
        if let IrExprKind::Local(tname) = &target.kind {
            if let Some(q) = self.prog.resolve_simple(tname, "", &[], &[]) {
                if self.prog.types.contains_key(&q) {
                    if let Some(f) = self.prog.all_fields_of(self.prog, &q).into_iter().find(|f| f.name == name) {
                        if f.mods.iter().any(|m| m == "static") {
                            if let Some(v) = builtin_const_value(&q, name) { return pe(&v); }
                            let o = sanitize_ty_name(q.rsplit('.').next().unwrap_or(&q));
                            return pe(&format!("{}__{}.with(|c| c.borrow().clone())", o.to_uppercase(), sanitize_ident(name).to_uppercase()));
                        }
                    }
                    if self.is_enum(&q) {
                        return pe(&format!("{}::{}", sanitize_ty_name(q.rsplit('.').next().unwrap_or(&q)), sanitize_ty_name(name)));
                    }
                }
            }
        }
        let recv = self.gen_expr(target, ctx);
        let recv_ty = target.ty.clone();
        if recv_ty.erasure() == JType::r#ref("java.lang.String") && name == "length" { /* handled as field? no */ }
        // trait receiver getter
        if self.is_dyn_type(&recv_ty.erasure().type_name()) {
            return pe(&format!("{{ let __r = {}; __r.get_{}() }}", expr_str(&recv), sanitize_ident(name)));
        }
        let path = self.field_path_str(&recv, &recv_ty, name, ctx);
        pe(&format!("{{ {path}.borrow().clone() }}"))
    }
    fn gen_cast(&mut self, ty: &JType, expr: &IrExpr, ctx: &mut GenCtx) -> syn::Expr {
        let inner = self.gen_expr(expr, ctx);
        let from = expr.ty.clone();
        let inner_s = expr_str(&inner);
        if ty.is_primitive() || from.is_primitive() {
            let rt = base_rust_type(ty, self.prog);
            return pe(&format!("({} as {})", inner_s, rt));
        }
        if from == *ty { return inner; }
        let target_q = ty.erasure().type_name();
        let from_q = from.erasure().type_name();
        // Object-typed targets/values: model as Rc<dyn Any>
        if target_q == "java.lang.Object" || target_q == "Object" {
            let concrete = self.handle_type(&from);
            if concrete.starts_with("Rc<") {
                return pe(&format!("{{ let __c: Rc<dyn std::any::Any> = ({}).clone(); __c }}", inner_s));
            }
            return pe(&format!("{{ let __c: Rc<dyn std::any::Any> = Rc::new(({}).clone()); __c }}", inner_s));
        }
        if from_q == "java.lang.Object" || from_q == "Object" {
            let concrete = self.handle_type(ty);
            if concrete.starts_with("Rc<") {
                let inner_ty = concrete.trim_start_matches("Rc<").trim_end_matches('>');
                return pe(&format!("{{ let __a: Rc<dyn std::any::Any> = {}; Rc::downcast::<{}>(__a.clone()).unwrap_or_else(|_| panic!(\"java.lang.ClassCastException\")) }}", inner_s, inner_ty));
            }
            return pe(&format!("{{ let __a: Rc<dyn std::any::Any> = {}; (*Rc::downcast::<{}>(__a.clone()).unwrap_or_else(|_| panic!(\"java.lang.ClassCastException\"))).clone() }}", inner_s, concrete));
        }
        if self.is_dyn_type(&from.erasure().type_name()) {
            // downcast Rc<dyn> to concrete Rc<Struct>
            let simple = sanitize_ty_name(target_q.rsplit('.').next().unwrap_or(&target_q));
            if self.is_dyn_type(&target_q) {
                return pe(&format!("{{ let __c = {}; __c }}", inner_s));
            }
            return pe(&format!("java_compat::cast_rc::<{simple}>({})", inner_s));
        }
        // concrete -> supertype: clone with dyn coercion via annotation in block
        if self.is_dyn_type(&target_q) {
            let tn = trait_name(&target_q);
            return pe(&format!("{{ let __c: Rc<dyn {tn}> = {}; __c }}", inner_s));
        }
        inner
    }
    fn gen_binary(&mut self, op: &str, left: &IrExpr, right: &IrExpr, e: &IrExpr, ctx: &mut GenCtx) -> syn::Expr {
        let l = self.gen_expr(left, ctx);
        let r = self.gen_expr(right, ctx);
        let lt = left.ty.clone();
        let rt = right.ty.clone();
        let prim_name = |t: &JType| -> Option<String> {
            if let JType::Primitive(p) = t { Some(p.clone()) } else { None }
        };
        let is_num = |t: &JType| -> bool {
            matches!(prim_name(t).as_deref(), Some("byte" | "short" | "int" | "long" | "float" | "double" | "char"))
        };
        // Java binary numeric promotion
        let promoted: Option<&'static str> = if is_num(&lt) && is_num(&rt) {
            let a = prim_name(&lt).unwrap_or_default();
            let b = prim_name(&rt).unwrap_or_default();
            if a == "double" || b == "double" { Some("f64") }
            else if a == "float" || b == "float" { Some("f32") }
            else if a == "long" || b == "long" { Some("i64") }
            else { Some("i32") }
        } else { None };
        let ls_raw = expr_str(&l);
        let rs_raw = expr_str(&r);
        let (ls, rs) = match promoted {
            Some(p) => (format!("({ls_raw} as {p})"), format!("({rs_raw} as {p})")),
            None => (ls_raw.clone(), rs_raw.clone()),
        };
        match op {
            "+" => {
                match promoted {
                    Some("f64") | Some("f32") => pe(&format!("({ls} + {rs})")),
                    Some(_) => pe(&format!("{ls}.wrapping_add({rs})")),
                    None => {
                        // Java string concat renders a null operand as "null".
                        let l = if self.is_get_message_call(left) { format!("({ls_raw}).clone().unwrap_or_else(|| \"null\".to_string())") } else { ls_raw.clone() };
                        let r = if self.is_get_message_call(right) { format!("({rs_raw}).clone().unwrap_or_else(|| \"null\".to_string())") } else { rs_raw.clone() };
                        pe(&format!("({l} + {r})"))
                    }
                }
            }
            "-" => {
                match promoted {
                    Some("f64") | Some("f32") => pe(&format!("({ls} - {rs})")),
                    Some(_) => pe(&format!("{ls}.wrapping_sub({rs})")),
                    None => pe(&format!("({ls_raw} - {rs_raw})")),
                }
            }
            "*" => {
                match promoted {
                    Some("f64") | Some("f32") => pe(&format!("({ls} * {rs})")),
                    Some(_) => pe(&format!("{ls}.wrapping_mul({rs})")),
                    None => pe(&format!("({ls_raw} * {rs_raw})")),
                }
            }
            "/" => {
                match promoted {
                    Some("f64") | Some("f32") => pe(&format!("({ls} / {rs})")),
                    Some("i64") => pe(&format!("java_compat::div_long({ls}, {rs}){}", if ctx.in_try_closure { "?" } else { ".unwrap()" })),
                    Some(_) => pe(&format!("java_compat::div_int({ls}, {rs}){}", if ctx.in_try_closure { "?" } else { ".unwrap()" })),
                    None => pe(&format!("({ls_raw} / {rs_raw})")),
                }
            }
            "%" => {
                match promoted {
                    Some("f64") | Some("f32") => pe(&format!("({ls} % {rs})")),
                    Some("i64") => pe(&format!("java_compat::rem_long({ls}, {rs}){}", if ctx.in_try_closure { "?" } else { ".unwrap()" })),
                    Some(_) => pe(&format!("java_compat::rem_int({ls}, {rs}){}", if ctx.in_try_closure { "?" } else { ".unwrap()" })),
                    None => pe(&format!("({ls_raw} % {rs_raw})")),
                }
            }
            "<<" => {
                if lt == prim_t("long") { pe(&format!("({ls_raw} as i64).wrapping_shl({rs_raw} as u32)")) }
                else { pe(&format!("({ls_raw} as i32).wrapping_shl({rs_raw} as u32)")) }
            }
            ">>" => {
                if lt == prim_t("long") { pe(&format!("({ls_raw} as i64).wrapping_shr({rs_raw} as u32)")) }
                else { pe(&format!("({ls_raw} as i32).wrapping_shr({rs_raw} as u32)")) }
            }
            ">>>" => {
                if lt == prim_t("long") { pe(&format!("({ls_raw} as u64).wrapping_shr({rs_raw} as u32) as i64")) }
                else { pe(&format!("({ls_raw} as u32).wrapping_shr({rs_raw} as u32) as i32")) }
            }
            "==" => {
                if (self.is_get_message_call(left) && Self::is_null_expr(right)) || (self.is_get_message_call(right) && Self::is_null_expr(left)) {
                    let m = if self.is_get_message_call(left) { &ls_raw } else { &rs_raw };
                    return pe(&format!("({m}).is_none()"));
                } else if self.is_get_message_call(left) && rt.erasure() == JType::r#ref("java.lang.String") {
                    pe(&format!("java_compat::nullable_string_equals(&({ls_raw}), &({rs_raw}))"))
                } else if self.is_get_message_call(right) && lt.erasure() == JType::r#ref("java.lang.String") {
                    pe(&format!("java_compat::nullable_string_equals(&({rs_raw}), &({ls_raw}))"))
                } else if lt.erasure() == JType::r#ref("java.lang.String") {
                    pe(&format!("java_compat::string_equals(&({ls_raw}), &({rs_raw}))"))
                } else if promoted.is_some() {
                    pe(&format!("({ls} == {rs})"))
                } else if matches!(lt, JType::Ref { .. }) || matches!(lt, JType::Array(_)) {
                    // reference identity (Rc handles): pointer equality
                    pe(&format!("Rc::ptr_eq(&({ls_raw}), &({rs_raw}))"))
                } else {
                    pe(&format!("({ls_raw} == {rs_raw})"))
                }
            }
            "!=" => {
                if (self.is_get_message_call(left) && Self::is_null_expr(right)) || (self.is_get_message_call(right) && Self::is_null_expr(left)) {
                    let m = if self.is_get_message_call(left) { &ls_raw } else { &rs_raw };
                    return pe(&format!("({m}).is_some()"));
                } else if self.is_get_message_call(left) && rt.erasure() == JType::r#ref("java.lang.String") {
                    pe(&format!("!java_compat::nullable_string_equals(&({ls_raw}), &({rs_raw}))"))
                } else if self.is_get_message_call(right) && lt.erasure() == JType::r#ref("java.lang.String") {
                    pe(&format!("!java_compat::nullable_string_equals(&({rs_raw}), &({ls_raw}))"))
                } else if lt.erasure() == JType::r#ref("java.lang.String") {
                    pe(&format!("!java_compat::string_equals(&({ls_raw}), &({rs_raw}))"))
                } else if promoted.is_some() {
                    pe(&format!("({ls} != {rs})"))
                } else if matches!(lt, JType::Ref { .. }) || matches!(lt, JType::Array(_)) {
                    pe(&format!("!Rc::ptr_eq(&({ls_raw}), &({rs_raw}))"))
                } else {
                    pe(&format!("({ls_raw} != {rs_raw})"))
                }
            }
            "<" | "<=" | ">" | ">=" => {
                if promoted.is_some() {
                    pe(&format!("({ls} {op} {rs})"))
                } else {
                    pe(&format!("({ls_raw} {op} {rs_raw})"))
                }
            }
            "&" | "|" | "^" if promoted.is_some() => pe(&format!("({ls} {op} {rs})")),
            _ => pe(&format!("({ls_raw} {op} {rs_raw})")).into(),
        }
        .into()
    }
    fn gen_array_create(&mut self, ty: &JType, dims: &[Option<IrExpr>], init: &Option<Vec<IrExpr>>, e: &IrExpr, ctx: &mut GenCtx) -> syn::Expr {
        if let Some(items) = init {
            let elem_tys: Vec<String> = items.iter().map(|i| expr_str(&self.gen_expr(i, ctx))).collect();
            let elem_ty = match ty { JType::Array(inner) => self.stored_type(inner), _ => "i32".into() };
            if matches!(ty, JType::Array(inner) if matches!(**inner, JType::Array(_))) {
                return pe(&format!("java_compat::JavaArray::new(vec![{}])", elem_tys.join(", ")));
            }
            let _ = elem_ty;
            return pe(&format!("java_compat::JavaArray::new(vec![{}])", elem_tys.join(", ")));
        }
        // sized creation (recursive for multi-dim; ty is the element base type)
        let _ = e;
        let elem = match ty { JType::Array(inner) => (**inner).clone(), other => other.clone() };
        pe(&self.create_dims_str(&elem, dims, ctx))
    }
    fn nested_array_type(&self, elem: &JType, depth: usize) -> String {
        if depth <= 1 { format!("java_compat::JavaArray<{}>", self.stored_type(elem)) }
        else { format!("java_compat::JavaArray<Option<{}>>", self.nested_array_type(elem, depth - 1)) }
    }
    fn create_dims_str(&mut self, elem: &JType, dims: &[Option<IrExpr>], ctx: &mut GenCtx) -> String {
        if dims.is_empty() {
            return format!("java_compat::JavaArray::new(vec![])");
        }
        let d0 = dims[0].as_ref().map(|d| expr_str(&self.gen_expr(d, ctx))).unwrap_or_else(|| "0".into());
        if dims.len() == 1 {
            let et = self.stored_type(elem);
            return format!("java_compat::JavaArray::new((0..({d0} as usize)).map(|_| Default::default()).collect::<Vec<{et}>>())");
        }
        let inner = self.create_dims_str(elem, &dims[1..], ctx);
        let inner_ty = self.nested_array_type(elem, dims.len() - 1);
        format!("java_compat::JavaArray::new((0..({d0} as usize)).map(|_| Some({inner})).collect::<Vec<Option<{inner_ty}>>>() )")
    }
    fn gen_new(&mut self, ty: &JType, args: &[IrExpr], ctor_target: &str, e: &IrExpr, ctx: &mut GenCtx) -> syn::Expr {
        let q = ty.erasure().type_name();
        let arg_strs: Vec<String> = args.iter().map(|a| { let s = expr_str(&self.gen_expr(a, ctx)); let at = a.ty.clone(); let s = if self.is_get_message_call(a) { format!("({s}).clone().unwrap_or_default()") } else { s }; self.value_clone_wrap(&s, &at) }).collect();
        match q.as_str() {
            "java.util.ArrayList" => return pe("java_compat::JavaArrayList::new()"),
            "java.util.HashMap" => return pe("java_compat::JavaHashMap::new()"),
            "java.util.HashSet" => return pe("java_compat::JavaHashSet::new()"),
            "java.util.Random" => {
                if arg_strs.is_empty() { return pe("java_compat::JavaRandom::new()"); }
                return pe(&format!("java_compat::JavaRandom::new_seed({} as i64)", arg_strs[0]));
            }
            "java.lang.StringBuilder" => {
                if arg_strs.is_empty() { return pe("java_compat::JavaStringBuilder::new()"); }
                let a0 = &args[0];
                if a0.ty == JType::r#ref("java.lang.String") { return pe(&format!("java_compat::JavaStringBuilder::with_str(&{})", arg_strs[0])); }
                return pe("java_compat::JavaStringBuilder::new()");
            }
            "java.lang.String" => {
                if args.is_empty() { return pe("String::new()"); }
                let a0 = &args[0];
                return match &a0.ty {
                    JType::Ref { qualified, .. } if qualified == "java.lang.StringBuilder" => pe(&format!("{}.to_java_string()", arg_strs[0])),
                    JType::Array(elem) if **elem == JType::prim("char") => pe(&format!("java_compat::string_from_char_array(&{})", arg_strs[0])),
                    _ => pe(&format!("{}.clone()", arg_strs[0])),
                };
            }
            _ => {}
        }
        let simple = sanitize_ty_name(q.rsplit('.').next().unwrap_or(&q));
        // ctor name by signature lookup: find ctor index in IR type
        let ctor_name = self.ctor_name_for(&q, ctor_target);
        if ctor_name == "new_default" {
            return pe(&format!("Rc::new({simple}::new_default())"));
        }
        pe(&format!("{simple}::{ctor_name}({})", arg_strs.join(", ")))
    }
    fn ctor_name_for(&self, qualified: &str, ctor_target: &str) -> String {
        if let Some(td) = IR_REGISTRY.with(|r| r.borrow().iter().find(|t| t.qualified == qualified).cloned()) {
            let ctors: Vec<&IrMethod> = td.methods.iter().filter(|m| m.kind == "ctor").collect();
            for (i, c) in ctors.iter().enumerate() {
                if c.signature == ctor_target { return if i == 0 { "new".into() } else { format!("new__{i}") }; }
            }
            if ctors.is_empty() { return "new_default".into(); }
            if ctors.len() == 1 { return "new".into(); }
        }
        "new".into()
    }
    fn catalog_owner(simple: &str) -> Option<&'static str> {
        match simple {
            "String" => Some("java.lang.String"),
            "Math" => Some("java.lang.Math"),
            "Integer" => Some("java.lang.Integer"),
            "Long" => Some("java.lang.Long"),
            "Double" => Some("java.lang.Double"),
            "Float" => Some("java.lang.Float"),
            "Boolean" => Some("java.lang.Boolean"),
            "Character" => Some("java.lang.Character"),
            "Byte" => Some("java.lang.Byte"),
            "Short" => Some("java.lang.Short"),
            "System" => Some("java.lang.System"),
            "Arrays" => Some("java.util.Arrays"),
            "Collections" => Some("java.util.Collections"),
            "Objects" => Some("java.util.Objects"),
            "Optional" => Some("java.util.Optional"),
            "ArrayList" => Some("java.util.ArrayList"),
            "HashMap" => Some("java.util.HashMap"),
            "HashSet" => Some("java.util.HashSet"),
            "List" => Some("java.util.List"),
            _ => None,
        }
    }
    fn static_owner_of(&self, receiver: &IrExpr, ctx: &GenCtx) -> Option<String> {
        if let IrExprKind::Local(tname) = &receiver.kind {
            if ctx.locals.iter().any(|l| l == tname) { return None; }
            if let Some(q) = self.prog.types.keys().find(|q| q.rsplit('.').next().map(|s| s == tname.as_str()).unwrap_or(false)).cloned() {
                return Some(q);
            }
            if let Some(q) = Self::catalog_owner(tname) { return Some(q.to_string()); }
        }
        None
    }
    fn field_decl_ty(&self, owner_q: &str, name: &str) -> Option<JType> {
        for q in std::iter::once(owner_q.to_string()).chain(self.super_chain(owner_q)) {
            if let Some(td) = self.find_ir_type(&q) {
                if let Some(f) = td.fields.iter().find(|f| f.name == name) { return Some(f.ty.clone()); }
            }
        }
        None
    }
    fn field_is_stored_option(&self, ty: &JType) -> bool {
        match ty {
            JType::Ref { qualified, .. } => {
                let simple = qualified.rsplit('.').next().unwrap_or(qualified);
                let excluded = ["String", "ArrayList", "List", "Collection", "HashMap", "Map", "HashSet", "Set", "Optional", "Random", "StringBuilder", "Integer", "Long", "Double", "Float", "Boolean", "Character", "Byte", "Short", "Object"];
                !excluded.contains(&simple) && !self.is_enum(qualified)
            }
            _ => false,
        }
    }
    fn obj_ref_str(&self, s: &str, ty: &JType) -> String {
        match ty {
            JType::Ref { qualified, .. } if qualified == "java.lang.String" || qualified == "java.lang.Object" => format!("&({s})"),
            JType::Ref { qualified, .. } if self.is_enum(qualified) => format!("&format!(\"{{:?}}\", {s})"),
            JType::Ref { qualified, .. } if ["java.lang.Integer", "java.lang.Long", "java.lang.Double", "java.lang.Float", "java.lang.Boolean", "java.lang.Character", "java.lang.Byte", "java.lang.Short"].contains(&qualified.as_str()) => format!("&({s}.to_string())"),
            JType::Ref { qualified, .. } if self.is_dyn_type(qualified) => format!("&({s}.toString())"),
            JType::Ref { .. } => format!("&({s}.java_toString())"),
            _ => format!("&({s}.to_string())"),
        }
    }
    fn value_of_expr(&self, arg_str: &str, ty: &JType) -> syn::Expr {
        let f = match ty {
            JType::Primitive(p) if p == "int" => "value_of_int",
            JType::Primitive(p) if p == "long" => "value_of_long",
            JType::Primitive(p) if p == "double" || p == "float" => "value_of_double",
            JType::Primitive(p) if p == "boolean" => "value_of_bool",
            JType::Primitive(p) if p == "char" => "value_of_int",
            _ => "value_of_obj",
        };
        if matches!(ty, JType::Primitive(_)) {
            let a = if ty.type_name() == "char" { format!("({arg_str} as i32)") } else { arg_str.to_string() };
            pe(&format!("java_compat::{f}({a})"))
        } else {
            pe(&format!("java_compat::{f}({})", self.obj_ref_str(arg_str, ty)))
        }
    }
    fn is_mutating_method(name: &str) -> bool {
        matches!(name, "add" | "put" | "remove" | "remove_at" | "remove_obj" | "add_at" | "clear" | "set" | "append_str" | "append_builder" | "append_char_array" | "append_char" | "append_int" | "append_long" | "append_bool" | "append_double" | "append_obj" | "set_char_at" | "reverse" | "next_int" | "next_int_bound" | "next_long" | "next_double" | "next_boolean")
    }
    fn place_call(&mut self, recv: &IrExpr, rust_method: &str, call_args: &[String], mutating: bool, ctx: &mut GenCtx) -> Option<syn::Expr> {
        let args_s = call_args.join(", ");
        match &recv.kind {
            IrExprKind::Local(name) => {
                if ctx.locals.iter().any(|l| l == name) {
                    Some(pe(&format!("{}.{}({})", sanitize_ident(name), rust_method, args_s)))
                } else if self.is_field_of_owner(name, ctx) {
                    let base = if ctx.in_ctor { "this" } else { "self" };
                    let owner_ty = JType::r#ref(&ctx.owner);
                    let path = self.field_path_str(&pe(base), &owner_ty, name, ctx);
                    let decl = self.field_decl_ty(&ctx.owner.clone(), name);
                    if decl.as_ref().map(|d| self.field_is_stored_option(d)).unwrap_or(false) {
                        Some(pe(&format!("{{ let __v = {path}.borrow().clone(); java_compat::unwrap_ref(__v).{rust_method}({args_s}) }}")))
                    } else if mutating {
                        Some(pe(&format!("{{ let mut __g = {path}.borrow_mut(); __g.{rust_method}({args_s}) }}")))
                    } else {
                        Some(pe(&format!("{{ let __g = {path}.borrow(); __g.{rust_method}({args_s}) }}")))
                    }
                } else { None }
            }
            IrExprKind::FieldAccess { target, name, .. } => {
                let target_e = self.gen_expr(target, ctx);
                let path = self.field_path_str(&target_e, &target.ty.clone(), name, ctx);
                let decl = self.field_decl_ty(&target.ty.erasure().type_name(), name);
                if decl.as_ref().map(|d| self.field_is_stored_option(d)).unwrap_or(false) {
                    Some(pe(&format!("{{ let __v = {path}.borrow().clone(); java_compat::unwrap_ref(__v).{rust_method}({args_s}) }}")))
                } else if mutating {
                    Some(pe(&format!("{{ let mut __g = {path}.borrow_mut(); __g.{rust_method}({args_s}) }}")))
                } else {
                    Some(pe(&format!("{{ let __g = {path}.borrow(); __g.{rust_method}({args_s}) }}")))
                }
            }
            IrExprKind::This => {
                let base = if ctx.in_ctor { "this" } else { "self" };
                Some(pe(&format!("{base}.{rust_method}({args_s})")))
            }
            _ => None,
        }
    }
    fn place_mut_ref(&mut self, arg: &IrExpr, ctx: &mut GenCtx) -> Option<String> {
        match &arg.kind {
            IrExprKind::Local(name) => {
                if ctx.locals.iter().any(|l| l == name) {
                    Some(format!("&mut {}", sanitize_ident(name)))
                } else if self.is_field_of_owner(name, ctx) {
                    let base = if ctx.in_ctor { "this" } else { "self" };
                    let path = self.field_path_str(&pe(base), &JType::r#ref(&ctx.owner.clone()), name, ctx);
                    Some(format!("&mut *{path}.borrow_mut()"))
                } else { None }
            }
            IrExprKind::FieldAccess { target, name, .. } => {
                let te = self.gen_expr(target, ctx);
                let path = self.field_path_str(&te, &target.ty.clone(), name, ctx);
                Some(format!("&mut *{path}.borrow_mut()"))
            }
            _ => None,
        }
    }
    fn gen_static_call(&mut self, owner_q: &str, method: &str, args: &[IrExpr], arg_strs: &[String], e: &IrExpr, ctx: &mut GenCtx) -> Option<syn::Expr> {
        let joined = arg_strs.join(", ");
        let borrow_str = |i: usize, slf: &Self| -> String {
            match args.get(i) {
                Some(a) if a.ty.erasure() == JType::r#ref("java.lang.String") => format!("&({})", arg_strs[i]),
                _ => { let _ = slf; arg_strs.get(i).cloned().unwrap_or_default() }
            }
        };
        match owner_q {
            "java.lang.String" if method == "valueOf" => {
                let a0 = args.get(0)?;
                Some(self.value_of_expr(&arg_strs[0], &a0.ty.clone()))
            }
            "java.lang.String" if method == "join" => {
                let delim = borrow_str(0, self);
                let parts = if args.len() == 2 && matches!(args[1].ty, JType::Array(_)) {
                    format!("&({}).v", arg_strs[1])
                } else {
                    let elems: Vec<String> = arg_strs[1..].iter().map(|s| format!("({s}).clone()")).collect();
                    format!("&[{}]", elems.join(", "))
                };
                Some(pe(&format!("java_compat::string_join({delim}, {parts})")))
            }
            "java.lang.Integer" if method == "parseInt" => Some(pe(&format!("java_compat::parse_int({})", borrow_str(0, self)))),
            "java.lang.Long" if method == "parseLong" => Some(pe(&format!("java_compat::parse_long({})", borrow_str(0, self)))),
            "java.lang.Double" if method == "parseDouble" => Some(pe(&format!("java_compat::parse_double({})", borrow_str(0, self)))),
            "java.lang.Float" if method == "parseFloat" => Some(pe(&format!("java_compat::parse_double({}) as f32", borrow_str(0, self)))),
            "java.lang.Boolean" if method == "parseBoolean" => Some(pe(&format!("java_compat::parse_bool({})", borrow_str(0, self)))),
            "java.lang.Math" => {
                let a0ty = args.get(0).map(|a| a.ty.clone()).unwrap_or(JType::Error);
                let fname = match method {
                    "abs" => match a0ty.type_name().as_str() { "long" => "math_abs_long", "double" => "math_abs_double", "float" => "math_abs_float", _ => "math_abs_int" },
                    "max" => match a0ty.type_name().as_str() { "long" => "math_max_long", "double" => "math_max_double", "float" => "math_max_float", _ => "math_max_int" },
                    "min" => match a0ty.type_name().as_str() { "long" => "math_min_long", "double" => "math_min_double", "float" => "math_min_float", _ => "math_min_int" },
                    "sqrt" => "math_sqrt", "pow" => "math_pow", "floor" => "math_floor", "ceil" => "math_ceil",
                    "round" => if a0ty == prim_t("float") { "math_round_float" } else { "math_round_double" },
                    "random" => return Some(pe("java_compat::math_random()")),
                    _ => return None,
                };
                Some(pe(&format!("java_compat::{fname}({joined})")))
            }
            "java.util.Arrays" if method == "sort" => {
                let a0 = args.get(0)?;
                let is_int = matches!(&a0.ty, JType::Array(inner) if **inner == prim_t("int"));
                let f = if is_int { "arrays_sort_int" } else { "arrays_sort_obj" };
                if let Some(mr) = self.place_mut_ref(a0, ctx) {
                    Some(pe(&format!("{{ java_compat::{f}({mr}); }}")))
                } else {
                    Some(pe(&format!("{{ let mut __a = {}; java_compat::{f}(&mut __a); }}", arg_strs[0])))
                }
            }
            "java.util.Arrays" if method == "asList" => {
                if args.len() == 1 && matches!(args[0].ty, JType::Array(_)) {
                    Some(pe(&format!("java_compat::JavaArrayList {{ v: ({}) .v.clone() }}", arg_strs[0])))
                } else {
                    Some(pe(&format!("java_compat::JavaArrayList {{ v: vec![{}] }}", joined)))
                }
            }
            "java.util.Arrays" if method == "toString" => {
                let a0 = args.get(0)?;
                let is_str = matches!(&a0.ty, JType::Array(inner) if inner.erasure() == JType::r#ref("java.lang.String"));
                let f = if is_str { "arrays_to_string_str" } else { "arrays_to_string" };
                Some(pe(&format!("java_compat::{f}(&({}))", arg_strs[0])))
            }
            "java.util.Arrays" if method == "equals" => {
                let a0 = args.get(0)?;
                let is_int = matches!(&a0.ty, JType::Array(inner) if **inner == prim_t("int"));
                let f = if is_int { "arrays_equals_int" } else { "arrays_equals_obj" };
                Some(pe(&format!("java_compat::{f}(&({}), &({}))", arg_strs[0], arg_strs[1])))
            }
            "java.util.Arrays" if method == "copyOf" => {
                Some(pe(&format!("java_compat::arrays_copy_of(&({}), {})", arg_strs[0], arg_strs[1])))
            }
            "java.util.Collections" if method == "sort" || method == "reverse" => {
                let a0 = args.get(0)?;
                let f = if method == "sort" { "collections_sort" } else { "collections_reverse" };
                if let Some(mr) = self.place_mut_ref(a0, ctx) {
                    Some(pe(&format!("{{ java_compat::{f}({mr}); }}")))
                } else {
                    Some(pe(&format!("{{ let mut __l = {}; java_compat::{f}(&mut __l); }}", arg_strs[0])))
                }
            }
            "java.util.Collections" if method == "fill" => {
                let a0 = args.get(0)?;
                if let Some(mr) = self.place_mut_ref(a0, ctx) {
                    Some(pe(&format!("{{ java_compat::collections_fill({mr}, {}); }}", arg_strs[1])))
                } else {
                    Some(pe(&format!("{{ let mut __l = {}; java_compat::collections_fill(&mut __l, {}); }}", arg_strs[0], arg_strs[1])))
                }
            }
            "java.util.Collections" if method == "max" || method == "min" => {
                let f = if method == "max" { "collections_max" } else { "collections_min" };
                Some(pe(&format!("java_compat::{f}(&({}))", arg_strs[0])))
            }
            "java.util.Collections" if method == "singletonList" => {
                Some(pe(&format!("java_compat::collections_singleton({})", arg_strs[0])))
            }
            "java.util.Collections" if method == "emptyList" => Some(pe("java_compat::JavaArrayList::new()")),
            "java.util.Collections" if method == "unmodifiableList" => Some(pe(&arg_strs[0])),
            "java.util.Objects" if method == "requireNonNull" => Some(pe(&arg_strs[0])),
            "java.util.Objects" if method == "equals" => {
                let a0 = args.get(0)?;
                if a0.ty.is_primitive() {
                    Some(pe(&format!("({} == {})", arg_strs[0], arg_strs[1])))
                } else if a0.ty.erasure() == JType::r#ref("java.lang.String") || a0.ty.erasure() == JType::r#ref("java.lang.Object") {
                    Some(pe(&format!("java_compat::string_equals(&({}), &({}))", arg_strs[0], arg_strs[1])))
                } else if self.is_enum(&a0.ty.erasure().type_name()) {
                    Some(pe(&format!("({} == {})", arg_strs[0], arg_strs[1])))
                } else {
                    Some(pe(&format!("java_compat::object_to_string(&({})", arg_strs[0])))
                }
            }
            "java.util.Objects" if method == "hashCode" => {
                let a0 = args.get(0)?;
                match &a0.ty {
                    JType::Primitive(p) if p == "int" || p == "short" || p == "byte" => Some(pe(&arg_strs[0])),
                    JType::Primitive(p) if p == "long" => Some(pe(&format!("((({} >> 32) ^ {}) as i32)", arg_strs[0], arg_strs[0]))),
                    JType::Primitive(_) => Some(pe(&arg_strs[0])),
                    _ if a0.ty.erasure() == JType::r#ref("java.lang.String") => Some(pe(&format!("java_compat::java_string_hash(&({}))", arg_strs[0]))),
                    _ => Some(pe(&format!("java_compat::identity_hash(0)"))),
                }
            }
            "java.util.Objects" if method == "toString" => {
                let a0 = args.get(0)?;
                if a0.ty.erasure() == JType::r#ref("java.lang.String") {
                    Some(pe(&format!("({}).clone()", arg_strs[0])))
                } else {
                    Some(pe(&format!("({}).to_string()", self.obj_ref_str(&arg_strs[0], &a0.ty.clone()))))
                }
            }
            "java.util.Optional" if method == "of" || method == "ofNullable" => {
                Some(pe(&format!("Some({})", arg_strs[0])))
            }
            "java.util.Optional" if method == "empty" => {
                let rt = self.handle_type(&e.ty);
                let inner = rt.trim_start_matches("Option<").trim_end_matches('>').to_string();
                let inner = if inner.is_empty() || inner == rt { "String".to_string() } else { inner };
                Some(pe(&format!("None::<{inner}>")))
            }
            _ => {
                if !owner_q.starts_with("java.") {
                    let simple = sanitize_ty_name(owner_q.rsplit('.').next().unwrap_or(owner_q));
                    Some(pe(&format!("{simple}::java_{}({joined})", sanitize_ident(method))))
                } else { None }
            }
        }
    }

    /// True for builtin (non-user) `java.lang.Throwable` subtypes, whose
    /// runtime values are `Box<JavaThrowable>` (catch variables, builtin
    /// throw helpers) rather than generated structs.
    fn is_builtin_throwable_q(&self, q: &str) -> bool {
        (q == "java.lang.Throwable" || self.super_chain(q).iter().any(|s| s == "java.lang.Throwable"))
            && self.find_ir_type(q).is_none()
    }
    /// `Throwable.getMessage()` call on a builtin throwable receiver.
    /// Such calls lower to `Option<String>` (`None` = Java null message);
    /// consumption sites render/coerce per Java string semantics.
    fn is_get_message_call(&self, e: &IrExpr) -> bool {
        if let IrExprKind::Call { receiver: Some(r), target, .. } = &e.kind {
            let m = target.rsplit('#').next().unwrap_or(target).split('(').next().unwrap_or(target);
            m == "getMessage" && self.is_builtin_throwable_q(&r.ty.erasure().type_name())
        } else { false }
    }
    fn is_null_expr(e: &IrExpr) -> bool {
        e.ty == JType::Null || matches!(&e.kind, IrExprKind::Lit(java_parser::Lit::Null))
    }
    fn gen_call(&mut self, receiver: &Option<Box<IrExpr>>, target: &str, args: &[IrExpr], invocation: &str, e: &IrExpr, ctx: &mut GenCtx) -> syn::Expr {
        let recv_ty0 = receiver.as_ref().map(|r| r.ty.clone()).unwrap_or(JType::Error);
        let recv_ty = match receiver {
            Some(r) => {
                if let IrExprKind::Local(tname) = &r.kind {
                    self.prog.types.keys().find(|q| q.rsplit('.').next().map(|s| s == tname.as_str()).unwrap_or(false)).map(|q| JType::r#ref(q)).unwrap_or(recv_ty0.clone())
                } else { recv_ty0.clone() }
            }
            None => recv_ty0.clone(),
        };
        let method_name = target.rsplit('#').next().unwrap_or(target).split('(').next().unwrap_or(target).to_string();
        // Throwable.getMessage() on a builtin throwable receiver yields
        // Option<String> (None = Java null detail message).
        if method_name == "getMessage" {
            if let Some(r) = receiver {
                if self.is_builtin_throwable_q(&r.ty.erasure().type_name()) {
                    let recv_e = self.gen_expr(r, ctx);
                    // Box<JavaThrowable> is Clone; clone so repeated uses of
                    // the catch variable don't move out of it.
                    return pe(&format!("{{ let __r = ({}).clone(); __r.getMessage() }}", expr_str(&recv_e)));
                }
            }
        }
        // enum values()/valueOf() static calls and array length
        if let Some(r) = receiver {
            if method_name == "length" && matches!(r.ty, JType::Array(_)) {
                let recv_e = self.gen_expr(r, ctx);
                return pe(&format!("{{ let __a = ({}).clone(); __a.len() }}", expr_str(&recv_e)));
            }
            if let IrExprKind::Local(tname) = &r.kind {
                let q_found = self.prog.types.keys().find(|q| q.rsplit('.').next().map(|s| s == tname.as_str()).unwrap_or(false) && self.is_enum(q)).cloned();
                if let Some(q) = q_found {
                    if self.is_enum(&q) && (method_name == "values" || method_name == "valueOf") {
                        let simple = sanitize_ty_name(q.rsplit('.').next().unwrap_or(&q));
                        let arg_strs0: Vec<String> = args.iter().map(|a| { let s = expr_str(&self.gen_expr(a, ctx)); let at = a.ty.clone(); self.value_clone_wrap(&s, &at) }).collect();
                        return pe(&format!("{simple}::{method_name}({})", arg_strs0.join(", ")));
                    }
                }
            }
        }
        let obj_ty = JType::r#ref("java.lang.Object");
        let is_print_call = (method_name == "println" || method_name == "print")
            && recv_ty.erasure().type_name() == "java.io.PrintStream";
        // StringBuilder.append renders a null String operand as "null" at
        // its dispatch site, like println; keep the Option raw until then.
        let is_append_call = method_name == "append"
            && recv_ty.erasure().type_name() == "java.lang.StringBuilder";
        // String.valueOf((String) null) is "null" in Java; IR desugars
        // string-concat operands through String.valueOf, handled at dispatch.
        // (Static calls may have no receiver, so also key off the target owner.)
        let is_valueof_call = method_name == "valueOf"
            && (recv_ty.erasure().type_name() == "java.lang.String"
                || target.split('#').next().map(|o| o == "java.lang.String").unwrap_or(false));
        let arg_strs: Vec<String> = args.iter().map(|a| {
            let s = expr_str(&self.gen_expr(a, ctx));
            if method_name == "equals" { self.coerce_to(s, &a.ty, &obj_ty) }
            // Value contexts (params/locals hold plain String in the current
            // model): a null getMessage() reads as "" here; string contexts
            // (concat/print) handle null as "null" at their own sites.
            else if !is_print_call && !is_append_call && !is_valueof_call && self.is_get_message_call(a) { format!("({s}).clone().unwrap_or_default()") }
            else { self.value_clone_wrap(&s, &a.ty) }
        }).collect();
        // StringBuilder append chain flattening (IR desugar of string +)
        if method_name == "append" {
            if let Some(r) = receiver {
                if let Some(chain) = flatten_append(&r.kind) {
                    return self.gen_append_chain(chain, args, e, ctx);
                }
            }
        }
        // static call through a type-name receiver (Math.abs, Optional.of, B33.sm, ...)
        if let Some(recv) = receiver {
            if let Some(owner_q) = self.static_owner_of(recv, ctx) {
                if let Some(ex) = self.gen_static_call(&owner_q, &method_name, args, &arg_strs, e, ctx) {
                    return ex;
                }
            }
        }
        // compat mapping by receiver type
        if let Some(recv) = receiver {
            if let Some(map) = compatibility::map_call(&recv_ty, &method_name) {
                return self.gen_compat_call(map, recv, args, &arg_strs, e, ctx);
            }
        }
        // static / unqualified
        if receiver.is_none() || invocation == "static" || invocation == "super" {
            if let Some(owner_q) = target.split('#').next() {
                if owner_q.starts_with("java.") || owner_q.contains('.') && self.prog.types.contains_key(owner_q) {
                    let simple = sanitize_ty_name(owner_q.rsplit('.').next().unwrap_or(owner_q));
                    if owner_q == "java.lang.String" && method_name == "valueOf" {
                        if let Some(a0) = args.get(0) {
                            if self.is_get_message_call(a0) {
                                return pe(&format!("({}).clone().unwrap_or_else(|| \"null\".to_string())", arg_strs[0]));
                            }
                        }
                        let at = args.get(0).map(|a| a.ty.clone()).unwrap_or(JType::Error);
                        return self.value_of_expr(&arg_strs[0], &at);
                    }
                    let mname = if method_name == "<init>" { "new".to_string() } else { format!("java_{}", sanitize_ident(&method_name)) };
                    let target_is_static = self.prog.types.get(owner_q).map(|info| info.methods.iter().any(|mm| mm.name == method_name && mm.mods.iter().any(|x| x == "static"))).unwrap_or(false);
                    if target_is_static {
                        return pe(&format!("{simple}::java_{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
                    }
                    if !target_is_static && method_name != "<init>" && invocation != "super"
                        && (owner_q == ctx.owner || self.super_chain(&ctx.owner).iter().any(|s| s == owner_q)) {
                        if ctx.in_trait {
                            return pe(&format!("self.{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
                        }
                        if ctx.in_ctor {
                            return pe(&format!("this.java_{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
                        }
                        if ctx.in_static {
                            // unreachable in valid Java (instance method from static context);
                            // route through a fresh default instance rather than emitting `self.`
                            let cur = sanitize_ty_name(ctx.owner.rsplit('.').next().unwrap_or(&ctx.owner));
                            return pe(&format!("{cur}::new_default().java_{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
                        }
                        return pe(&format!("self.java_{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
                    }
                    if invocation == "super" {
                        let sup_simple = simple.clone();
                        return pe(&format!("{sup_simple}::{mname}(&self.super_.borrow(){})", if arg_strs.is_empty() { String::new() } else { format!(", {}", arg_strs.join(", ")) }));
                    }
                    return pe(&format!("{simple}::{mname}({})", arg_strs.join(", ")));
                }
            }
            // current-type static/inherited method via self
            if self.ctx_owner_static(ctx) {
                let cur = sanitize_ty_name(ctx.owner.rsplit('.').next().unwrap_or(&ctx.owner));
                return pe(&format!("{cur}::java_{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
            }
            if ctx.in_trait {
                return pe(&format!("self.{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
            }
            if ctx.in_ctor || ctx.in_static {
                // static methods of the enclosing type are associated fns;
                // instance methods from a ctor go through `this`
                let is_static_m = self.prog.types.get(&ctx.owner).map(|info| info.methods.iter().any(|mm| mm.name == method_name && mm.mods.iter().any(|x| x == "static"))).unwrap_or(false);
                if is_static_m {
                    let cur = sanitize_ty_name(ctx.owner.rsplit('.').next().unwrap_or(&ctx.owner));
                    return pe(&format!("{cur}::java_{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
                }
                if ctx.in_ctor {
                    return pe(&format!("this.java_{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
                }
                let cur = sanitize_ty_name(ctx.owner.rsplit('.').next().unwrap_or(&ctx.owner));
                return pe(&format!("{cur}::java_{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
            }
            return pe(&format!("self.java_{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
        }
        let recv = receiver.as_ref().unwrap();
        if ctx.in_trait && matches!(recv.kind, IrExprKind::This) {
            return pe(&format!("self.{}({})", sanitize_ident(&method_name), arg_strs.join(", ")));
        }
        let is_dyn = self.is_dyn_type(&recv_ty.erasure().type_name());
        let rust_method = if is_dyn { sanitize_ident(&method_name) } else { format!("java_{}", sanitize_ident(&method_name)) };
        if let Some(ex) = self.place_call(recv, &rust_method, &arg_strs, false, ctx) {
            return ex;
        }
        let recv_e = self.gen_expr(recv, ctx);
        if is_dyn {
            // Builtin throwable receivers are Box<JavaThrowable> (Clone):
            // clone so repeated catch-variable uses don't move out of it.
            let recv_s = if self.is_builtin_throwable_q(&recv_ty.erasure().type_name()) { format!("({}).clone()", expr_str(&recv_e)) } else { expr_str(&recv_e) };
            return pe(&format!("{{ let __r = {}; __r.{}({}) }}", recv_s, rust_method, arg_strs.join(", ")));
        }
        pe(&format!("{{ let __r = {}; __r.java_{}({}) }}", expr_str(&recv_e), sanitize_ident(&method_name), arg_strs.join(", ")))
    }
    fn ctx_owner_static(&self, _ctx: &GenCtx) -> bool { false }
    fn gen_append_chain(&mut self, chain: Vec<IrExpr>, args: &[IrExpr], e: &IrExpr, ctx: &mut GenCtx) -> syn::Expr {
        // chain: innermost base exprs... final receiver is append call; args are this call's args.
        let mut all_args: Vec<IrExpr> = Vec::new();
        let mut cur = chain;
        // cur currently is receiver expr of outermost append; flatten_append returned [base, arg1, arg2...] exprs in order
        let base = cur.remove(0);
        all_args.extend(cur);
        all_args.extend(args.iter().cloned());
        let base_s = expr_str(&self.gen_expr(&base, ctx));
        let mut code = format!("{{ let mut __sb = {base_s};\n");
        for a in &all_args {
            let ae = self.gen_expr(a, ctx);
            let ae_s_raw = expr_str(&ae);
            // StringBuilder.append((String) null) appends the text "null".
            let ae_s = if self.is_get_message_call(a) { format!("({ae_s_raw}).clone().unwrap_or_else(|| \"null\".to_string())") } else { ae_s_raw };
            let m = append_method_for(&a.ty);
            let arg_s = match m {
                "append_str" | "append_obj" => if a.ty.erasure() == JType::r#ref("java.lang.String") || a.ty.erasure() == JType::r#ref("java.lang.Object") { format!("&({ae_s})") } else { self.obj_ref_str(&ae_s, &a.ty) },
                "append_builder" => format!("&({ae_s})"),
                "append_char_array" => format!("&({ae_s}).v"),
                _ => ae_s,
            };
            code.push_str(&format!("__sb.{m}({arg_s});\n"));
        }
        let _ = e;
        code.push_str("__sb }");
        pe(&code)
    }
    fn gen_compat_call(&mut self, map: CallMap, recv: &IrExpr, args: &[IrExpr], arg_strs: &[String], e: &IrExpr, ctx: &mut GenCtx) -> syn::Expr {
        let recv_e = self.gen_expr(recv, ctx);
        let recv_s_raw = expr_str(&recv_e);
        // Method call on a getMessage() result: dereferencing a null
        // String is a Java NullPointerException.
        let recv_s = if self.is_get_message_call(recv) { format!("java_compat::unwrap_ref({recv_s_raw})") } else { recv_s_raw };
        match map {
            CallMap::Print(is_println) => {
                if args.is_empty() {
                    return if is_println { pe("println!()") } else { pe("print!(\"\")") };
                }
                let a = &args[0];
                let helper = print_helper(&a.ty, is_println);
                let arg_s = if self.is_get_message_call(a) {
                    // Java prints a null String as the text "null".
                    format!("({}).as_deref().unwrap_or(\"null\")", arg_strs[0])
                } else if helper.ends_with("_obj") {
                    self.obj_ref_str(&arg_strs[0], &a.ty)
                } else if a.ty == JType::r#ref("java.lang.String") || (matches!(&a.ty, JType::Ref { qualified, .. } if qualified == "String")) {
                    format!("&({})", arg_strs[0])
                } else if matches!(&a.ty, JType::Primitive(p) if p == "byte" || p == "short") {
                    format!("({} as i32)", arg_strs[0])
                } else { arg_strs[0].clone() };
                pe(&format!("java_compat::{}({})", helper, arg_s))
            }
            CallMap::CompatFn(fname) => {
                if fname == "java_compat::arrays_as_list" {
                    return pe(&format!("java_compat::JavaArrayList {{ v: vec![{}] }}", arg_strs.join(", ")));
                }
                // receiver-first free functions
                let fname2 = resolve_compat_fn(&fname, args, recv);
                if fname2 == "value_of_dispatch" {
                    let at = args.get(0).map(|x| x.ty.clone()).unwrap_or(JType::Error);
                    return self.value_of_expr(&arg_strs[0], &at);
                }
                if fname2 == "identity_str" {
                    return pe(&format!("({recv_s}).clone()"));
                }
                if fname2.starts_with("identity") {
                    // static identity (requireNonNull/unmodifiableList): value is the argument
                    if !arg_strs.is_empty() { return pe(&arg_strs[0]); }
                    return recv_e;
                }
                if fname2 == "math_random" { return pe("java_compat::math_random()"); }
                if fname2.starts_with("append") { return pe(&recv_s); }
                let borrowed: Vec<String> = args.iter().zip(arg_strs.iter()).map(|(a, s)| {
                    if a.ty.erasure() == JType::r#ref("java.lang.String") { format!("&({s})") } else { s.clone() }
                }).collect();
                pe(&format!("{fname2}(&({recv_s}){})", if borrowed.is_empty() { String::new() } else { format!(", {}", borrowed.join(", ")) }))
            }
            CallMap::StaticFn(fname) => {
                if fname == "value_of_dispatch" {
                    let at = args.get(0).map(|a| a.ty.clone()).unwrap_or(JType::Error);
                    return self.value_of_expr(&arg_strs[0], &at);
                }
                if fname == "optional_of" { return pe(&format!("Some({})", arg_strs[0])); }
                if fname == "optional_empty" {
                    let rt = self.handle_type(&e.ty);
                    let inner = rt.trim_start_matches("Option<").trim_end_matches('>').to_string();
                    let inner = if inner.is_empty() || inner == rt { "String".to_string() } else { inner };
                    return pe(&format!("None::<{inner}>"));
                }
                let borrowed: Vec<String> = args.iter().zip(arg_strs.iter()).map(|(a, s)| {
                    if a.ty.erasure() == JType::r#ref("java.lang.String") { format!("&({s})") } else { s.clone() }
                }).collect();
                pe(&format!("{fname}({})", borrowed.join(", ")))
            }
            CallMap::Inherent(mname) => {
                let recv_q = recv.ty.erasure().type_name();
                // optional special cases (clone/copy out; never move the receiver local)
                if recv_q == "java.util.Optional" {
                    let m = mname.as_str();
                    if m == "get" { return pe(&format!("({{ {} }}).clone().unwrap()", recv_s)); }
                    if m == "is_present" || m == "isPresent" { return pe(&format!("({{ {} }}).is_some()", recv_s)); }
                    if m == "or_else" || m == "orElse" { return pe(&format!("({{ {} }}).clone().unwrap_or_else(|| {})", recv_s, arg_strs[0])); }
                }
                // StringBuilder append dispatch by arg type: mutate the place, return a clone
                if mname == "append_dispatch" {
                    let at = args.get(0).map(|a| a.ty.clone()).unwrap_or(JType::Error);
                    let m = append_method_for(&at);
                    let barg = match m {
                        "append_str" | "append_obj" => if args.get(0).map(|a| self.is_get_message_call(a)).unwrap_or(false) {
                            format!("&(({}) .clone().unwrap_or_else(|| \"null\".to_string()))", arg_strs[0])
                        } else if at.erasure() == JType::r#ref("java.lang.String") || at.erasure() == JType::r#ref("java.lang.Object") { format!("&({})", arg_strs[0]) } else { self.obj_ref_str(&arg_strs[0], &at) },
                        "append_builder" => format!("&({})", arg_strs[0]),
                        "append_char_array" => format!("&({}).v", arg_strs[0]),
                        _ => arg_strs[0].clone(),
                    };
                    if let Some(side) = self.place_call(recv, m, &[barg.clone()], true, ctx) {
                        let side_s = expr_str(&side);
                        return pe(&format!("{{ let __tmp = {{ {side_s} }}; let _ = __tmp; ({recv_s}).clone() }}"));
                    }
                    return pe(&format!("{{ let mut __sb = ({}).clone(); __sb.{m}({barg}); __sb }}", recv_s));
                }
                if mname == "substring1" {
                    return pe(&format!("java_compat::substring_call1(&({recv_s}), {})", arg_strs[0]));
                }
                if mname == "remove_dispatch" {
                    let at = args.get(0).map(|a| a.ty.clone()).unwrap_or(JType::Error);
                    if at == prim_t("int") {
                        if let Some(ex) = self.place_call(recv, "remove_at", &arg_strs.to_vec(), true, ctx) { return ex; }
                        return pe(&format!("{{ let mut __l = ({}).clone(); __l.remove_at({}) }}", recv_s, arg_strs[0]));
                    }
                    let barg = vec![format!("&({})", arg_strs[0])];
                    if let Some(ex) = self.place_call(recv, "remove_obj", &barg, true, ctx) { return ex; }
                    return pe(&format!("{{ let mut __l = ({}).clone(); __l.remove_obj(&{}) }}", recv_s, arg_strs[0]));
                }
                if mname == "next_int_dispatch" {
                    if args.is_empty() {
                        if let Some(ex) = self.place_call(recv, "next_int", &[], true, ctx) { return ex; }
                        return pe(&format!("{{ let mut __r = ({}).clone(); __r.next_int() }}", recv_s));
                    }
                    if let Some(ex) = self.place_call(recv, "next_int_bound", &arg_strs.to_vec(), true, ctx) { return ex; }
                    return pe(&format!("{{ let mut __r = ({}).clone(); __r.next_int_bound({}) }}", recv_s, arg_strs[0]));
                }
                // borrowed-argument methods (contains/get-by-key/index_of/...)
                let borrow_first = matches!((recv_q.as_str(), mname.as_str()),
                    ("java.util.HashMap", "get") | ("java.util.HashMap", "contains_key") | ("java.util.HashMap", "contains_value") | ("java.util.HashMap", "remove")
                    | ("java.util.Map", "get") | ("java.util.Map", "contains_key") | ("java.util.Map", "contains_value") | ("java.util.Map", "remove")
                    | ("java.util.HashSet", "contains") | ("java.util.HashSet", "remove")
                    | ("java.util.ArrayList", "contains") | ("java.util.ArrayList", "index_of") | ("java.util.ArrayList", "last_index_of")
                    | ("java.util.List", "contains") | ("java.util.List", "index_of") | ("java.util.List", "last_index_of"));
                let call_args: Vec<String> = if borrow_first && !arg_strs.is_empty() {
                    let mut v = vec![format!("&({})", arg_strs[0])];
                    v.extend(arg_strs[1..].iter().cloned());
                    v
                } else { arg_strs.to_vec() };
                let mutating = Self::is_mutating_method(&mname);
                let is_map_get = mname == "get" && (recv_q == "java.util.HashMap" || recv_q == "java.util.Map");
                if let Some(ex) = self.place_call(recv, &mname, &call_args, mutating, ctx) {
                    if is_map_get {
                        let ex_s = expr_str(&ex);
                        return pe(&format!("({{ {ex_s} }}).expect(\"java.lang.NullPointerException\")"));
                    }
                    return ex;
                }
                let inner = format!("{{ let mut __recv = ({}).clone(); __recv.{mname}({}) }}", recv_s, call_args.join(", "));
                if is_map_get {
                    return pe(&format!("({{ {inner} }}).expect(\"java.lang.NullPointerException\")"));
                }
                pe(&inner)
            }
        }
    }
    fn gen_switch_expr(&mut self, selector: &IrExpr, arms: &[IrSwitchArm], e: &IrExpr, ctx: &mut GenCtx) -> syn::Expr {
        let sel = self.gen_expr(selector, ctx);
        let sel_ty = selector.ty.clone();
        let all_simple = arms.iter().all(|a| matches!(a.body, IrSwitchBody::Expr(_) | IrSwitchBody::Throw(_)));
        if all_simple {
            let mut code = format!("{{ let __sel = {}; ", expr_str(&sel));
            let _ = &mut code;
            let mut chain = String::from("if");
            let mut first = true;
            for arm in arms {
                let cond = self.match_conds(arm, &sel_ty, ctx);
                let val = match &arm.body {
                    IrSwitchBody::Expr(x) => expr_str(&self.gen_expr(x, ctx)),
                    IrSwitchBody::Throw(x) => self.throw_stmt_string(x, ctx),
                    _ => "unreachable!()".into(),
                };
                if first { chain.push_str(&format!(" {cond} {{ {val} }}")); first = false; }
                else { chain.push_str(&format!(" else if {cond} {{ {val} }}")); }
            }
            chain.push_str(" else { unreachable!() }");
            let _ = e;
            return pe(&format!("{{ let __sel = {}; {} }}", expr_str(&sel), chain));
        }
        // block arms: slot + labeled block
        let mut code = String::new();
        code.push_str(&format!("let __sel = {};\n", expr_str(&sel)));
        if !sel_ty.is_primitive() && sel_ty != JType::Null { code.push_str("java_compat::require_selector_nonnull(&__sel);\n"); }
        code.push_str("let mut __result_slot: Option<_> = None;\n");
        code.push_str("'jswitch: {\n");
        let mut first = true;
        for arm in arms {
            let cond = self.match_conds(arm, &sel_ty, ctx);
            let arm_body = match &arm.body {
                IrSwitchBody::Expr(x) => { let ev = self.gen_expr(x, ctx); format!("__result_slot = Some({}); break 'jswitch;", expr_str(&ev)) }
                IrSwitchBody::Block(stmts) => stmts_to_string(&self.gen_stmts(stmts, ctx)),
                IrSwitchBody::Throw(x) => self.throw_stmt_string(x, ctx),
                IrSwitchBody::Colon(stmts) => stmts_to_string(&self.gen_stmts(stmts, ctx)),
            };
            if first { code.push_str(&format!("if {cond} {{ {arm_body} }}")); first = false; }
            else { code.push_str(&format!(" else if {cond} {{ {arm_body} }}")); }
        }
        code.push_str("\n}\n");
        code.push_str(&format!("__result_slot.unwrap_or_else(|| panic!(\"switch expression completed without value\"))"));
        pe(&format!("{{ {code} }}"))
    }
}

fn prim_t(n: &str) -> JType { JType::prim(n) }

fn compound_promoted(place_ty: &JType, value_ty: &JType) -> &'static str {
    let pn = |t: &JType| -> String { if let JType::Primitive(p) = t { p.clone() } else { String::new() } };
    let a = pn(place_ty); let b = pn(value_ty);
    if a == "double" || b == "double" { "f64" }
    else if a == "float" || b == "float" { "f32" }
    else if a == "long" || b == "long" { "i64" }
    else { "i32" }
}

/// `lhs` is the (already generated) place expression text, `rhs` the value
/// expression text. Returns `(promoted_op) as place_rust_type`.
fn compound_new_value(lhs: &str, rhs: &str, oper: &str, promoted: &str, place_ty: &JType, _value_ty: &JType) -> String {
    let cast_back = match place_ty {
        JType::Primitive(p) => match p.as_str() {
            "byte" => "i8", "short" => "i16", "int" => "i32", "long" => "i64",
            "char" => "u16", "float" => "f32", "double" => "f64", "boolean" => "bool",
            _ => "i32",
        },
        _ => promoted,
    };
    let l = format!("({lhs} as {promoted})");
    let r = format!("({rhs} as {promoted})");
    let core = match (oper, promoted) {
        (_, "f64") | (_, "f32") => format!("({l} {oper} {r})"),
        ("/", "i64") => format!("java_compat::div_long({l}, {r}).unwrap()"),
        ("/", _) => format!("java_compat::div_int({l}, {r}).unwrap()"),
        ("%", "i64") => format!("java_compat::rem_long({l}, {r}).unwrap()"),
        ("%", _) => format!("java_compat::rem_int({l}, {r}).unwrap()"),
        ("+", _) => format!("{l}.wrapping_add({r})"),
        ("-", _) => format!("{l}.wrapping_sub({r})"),
        ("*", _) => format!("{l}.wrapping_mul({r})"),
        _ => format!("({l} {oper} {r})"),
    };
    if cast_back == promoted { core } else { format!("({core} as {cast_back})") }
}

/// Compile-time values for the JDK wrapper constants in the v1 Tier-1 set.
fn builtin_const_value(owner: &str, name: &str) -> Option<String> {
    let (min, max, suffix): (String, String, &str) = match owner {
        "java.lang.Integer" => ("-2147483648i32".into(), "2147483647i32".into(), "i32"),
        "java.lang.Long" => ("-9223372036854775808i64".into(), "9223372036854775807i64".into(), "i64"),
        "java.lang.Short" => ("-32768i16".into(), "32767i16".into(), "i16"),
        "java.lang.Byte" => ("-128i8".into(), "127i8".into(), "i8"),
        "java.lang.Character" => ("0u16".into(), "65535u16".into(), "u16"),
        "java.lang.Double" => ("f64::MIN".into(), "f64::MAX".into(), "f64"),
        "java.lang.Float" => ("f32::MIN".into(), "f32::MAX".into(), "f32"),
        "java.lang.Boolean" => ("false".into(), "true".into(), "bool"),
        _ => return None,
    };
    let _ = suffix;
    match name { "MIN_VALUE" => Some(min), "MAX_VALUE" => Some(max), _ => None }
}
fn expr_str(e: &syn::Expr) -> String { quote::ToTokens::to_token_stream(e).to_string() }
fn synexpr(e: syn::Expr) -> syn::Expr { e }
fn stmts_to_string(stmts: &[syn::Stmt]) -> String {
    stmts.iter().map(|s| {
        let mut t = quote::ToTokens::to_token_stream(s).to_string();
        // Statements that already end with a block (if/loops/try lowers/
        // labeled blocks) must not gain a stray semicolon: in Rust an empty
        // statement after a block statement can change how the enclosing
        // generated text re-parses (notably labeled blocks), dropping the
        // remainder of the sequence.
        let bare_block = matches!(s, syn::Stmt::Item(syn::Item::Verbatim(_)))
            || matches!(s, syn::Stmt::Expr(syn::Expr::Block(_), None) | syn::Stmt::Expr(syn::Expr::If(_), None)
                | syn::Stmt::Expr(syn::Expr::ForLoop(_), None) | syn::Stmt::Expr(syn::Expr::While(_), None)
                | syn::Stmt::Expr(syn::Expr::Loop(_), None) | syn::Stmt::Expr(syn::Expr::Match(_), None)
                | syn::Stmt::Expr(syn::Expr::TryBlock(_), None) | syn::Stmt::Expr(syn::Expr::Unsafe(_), None)
                | syn::Stmt::Expr(syn::Expr::Const(_), None));
        let has_semi = matches!(s, syn::Stmt::Local(_) | syn::Stmt::Expr(_, Some(_)) | syn::Stmt::Macro(_));
        if !bare_block && !has_semi { t.push(';'); }
        t
    }).collect::<Vec<_>>().join("\n")
}
fn default_expr_for(ty: &JType, tr: &Translator) -> String {
    match ty {
        JType::Primitive(p) => match p.as_str() {
            "boolean" => "false".into(), "char" => "0u16".into(),
            "float" => "0.0f32".into(), "double" => "0.0f64".into(),
            "long" => "0i64".into(), _ => "0i32".into(),
        },
        JType::Ref { qualified, .. } if qualified == "java.lang.String" => "String::new()".into(),
        JType::Ref { .. } => "None".into(),
        JType::Array(_) => "java_compat::JavaArray::new(vec![])".into(),
        JType::TypeVar(_) => "Default::default()".into(),
        _ => "Default::default()".into(),
    }
}
fn append_method_for(ty: &JType) -> &'static str {
    match ty {
        JType::Primitive(p) => match p.as_str() {
            "int" => "append_int", "long" => "append_long", "boolean" => "append_bool",
            "char" => "append_char", "float" | "double" => "append_double",
            _ => "append_int",
        },
        JType::Ref { qualified, .. } if qualified == "java.lang.String" => "append_str",
        JType::Ref { qualified, .. } if qualified == "java.lang.StringBuilder" => "append_builder",
        JType::Array(_) => "append_char_array",
        _ => "append_obj",
    }
}
fn flatten_append(kind: &IrExprKind) -> Option<Vec<IrExpr>> {
    // returns [base, arg1, arg2, ...] for nested append calls (StringBuilder chain)
    match kind {
        IrExprKind::Call { receiver: Some(r), target, args, .. } if target.starts_with("append(") => {
            let mut v = flatten_append(&r.kind)?;
            v.extend(args.iter().cloned());
            Some(v)
        }
        IrExprKind::NewInstance { ty, .. } if ty.erasure() == JType::r#ref("java.lang.StringBuilder") => {
            Some(vec![IrExpr { kind: kind.clone(), ty: ty.clone(), span: jtr_model::Span::dummy() }])
        }
        IrExprKind::Local(_) => None,
        _ => None,
    }
}
fn print_helper(ty: &JType, println: bool) -> String {
    let base = match ty {
        JType::Primitive(p) => match p.as_str() {
            "int" => "int", "long" => "long", "double" => "double", "float" => "float",
            "boolean" => "bool", "char" => "char", _ => "int",
        },
        JType::Ref { qualified, .. } if qualified == "java.lang.String" || qualified == "String" => "str",
        _ => "obj",
    };
    format!("{}_{}", if println { "println" } else { "print" }, base)
}
fn resolve_compat_fn(name: &str, args: &[IrExpr], recv: &IrExpr) -> String {
    let key = name.strip_prefix("java_compat::").unwrap_or(name);
    match key {
        "substring_call" => if args.len() <= 1 { "java_compat::substring_call1".into() } else { "java_compat::substring_call2".into() },
        "string_index" => if args.len() <= 1 { "java_compat::string_index_of".into() } else { "java_compat::string_index_of_from".into() },
        "string_replace_call" => {
            let at = args.get(0).map(|a| a.ty.clone()).unwrap_or(JType::Error);
            if at == prim_t("char") { "java_compat::string_replace_char_call".into() } else { "java_compat::string_replace_call".into() }
        }
        "math_abs_dispatch" => {
            let at = args.get(0).map(|a| a.ty.clone()).unwrap_or(JType::Error);
            match at.type_name().as_str() { "long" => "java_compat::math_abs_long".into(), "double" => "java_compat::math_abs_double".into(), "float" => "java_compat::math_abs_float".into(), _ => "java_compat::math_abs_int".into() }
        }
        "math_max_dispatch" | "math_min_dispatch" => {
            let at = args.get(0).map(|a| a.ty.clone()).unwrap_or(JType::Error);
            let kind = if name.starts_with("math_max") { "max" } else { "min" };
            match at.type_name().as_str() { "long" => format!("java_compat::math_{kind}_long"), "double" => format!("java_compat::math_{kind}_double"), "float" => format!("java_compat::math_{kind}_float"), _ => format!("java_compat::math_{kind}_int") }
        }
        "math_round_dispatch" => {
            let at = args.get(0).map(|a| a.ty.clone()).unwrap_or(JType::Error);
            if at == prim_t("float") { "java_compat::math_round_float".into() } else { "java_compat::math_round_double".into() }
        }
        "arrays_sort_dispatch" => {
            let rt = recv.ty.clone();
            if matches!(&rt, JType::Array(inner) if **inner == prim_t("int")) { "java_compat::arrays_sort_int".into() } else { "java_compat::arrays_sort_obj".into() }
        }
        _other => name.to_string(),
    }
}
fn contains_crossing(stmts: &[IrStmt]) -> bool {
    for s in stmts {
        match s {
            IrStmt::Return(_) => return true,
            IrStmt::Block(inner) => if contains_crossing(inner) { return true; }
            IrStmt::If { then, els, .. } => {
                if contains_crossing(then) { return true; }
                if let Some(e) = els { if contains_crossing(e) { return true; } }
            }
            _ => {}
        }
    }
    false
}

/// Depth-aware scan: does the try body contain a completion that targets
/// outside the try (return, or break/continue whose target is not a
/// loop/switch/label established inside the body)?
fn body_contains_crossing(stmts: &[IrStmt], ctx: &GenCtx) -> bool {
    fn scan(stmts: &[IrStmt], loop_depth: usize, labels_inside: &mut Vec<String>) -> bool {
        for s in stmts {
            match s {
                IrStmt::Return(_) => return true,
                IrStmt::Break(l) => {
                    if l.is_empty() { if loop_depth == 0 { return true; } }
                    else if !labels_inside.iter().any(|x| x == l) { return true; }
                }
                IrStmt::Continue(l) => {
                    if l.is_empty() { if loop_depth == 0 { return true; } }
                    else if !labels_inside.iter().any(|x| x == l) { return true; }
                }
                IrStmt::Block(inner) => if scan(inner, loop_depth, labels_inside) { return true; }
                IrStmt::If { then, els, .. } => {
                    if scan(then, loop_depth, labels_inside) { return true; }
                    if let Some(e) = els { if scan(e, loop_depth, labels_inside) { return true; } }
                }
                IrStmt::While { body, .. } | IrStmt::DoWhile { body, .. } => {
                    if scan(body, loop_depth + 1, labels_inside) { return true; }
                }
                IrStmt::For { body, .. } => if scan(body, loop_depth + 1, labels_inside) { return true; },
                IrStmt::SwitchStmt { arms, .. } => {
                    for a in arms {
                        match &a.body {
                            IrSwitchBody::Colon(b) | IrSwitchBody::Block(b) => if scan(b, loop_depth + 1, labels_inside) { return true; },
                            _ => {}
                        }
                    }
                }
                IrStmt::Labeled(l, inner) => {
                    labels_inside.push(l.clone());
                    let r = scan(inner, loop_depth, labels_inside);
                    labels_inside.pop();
                    if r { return true; }
                }
                IrStmt::Try { body, catches, finally, .. } => {
                    if scan(body, loop_depth, labels_inside) { return true; }
                    for (_, _, b) in catches { if scan(b, loop_depth, labels_inside) { return true; } }
                    if let Some(f) = finally { if scan(f, loop_depth, labels_inside) { return true; } }
                }
                IrStmt::Synchronized { body, .. } => if scan(body, loop_depth, labels_inside) { return true; },
                _ => {}
            }
        }
        false
    }
    // A labeled break/continue whose label is not established inside the
    // try body crosses the boundary (whether the label is outer or absent);
    // labels pushed during the scan are local to the try body.
    let _ = ctx;
    let mut inside: Vec<String> = Vec::new();
    scan(stmts, 0, &mut inside)
}

fn break_dispatch_ts(ctx: &GenCtx) -> proc_macro2::TokenStream {
    // dispatch on the runtime label string to the matching outer break;
    // unlabeled break uses the innermost enclosing breakable target.
    // Built with quote! (not parsed text): `syn`'s lexer rejects a bare
    // labeled break as a match-arm body when round-tripped through text.
    let mut arms = proc_macro2::TokenStream::new();
    for l in &ctx.labels {
        let lit = syn::LitStr::new(l, proc_macro2::Span::call_site());
        let id = syn::Ident::new(&sanitize_ident(l), proc_macro2::Span::call_site());
        let apos = proc_macro2::Punct::new('\'', proc_macro2::Spacing::Joint);
        arms.extend(quote::quote! { #lit => { break #apos #id } });
    }
    let fb = dispatch_break_fallback(ctx);
    let fb_core = fb.trim_end_matches(';');
    // `break 'label` via quote!: the label is an Ident spliced after `'`,
    // which quote renders as a lifetime — exactly the token shape wanted.
    let fb_ts: proc_macro2::TokenStream = if let Some(rest) = fb_core.strip_prefix("break '") {
        let id = syn::Ident::new(&sanitize_ident(rest), proc_macro2::Span::call_site());
        let apos = proc_macro2::Punct::new('\'', proc_macro2::Spacing::Joint);
        quote::quote! { break #apos #id }
    } else if fb_core == "break" || fb_core.is_empty() {
        quote::quote! { break }
    } else {
        fb_core.parse().expect("break fallback tokens")
    };
    quote::quote! {
        match __l.as_str() {
            #arms
            _ => { #fb_ts; }
        }
    }
}
fn continue_dispatch_ts(ctx: &GenCtx) -> proc_macro2::TokenStream {
    let mut arms = proc_macro2::TokenStream::new();
    for l in &ctx.labels {
        let lit = syn::LitStr::new(l, proc_macro2::Span::call_site());
        let id = syn::Ident::new(&sanitize_ident(l), proc_macro2::Span::call_site());
        let apos = proc_macro2::Punct::new('\'', proc_macro2::Spacing::Joint);
        arms.extend(quote::quote! { #lit => { continue #apos #id } });
    }
    let inner: proc_macro2::TokenStream = match ctx.continue_targets.last() {
        Some(Some(l)) => {
            let id = syn::Ident::new(&sanitize_ident(l), proc_macro2::Span::call_site());
            let apos = proc_macro2::Punct::new('\'', proc_macro2::Spacing::Joint);
            quote::quote! { break #apos #id; }
        }
        _ => quote::quote! { continue; },
    };
    quote::quote! {
        match __l.as_str() {
            #arms
            _ => { #inner }
        }
    }
}
fn innermost_breakable(ctx: &GenCtx) -> String {
    for b in ctx.breakables.iter().rev() {
        match b {
            CtxKind::Loop(_) => return String::new(),
            CtxKind::SwitchStmt(l) => return l.clone(),
            CtxKind::SwitchExpr(_) => continue,
            CtxKind::TryCatch => continue,
        }
    }
    String::new()
}

/// Fallback break target string for the completion dispatch: mirrors
/// `break_target` for the innermost enclosing construct, including the
/// labeled for-body block used as the continue target.
fn dispatch_break_fallback(ctx: &GenCtx) -> String {
    // for-loop bodies are wrapped in a labeled block used as continue target;
    // an unlabeled break crossing to that loop must break the loop itself,
    // which the labeled block break achieves (update still runs? No — Java
    // break skips the update; the labeled block encloses only the body, so
    // breaking it lands on the update, which is wrong for break but right
    // for continue. Discriminate via continue_targets depth.)
    let inner = innermost_breakable(ctx);
    if !inner.is_empty() { return format!("break {inner};"); }
    // inside a for-body labeled block: unlabeled break should exit the loop;
    // breaking the body block runs the update once — emulate loop exit by
    // breaking with the loop's own label if the loop was labeled, else the
    // body-block label is the closest legal target (documented approximation
    // for unlabeled-break-across-try in for loops; labeled breaks are exact).
    match ctx.continue_targets.last() {
        Some(Some(l)) => format!("break '{l};"),
        _ => "break;".to_string(),
    }
}

thread_local! {
    static IR_REGISTRY: std::cell::RefCell<Vec<IrTypeDecl>> = const { std::cell::RefCell::new(Vec::new()) };
}
pub fn register_ir_types(doc: &IrDocument) {
    IR_REGISTRY.with(|r| {
        let mut v = r.borrow_mut();
        for m in &doc.modules { for t in &m.types { if !v.iter().any(|x: &IrTypeDecl| x.qualified == t.qualified) { v.push(t.clone()); } } }
    });
}
fn clean_int(s: &str) -> String {
    let t = s.replace('_', "");
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16).map(|v| v.to_string()).unwrap_or_else(|_| "0".into())
    } else if let Some(bin) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        i64::from_str_radix(bin, 2).map(|v| v.to_string()).unwrap_or_else(|_| "0".into())
    } else { t }
}
fn clean_float(s: &str) -> String { s.replace('_', "") }
