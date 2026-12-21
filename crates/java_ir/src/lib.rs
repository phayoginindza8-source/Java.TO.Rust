//! Versioned Java IR: typed, desugared lowering of the resolved AST.
//! Schema v1 (IR doc §4 as revised Gate 0-R4). Every expr carries its
//! semantic type; modules carry a completeness flag (error sentinel
//! lifecycle, rule 7).

use jtr_model::{Diagnostic, JType, Span};
use java_parser::{CompilationUnit, Expr, Lit, Member, Stmt, SwitchArm, SwitchBody, SwitchLabel, TypeDecl, TypeKind};
use semantic::ResolvedProgram;
use std::collections::HashMap;

pub const IR_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug)]
pub struct IrTypeParam { pub name: String, pub bounds: Vec<JType> }

#[derive(Clone, Debug)]
pub struct IrField {
    pub name: String, pub ty: JType, pub erasure: String, pub slot_ref: bool,
    pub mods: Vec<String>, pub init: Option<IrExpr>, pub span: Span,
}
#[derive(Clone, Debug)]
pub struct IrParam { pub name: String, pub ty: JType, pub varargs: bool }
#[derive(Clone, Debug)]
pub struct IrMethod {
    pub signature: String, pub kind: String, // method|ctor|static_init|instance_init
    pub name: String, pub type_params: Vec<IrTypeParam>, pub params: Vec<IrParam>,
    pub ret: JType, pub erasure_params: Vec<String>, pub erasure_ret: String,
    pub throws: Vec<JType>, pub mods: Vec<String>,
    pub dispatch: String, // static|virtual|interface
    pub overrides: Option<String>, pub bridge: bool,
    pub explicit_ctor_call: Option<Box<IrExpr>>,
    pub body: Vec<IrStmt>, pub span: Span,
}
#[derive(Clone, Debug)]
pub struct IrInit { pub is_static: bool, pub body: Vec<IrStmt> }
#[derive(Clone, Debug)]
pub struct IrEnumConst { pub name: String, pub args: Vec<IrExpr>, pub has_body: bool }

#[derive(Clone, Debug)]
pub struct IrTypeDecl {
    pub qualified: String, pub kind: String, pub type_id: u32, pub mods: Vec<String>,
    pub annotations: Vec<String>, pub type_params: Vec<IrTypeParam>,
    pub fields: Vec<IrField>, pub methods: Vec<IrMethod>, pub initializers: Vec<IrInit>,
    pub enum_consts: Vec<IrEnumConst>, pub permits: Vec<JType>,
    pub extends: Option<JType>, pub implements: Vec<JType>,
    pub outer: Option<String>, pub is_static_nested: bool, pub span: Span,
}

#[derive(Clone, Debug)]
pub struct IrModule {
    pub package: String, pub source_files: Vec<String>,
    pub types: Vec<IrTypeDecl>, pub complete: bool,
}
#[derive(Clone, Debug)]
pub struct IrDocument { pub schema_version: u32, pub modules: Vec<IrModule> }

#[derive(Clone, Debug)]
pub enum IrSwitchBody {
    Colon(Vec<IrStmt>),
    Expr(IrExpr),
    Block(Vec<IrStmt>),
    Throw(IrExpr),
}
#[derive(Clone, Debug)]
pub enum IrSwitchLabel {
    Const(IrExpr),
    EnumConst { enum_ty: JType, name: String },
    Default,
}
#[derive(Clone, Debug)]
pub struct IrSwitchArm { pub labels: Vec<IrSwitchLabel>, pub body: IrSwitchBody }

#[derive(Clone, Debug)]
pub enum IrStmt {
    Block(Vec<IrStmt>),
    LocalDecl { ty: JType, name: String, init: Option<IrExpr> },
    ExprStmt(IrExpr),
    If { cond: IrExpr, then: Vec<IrStmt>, els: Option<Vec<IrStmt>> },
    While { cond: IrExpr, body: Vec<IrStmt> },
    DoWhile { body: Vec<IrStmt>, cond: IrExpr },
    For { init: Vec<IrStmt>, cond: Option<IrExpr>, update: Vec<IrExpr>, body: Vec<IrStmt> },
    SwitchStmt { selector: IrExpr, form: String, arms: Vec<IrSwitchArm> },
    Return(Option<IrExpr>),
    Throw(IrExpr),
    Try { body: Vec<IrStmt>, resources: Vec<(JType, String, IrExpr)>, catches: Vec<(Vec<JType>, String, Vec<IrStmt>)>, finally: Option<Vec<IrStmt>> },
    Break(String),
    Continue(String),
    Yield(IrExpr),
    Labeled(String, Vec<IrStmt>),
    Synchronized { expr: IrExpr, body: Vec<IrStmt> },
}
#[derive(Clone, Debug)]
pub struct IrExpr { pub kind: IrExprKind, pub ty: JType, pub span: Span }
#[derive(Clone, Debug)]
pub enum IrExprKind {
    Lit(Lit),
    Local(String),
    FieldAccess { target: Box<IrExpr>, name: String, owner: String },
    StaticField { owner: String, name: String },
    Call { receiver: Option<Box<IrExpr>>, target: String, type_args: Vec<JType>, args: Vec<IrExpr>, invocation: String },
    NewInstance { ty: JType, args: Vec<IrExpr>, ctor_target: String },
    Cast { ty: JType, expr: Box<IrExpr> },
    Instanceof { expr: Box<IrExpr>, ty: JType, pattern_var: Option<String> },
    Binary { op: String, left: Box<IrExpr>, right: Box<IrExpr> },
    Unary { op: String, expr: Box<IrExpr>, prefix: bool },
    Ternary { cond: Box<IrExpr>, a: Box<IrExpr>, b: Box<IrExpr> },
    Assign { place: Box<IrExpr>, value: Box<IrExpr> },
    CompoundAssign { op: String, place: Box<IrExpr>, value: Box<IrExpr> },
    IncDec { op: String, expr: Box<IrExpr>, prefix: bool },
    ArrayAccess { target: Box<IrExpr>, index: Box<IrExpr> },
    ArrayLength(Box<IrExpr>),
    ArrayCreate { ty: JType, dims: Vec<Option<IrExpr>>, init: Option<Vec<IrExpr>> },
    ClassLit(JType),
    SwitchExpr { selector: Box<IrExpr>, arms: Vec<IrSwitchArm> },
    This,
    SuperThis,
    Unsupported { feature: String },
}

pub struct LowerOutcome { pub document: IrDocument, pub diagnostics: Vec<Diagnostic> }

fn slot_ref(ty: &JType) -> bool {
    matches!(ty, JType::Ref { .. } | JType::Array(_) | JType::TypeVar(_))
}
fn erasure_str(ty: &JType) -> String { ty.erasure().type_name() }

struct Lowerer<'a> {
    prog: &'a ResolvedProgram,
    pkg: String,
    type_params: Vec<String>,
    method_type_params: Vec<String>,
    counter: u32,
    cur_selector_ty: Option<JType>,
}
impl<'a> Lowerer<'a> {
    fn ty_of(&self, e: &Expr) -> JType {
        self.prog.expr_types.get(&(e.span().file, e.span().start, e.span().end)).cloned().unwrap_or(JType::Error)
    }
    fn resolve(&self, ty: &JType) -> JType { resolve_in(self.prog, ty, &self.pkg, &self.type_params, &self.method_type_params) }

    fn lower_stmts(&mut self, stmts: &[Stmt]) -> Vec<IrStmt> {
        stmts.iter().map(|s| self.lower_stmt(s)).collect()
    }
    fn lower_stmt_as_vec(&mut self, s: &Stmt) -> Vec<IrStmt> { vec![self.lower_stmt(s)] }

    fn lower_stmt(&mut self, s: &Stmt) -> IrStmt {
        match s {
            Stmt::Block(body, _) => IrStmt::Block(self.lower_stmts(body)),
            Stmt::LocalDecl { ty, name, init, .. } => {
                let rty = if *ty == JType::r#ref("var") {
                    init.as_ref().map(|i| self.ty_of(i)).unwrap_or(JType::Error)
                } else { self.resolve(ty) };
                IrStmt::LocalDecl { ty: rty, name: name.clone(), init: init.as_ref().map(|i| self.lower_expr(i)) }
            }
            Stmt::ExprStmt(e) => {
                // explicit ctor invocation at statement start: this(...)/super(...)
                IrStmt::ExprStmt(self.lower_expr(e))
            }
            Stmt::If { cond, then, els, .. } => IrStmt::If {
                cond: self.lower_expr(cond),
                then: self.lower_stmt_as_vec(then),
                els: els.as_ref().map(|e| self.lower_stmt_as_vec(e)),
            },
            Stmt::While { cond, body, .. } => IrStmt::While { cond: self.lower_expr(cond), body: self.lower_stmt_as_vec(body) },
            Stmt::DoWhile { body, cond, .. } => IrStmt::DoWhile { body: self.lower_stmt_as_vec(body), cond: self.lower_expr(cond) },
            Stmt::For { init, cond, update, body, .. } => IrStmt::For {
                init: init.as_ref().map(|i| self.lower_stmt_as_vec(i)).unwrap_or_default(),
                cond: cond.as_ref().map(|c| self.lower_expr(c)),
                update: update.iter().map(|u| self.lower_expr(u)).collect(),
                body: self.lower_stmt_as_vec(body),
            },
            Stmt::ForEach { ty, name, iter, body, .. } => {
                // desugar to iterator/index loop in IR
                let ity = self.ty_of(iter);
                let elem_ty = self.resolve(ty);
                let lowered_iter = self.lower_expr(iter);
                let mut stmts: Vec<IrStmt> = Vec::new();
                if let JType::Array(elem) = &ity {
                    let idx_name = format!("__idx{}", self.fresh());
                    stmts.push(IrStmt::LocalDecl { ty: JType::prim("int"), name: idx_name.clone(), init: Some(self.mk(IrExprKind::Lit(Lit::Int("0".into())), JType::prim("int"), iter.span())) });
                    let len_e = self.mk(IrExprKind::ArrayLength(Box::new(lower_expr_clone(&lowered_iter))), JType::prim("int"), iter.span());
                    let elem_decl = IrStmt::LocalDecl { ty: (**elem).clone(), name: name.clone(), init: Some(self.mk(IrExprKind::ArrayAccess { target: Box::new(lower_expr_clone(&lowered_iter)), index: Box::new(self.mk(IrExprKind::Local(idx_name.clone()), JType::prim("int"), iter.span())) }, (**elem).clone(), iter.span())) };
                    let mut body_stmts = vec![elem_decl];
                    body_stmts.extend(self.lower_stmt_as_vec(body));
                    let inc = IrStmt::ExprStmt(self.mk(IrExprKind::IncDec { op: "inc".into(), expr: Box::new(self.mk(IrExprKind::Local(idx_name), JType::prim("int"), iter.span())), prefix: false }, JType::prim("int"), iter.span()));
                    body_stmts.push(inc);
                    stmts.push(IrStmt::While { cond: self.mk(IrExprKind::Binary { op: "<".into(), left: Box::new(self.mk(IrExprKind::Local(stmts[0].local_name().unwrap_or_default()), JType::prim("int"), iter.span())), right: Box::new(len_e) }, JType::prim("boolean"), iter.span()), body: body_stmts });
                    IrStmt::Block(stmts)
                } else {
                    // Iterable: iterator local, while hasNext
                    let it_name = format!("__iter{}", self.fresh());
                    let has_next = self.mk(IrExprKind::Call { receiver: Some(Box::new(self.mk(IrExprKind::Local(it_name.clone()), JType::r#ref("java.util.Iterator"), iter.span()))), target: "java.util.Iterator#hasNext()".into(), type_args: vec![], args: vec![], invocation: "virtual".into() }, JType::prim("boolean"), iter.span());
                    let next_e = self.mk(IrExprKind::Call { receiver: Some(Box::new(self.mk(IrExprKind::Local(it_name.clone()), JType::r#ref("java.util.Iterator"), iter.span()))), target: "java.util.Iterator#next()".into(), type_args: vec![], args: vec![], invocation: "virtual".into() }, elem_ty.clone(), iter.span());
                    let elem_decl = IrStmt::LocalDecl { ty: elem_ty.clone(), name: name.clone(), init: Some(self.cast_if_needed(next_e, &elem_ty)) };
                    let mut body_stmts = vec![elem_decl];
                    body_stmts.extend(self.lower_stmt_as_vec(body));
                    stmts.push(IrStmt::LocalDecl { ty: JType::r#ref("java.util.Iterator"), name: it_name, init: Some(self.mk(IrExprKind::Call { receiver: Some(Box::new(lower_expr_clone(&lowered_iter))), target: "iterator()".into(), type_args: vec![], args: vec![], invocation: "virtual".into() }, JType::r#ref("java.util.Iterator"), iter.span())) });
                    stmts.push(IrStmt::While { cond: has_next, body: body_stmts });
                    IrStmt::Block(stmts)
                }
            }
            Stmt::SwitchStmt { selector, form, arms, .. } => IrStmt::SwitchStmt {
                selector: self.lower_expr(selector),
                form: form.clone(),
                arms: self.lower_arms(arms),
            },
            Stmt::Return(e, _) => IrStmt::Return(e.as_ref().map(|x| self.lower_expr(x))),
            Stmt::Throw(e, _) => IrStmt::Throw(self.lower_expr(e)),
            Stmt::Try { body, resources, catches, finally, .. } => {
                // multi-catch expansion: one catch arm per type, same body
                let mut new_catches: Vec<(Vec<JType>, String, Vec<IrStmt>)> = Vec::new();
                for (tys, pname, cbody) in catches {
                    let lowered = self.lower_stmts(cbody);
                    for t in tys {
                        new_catches.push((vec![self.resolve(t)], pname.clone(), lowered.clone()));
                    }
                }
                // try-with-resources: close() calls prepended to finally
                let mut new_finally: Vec<IrStmt> = Vec::new();
                for (rty, rname, _init) in resources {
                    let _ = rty;
                    let close_call = IrExpr { kind: IrExprKind::Call { receiver: Some(Box::new(self.mk(IrExprKind::Local(rname.clone()), JType::Error, s.span()))), target: "close()".into(), type_args: vec![], args: vec![], invocation: "virtual".into() }, ty: JType::Void, span: s.span() };
                    new_finally.push(IrStmt::ExprStmt(close_call));
                }
                if let Some(fin) = finally { new_finally.extend(self.lower_stmts(fin)); }
                IrStmt::Try {
                    body: self.lower_stmts(body),
                    resources: resources.iter().map(|(t, n, i)| (self.resolve(t), n.clone(), self.lower_expr(i))).collect(),
                    catches: new_catches,
                    finally: if new_finally.is_empty() { None } else { Some(new_finally) },
                }
            }
            Stmt::Break(label, _) => IrStmt::Break(label.clone().unwrap_or_default()),
            Stmt::Continue(label, _) => IrStmt::Continue(label.clone().unwrap_or_default()),
            Stmt::Yield(e, _) => IrStmt::Yield(self.lower_expr(e)),
            Stmt::Labeled { label, stmt, .. } => IrStmt::Labeled(label.clone(), self.lower_stmt_as_vec(stmt)),
            Stmt::Synchronized { expr, body, .. } => IrStmt::Synchronized { expr: self.lower_expr(expr), body: self.lower_stmts(body) },
            Stmt::Empty(_) => IrStmt::Block(vec![]),
            Stmt::Error(_) => IrStmt::Block(vec![]),
        }
    }
    fn fresh(&mut self) -> u32 { self.counter += 1; self.counter }
    fn mk(&self, kind: IrExprKind, ty: JType, span: Span) -> IrExpr { IrExpr { kind, ty, span } }
    fn cast_if_needed(&self, e: IrExpr, ty: &JType) -> IrExpr {
        if &e.ty == ty || e.ty == JType::Error { e } else { let sp = e.span; IrExpr { kind: IrExprKind::Cast { ty: ty.clone(), expr: Box::new(e) }, ty: ty.clone(), span: sp } }
    }
    fn lower_arms(&mut self, arms: &[SwitchArm]) -> Vec<IrSwitchArm> {
        arms.iter().map(|a| {
            let labels = a.labels.iter().map(|l| match l {
                SwitchLabel::Const(e) => IrSwitchLabel::Const(self.lower_expr(e)),
                SwitchLabel::EnumName(n, sp) => {
                    // resolve enum type from selector context: stored as Error-typed placeholder resolved by translator via prog? use selector ty captured by caller unavailable here; use name-only ref resolved in lower_switch_expr prologue via thread of current selector type in self
                    IrSwitchLabel::EnumConst { enum_ty: self.cur_selector_ty.clone().unwrap_or(JType::Error), name: n.clone() }
                }
                SwitchLabel::Default(_) => IrSwitchLabel::Default,
                SwitchLabel::Pattern { span, .. } => IrSwitchLabel::Const(self.mk(IrExprKind::Unsupported { feature: "pattern-label".into() }, JType::Error, *span)),
            }).collect();
            let body = match &a.body {
                SwitchBody::Colon(stmts) => IrSwitchBody::Colon(self.lower_stmts(stmts)),
                SwitchBody::ArrowExpr(e) => IrSwitchBody::Expr(self.lower_expr(e)),
                SwitchBody::ArrowBlock(stmts) => IrSwitchBody::Block(self.lower_stmts(stmts)),
                SwitchBody::ArrowThrow(e) => IrSwitchBody::Throw(self.lower_expr(e)),
            };
            IrSwitchArm { labels, body }
        }).collect()
    }
    fn lower_expr(&mut self, e: &Expr) -> IrExpr {
        let ty = self.ty_of(e);
        let sp = e.span();
        let kind = match e {
            Expr::Lit(l, _) => IrExprKind::Lit(l.clone()),
            Expr::Name(parts, _) => {
                if parts.len() == 1 {
                    // local/field/enum const resolved later by translator via prog; keep Local marker with name
                    IrExprKind::Local(parts[0].clone())
                } else {
                    // qualified: field access chain on Name
                    let mut cur = self.mk(IrExprKind::Local(parts[0].clone()), JType::Error, sp);
                    for p in &parts[1..] {
                        cur = self.mk(IrExprKind::FieldAccess { target: Box::new(cur), name: p.clone(), owner: String::new() }, JType::Error, sp);
                    }
                    return cur;
                }
            }
            Expr::This(_) => IrExprKind::This,
            Expr::Super(_, _) => IrExprKind::SuperThis,
            Expr::FieldAccess { target, name, .. } => {
                let t = self.lower_expr(target);
                IrExprKind::FieldAccess { target: Box::new(t), name: name.clone(), owner: String::new() }
            }
            Expr::ArrayAccess { target, index, .. } => IrExprKind::ArrayAccess { target: Box::new(self.lower_expr(target)), index: Box::new(self.lower_expr(index)) },
            Expr::ArrayCreate { ty: aty, dims, init, .. } => {
                let rty = if *aty == JType::Null { ty.clone() } else { self.resolve(aty) };
                IrExprKind::ArrayCreate { ty: rty, dims: dims.iter().map(|d| d.as_ref().map(|x| self.lower_expr(x))).collect(), init: init.as_ref().map(|items| items.iter().map(|i| self.lower_expr(i)).collect()) }
            }
            Expr::Cast { ty: cty, expr, .. } => IrExprKind::Cast { ty: self.resolve(cty), expr: Box::new(self.lower_expr(expr)) },
            Expr::Instanceof { expr, ty: ity, pattern_var, .. } => IrExprKind::Instanceof { expr: Box::new(self.lower_expr(expr)), ty: self.resolve(ity), pattern_var: pattern_var.clone() },
            Expr::Binary { op, left, right, .. } => {
                // string concat desugar when either side is String
                let lt = self.ty_of(left); let rt = self.ty_of(right);
                if op == "+" && (lt == JType::r#ref("java.lang.String") || rt == JType::r#ref("java.lang.String")) {
                    let mut acc = self.mk(IrExprKind::NewInstance { ty: JType::r#ref("java.lang.StringBuilder"), args: vec![], ctor_target: "java.lang.StringBuilder#<init>()".into() }, JType::r#ref("java.lang.StringBuilder"), sp);
                    for operand in [left, right] {
                        let ot = self.ty_of(operand);
                        let mut oe = self.lower_expr(operand);
                        // Wrap unless the operand is a string literal: ty_of can be
                        // wrong for span-collided nodes, and valueOf(String) is the
                        // identity, so wrapping other String-typed operands is safe.
                        let is_str_lit = matches!(&**operand, Expr::Lit(Lit::Str(_), _));
                        if ot != JType::r#ref("java.lang.String") || !is_str_lit {
                            // String.valueOf(operand)
                            oe = self.mk(IrExprKind::Call { receiver: None, target: "java.lang.String#valueOf(java.lang.Object)".into(), type_args: vec![], args: vec![oe], invocation: "static".into() }, JType::r#ref("java.lang.String"), sp);
                        }
                        acc = self.mk(IrExprKind::Call { receiver: Some(Box::new(acc)), target: "append(java.lang.String)".into(), type_args: vec![], args: vec![oe], invocation: "virtual".into() }, JType::r#ref("java.lang.StringBuilder"), sp);
                    }
                    let call_tostring = self.mk(IrExprKind::Call { receiver: Some(Box::new(acc)), target: "toString()".into(), type_args: vec![], args: vec![], invocation: "virtual".into() }, JType::r#ref("java.lang.String"), sp);
                    return IrExpr { kind: IrExprKind::Call { receiver: Some(Box::new(call_tostring)), target: "toString()".into(), type_args: vec![], args: vec![], invocation: "virtual".into() }, ty: JType::r#ref("java.lang.String"), span: sp };
                }
                IrExprKind::Binary { op: op.clone(), left: Box::new(self.lower_expr(left)), right: Box::new(self.lower_expr(right)) }
            }
            Expr::Unary { op, expr, prefix, .. } => IrExprKind::Unary { op: op.clone(), expr: Box::new(self.lower_expr(expr)), prefix: *prefix },
            Expr::Ternary { cond, a, b, .. } => IrExprKind::Ternary { cond: Box::new(self.lower_expr(cond)), a: Box::new(self.lower_expr(a)), b: Box::new(self.lower_expr(b)) },
            Expr::Assign { place, value, .. } => IrExprKind::Assign { place: Box::new(self.lower_expr(place)), value: Box::new(self.lower_expr(value)) },
            Expr::CompoundAssign { op, place, value, .. } => IrExprKind::CompoundAssign { op: op.clone(), place: Box::new(self.lower_expr(place)), value: Box::new(self.lower_expr(value)) },
            Expr::IncDec { op, expr, prefix, .. } => IrExprKind::IncDec { op: op.clone(), expr: Box::new(self.lower_expr(expr)), prefix: *prefix },
            Expr::ClassLit(ty, _) => IrExprKind::ClassLit(self.resolve(ty)),
            Expr::New { ty: nty, args, anon, .. } => {
                if anon.is_some() {
                    IrExprKind::Unsupported { feature: "anonymous-class".into() }
                } else {
                    let rt = self.resolve(nty);
                    let arg_tys: Vec<String> = args.iter().map(|a| self.ty_of(a).erasure().type_name()).collect();
                    IrExprKind::NewInstance { ty: rt, args: args.iter().map(|a| self.lower_expr(a)).collect(), ctor_target: format!("{}#<init>({})", self.resolve(nty).erasure().type_name(), arg_tys.join(",")) }
                }
            }
            Expr::AnonymousClassNew { .. } => IrExprKind::Unsupported { feature: "anonymous-class".into() },
            Expr::InnerNew { .. } => IrExprKind::Unsupported { feature: "inner-class".into() },
            Expr::Call { receiver, name, type_args, args, .. } => {
                let target = self.prog.call_targets.get(&(sp.file, sp.start, sp.end)).cloned().unwrap_or_else(|| format!("#{name}"));
                let invocation = if matches!(receiver, Some(r) if matches!(**r, Expr::Super(_, _))) { "super".into() }
                    else if self.prog.call_targets.get(&(sp.file, sp.start, sp.end)).map(|t| t.starts_with('#')).unwrap_or(false) && receiver.is_none() { "static".into() }
                    else if receiver.is_none() { "static".into() } else { "virtual".into() };
                IrExprKind::Call {
                    receiver: receiver.as_ref().map(|r| Box::new(self.lower_expr(r))),
                    target, type_args: type_args.iter().map(|t| self.resolve(t)).collect(),
                    args: args.iter().map(|a| self.lower_expr(a)).collect(), invocation,
                }
            }
            Expr::SwitchExpr { selector, arms, .. } => {
                let sty = self.ty_of(selector);
                let prev = self.cur_selector_ty.take();
                self.cur_selector_ty = Some(sty);
                let lowered_arms = self.lower_arms(arms);
                self.cur_selector_ty = prev;
                IrExprKind::SwitchExpr { selector: Box::new(self.lower_expr(selector)), arms: lowered_arms }
            }
            Expr::LambdaUnsupported { .. } => IrExprKind::Unsupported { feature: "lambda".into() },
            Expr::Error(_) => IrExprKind::Unsupported { feature: "parse-error".into() },
        };
        IrExpr { kind, ty, span: sp }
    }
}

fn lower_expr_clone(e: &IrExpr) -> IrExpr { e.clone() }

impl IrStmt {
    fn local_name(&self) -> Option<String> {
        match self { IrStmt::LocalDecl { name, .. } => Some(name.clone()), _ => None }
    }
}

fn resolve_in(prog: &ResolvedProgram, ty: &JType, pkg: &str, type_params: &[String], method_type_params: &[String]) -> JType {
    let mut tps: Vec<String> = type_params.to_vec();
    tps.extend(method_type_params.iter().cloned());
    match ty {
        JType::Primitive(_) | JType::Void | JType::Null | JType::Error => ty.clone(),
        JType::Ref { qualified, args } => {
            if tps.iter().any(|t| t == qualified) { return JType::TypeVar(qualified.clone()); }
            let q = prog.resolve_simple(qualified, pkg, &[], &[]).unwrap_or_else(|| {
                // fallback: unique simple-name match in program+catalog (imports not tracked per-file in IR)
                let simple = qualified.rsplit('.').next().unwrap_or(qualified);
                prog.types.keys().find(|k| k.rsplit('.').next().map(|s| s == simple).unwrap_or(false)).cloned().unwrap_or_else(|| qualified.clone())
            });
            JType::Ref { qualified: q, args: args.iter().map(|a| resolve_in(prog, a, pkg, type_params, method_type_params)).collect() }
        }
        JType::Array(e) => JType::Array(Box::new(resolve_in(prog, e, pkg, type_params, method_type_params))),
        JType::Wildcard { upper, bound } => JType::Wildcard { upper: *upper, bound: Box::new(resolve_in(prog, bound, pkg, type_params, method_type_params)) },
        JType::Intersection(v) => JType::Intersection(v.iter().map(|t| resolve_in(prog, t, pkg, type_params, method_type_params)).collect()),
        JType::TypeVar(n) => if tps.iter().any(|t| t == n) { JType::TypeVar(n.clone()) } else { ty.clone() },
    }
}

pub fn lower(units: &[CompilationUnit], prog: &ResolvedProgram) -> LowerOutcome {
    let mut diagnostics = Vec::new();
    let mut modules: Vec<IrModule> = Vec::new();
    let mut type_counter: u32 = 0;
    let mut module_index: HashMap<String, usize> = HashMap::new();
    for unit in units {
        let pkg = unit.package.clone().unwrap_or_default();
        let idx = match module_index.get(&pkg) {
            Some(i) => *i,
            None => { modules.push(IrModule { package: pkg.clone(), source_files: vec![], types: vec![], complete: true }); module_index.insert(pkg.clone(), modules.len() - 1); modules.len() - 1 }
        };
        fn lower_type(lowerer: &mut Lowerer, td: &TypeDecl, pkg: &str, outer: Option<&str>, counter: &mut u32, out: &mut Vec<IrTypeDecl>, diags: &mut Vec<Diagnostic>) {
            let qualified = match outer { Some(o) => format!("{o}.${}", td.name), None => if pkg.is_empty() { td.name.clone() } else { format!("{pkg}.{}", td.name) } };
            type_counter_inc(counter);
            let type_id = *counter;
            let kind = match td.kind { TypeKind::Class => "class", TypeKind::Interface => "interface", TypeKind::Enum => "enum", TypeKind::Record => "record", TypeKind::AnnotationType => "annotation" }.to_string();
            let prev_tps = lowerer.type_params.clone();
            lowerer.type_params = td.type_params.iter().map(|t| t.name.clone()).collect();
            let mut fields = Vec::new();
            let mut methods = Vec::new();
            let mut initializers = Vec::new();
            for m in &td.members {
                match m {
                    Member::Field { ty, name, init, mods, span } => {
                        let rty = lowerer.resolve(ty);
                        fields.push(IrField { name: name.clone(), ty: rty.clone(), erasure: erasure_str(&rty), slot_ref: slot_ref(&rty), mods: mods.clone(), init: init.as_ref().map(|i| lowerer.lower_expr(i)), span: *span });
                    }
                    Member::Method { ret, name, type_params, params, body, throws, mods, span, .. } => {
                        lowerer.method_type_params = type_params.iter().map(|t| t.name.clone()).collect();
                        let rret = lowerer.resolve(ret);
                        let rparams: Vec<IrParam> = params.iter().map(|(t, n, v)| IrParam { name: n.clone(), ty: lowerer.resolve(t), varargs: *v }).collect();
                        let sig = format!("{}#{}({})", qualified, name, rparams.iter().map(|p| p.ty.erasure().type_name()).collect::<Vec<_>>().join(","));
                        let dispatch = if mods.iter().any(|x| x == "static") { "static".into() } else if td.kind == TypeKind::Interface || !mods.iter().any(|x| x == "final") { "virtual".into() } else { "static".into() };
                        let ibody = body.as_ref().map(|b| lowerer.lower_stmts(b)).unwrap_or_default();
                        methods.push(IrMethod {
                            signature: sig.clone(), kind: "method".into(), name: name.clone(),
                            type_params: type_params.iter().map(|t| IrTypeParam { name: t.name.clone(), bounds: t.bounds.iter().map(|b| lowerer.resolve(b)).collect() }).collect(),
                            params: rparams.clone(), ret: rret.clone(),
                            erasure_params: rparams.iter().map(|p| erasure_str(&p.ty)).collect(),
                            erasure_ret: erasure_str(&rret),
                            throws: throws.iter().map(|t| lowerer.resolve(t)).collect(),
                            mods: mods.clone(), dispatch, overrides: None, bridge: false,
                            explicit_ctor_call: None, body: ibody, span: *span,
                        });
                        lowerer.method_type_params = Vec::new();
                    }
                    Member::Ctor { params, body, mods, span } => {
                        let rparams: Vec<IrParam> = params.iter().map(|(t, n, v)| IrParam { name: n.clone(), ty: lowerer.resolve(t), varargs: *v }).collect();
                        let sig = format!("{}#<init>({})", qualified, rparams.iter().map(|p| p.ty.erasure().type_name()).collect::<Vec<_>>().join(","));
                        // explicit this(...)/super(...) as first statement
                        let mut explicit = None;
                        let mut rest_start = 0usize;
                        if let Some(Stmt::ExprStmt(e)) = body.get(0) {
                            if lowerer.is_explicit_ctor_call(e) { explicit = Some(Box::new(lowerer.lower_expr(e))); rest_start = 1; }
                        }
                        methods.push(IrMethod {
                            signature: sig, kind: "ctor".into(), name: "<init>".into(), type_params: vec![],
                            params: rparams.clone(), ret: JType::Void,
                            erasure_params: rparams.iter().map(|p| erasure_str(&p.ty)).collect(), erasure_ret: "void".into(),
                            throws: vec![], mods: mods.clone(), dispatch: "static".into(), overrides: None, bridge: false,
                            explicit_ctor_call: explicit,
                            body: lowerer.lower_stmts(&body[rest_start..]), span: *span,
                        });
                    }
                    Member::InitBlock { is_static, body, .. } => {
                        initializers.push(IrInit { is_static: *is_static, body: lowerer.lower_stmts(body) });
                    }
                    Member::Nested(n) => {
                        lower_type(lowerer, n, pkg, Some(&qualified), counter, out, diags);
                    }
                }
            }
            // bridge methods: subclass overrides whose erased params differ from a supertype method's erased params
            // (computed conservatively: same name, subclass method present, supertype method erased signature differs)
            let bridges = compute_bridges(lowerer.prog, &qualified, &methods);
            methods.extend(bridges);
            out.push(IrTypeDecl {
                qualified: qualified.clone(), kind, type_id, mods: td.modifiers.clone(),
                annotations: td.annotations.iter().map(|a| a.name.clone()).collect(),
                type_params: td.type_params.iter().map(|t| IrTypeParam { name: t.name.clone(), bounds: t.bounds.iter().map(|b| lowerer.resolve(b)).collect() }).collect(),
                fields, methods, initializers,
                enum_consts: td.enum_consts.iter().map(|c| IrEnumConst { name: c.name.clone(), args: c.args.iter().map(|a| lowerer.lower_expr(a)).collect(), has_body: c.body.is_some() }).collect(),
                permits: td.permits.iter().map(|p| lowerer.resolve(p)).collect(),
                extends: td.extends.as_ref().map(|e| lowerer.resolve(e)),
                implements: td.implements.iter().map(|t| lowerer.resolve(t)).collect(),
                outer: outer.map(|o| o.to_string()), is_static_nested: outer.is_some() && td.modifiers.iter().any(|m| m == "static"),
                span: td.span,
            });
            lowerer.type_params = prev_tps;
        }
        let mut lowerer = Lowerer { prog, pkg: pkg.clone(), type_params: vec![], method_type_params: vec![], counter: 0, cur_selector_ty: None };
        let mut types = Vec::new();
        for td in &unit.types { lower_type(&mut lowerer, td, &pkg, None, &mut type_counter, &mut types, &mut diagnostics); }
        modules[idx].types.extend(types);
        modules[idx].source_files.push(format!("file{}", unit.file_id));
        if unit.module.is_some() { modules[idx].complete = false; }
        // a module containing record/annotation types is incomplete (semantic preemption)
        for td in &unit.types {
            if td.kind == TypeKind::Record || td.kind == TypeKind::AnnotationType { modules[idx].complete = false; }
        }
    }
    LowerOutcome { document: IrDocument { schema_version: IR_SCHEMA_VERSION, modules }, diagnostics }
}
fn type_counter_inc(c: &mut u32) { *c += 1; }

fn compute_bridges(prog: &ResolvedProgram, qualified: &str, own_methods: &[IrMethod]) -> Vec<IrMethod> {
    // Conservative bridge generation: for each supertype method with same name
    // as an own method but different erased param list, emit a bridge delegating
    // via a cast call. Body is synthesized by translator from signature info.
    let mut out = Vec::new();
    let info = match prog.types.get(qualified) { Some(i) => i.clone(), None => return out };
    let supers: Vec<String> = {
        let mut v = Vec::new();
        if let Some(JType::Ref { qualified: s, .. }) = &info.extends { v.push(s.clone()); }
        for it in &info.implements { if let JType::Ref { qualified: q, .. } = it { v.push(q.clone()); } }
        v
    };
    for sup in supers {
        for sm in prog.all_methods_of(prog, &JType::r#ref(&sup)) {
            if sm.is_ctor { continue; }
            let s_erased: Vec<String> = sm.params.iter().map(|p| p.erasure().type_name()).collect();
            if let Some(own) = own_methods.iter().find(|m| m.name == sm.name) {
                if own.erasure_params != s_erased {
                    let sig = format!("{}#{}({})", qualified, sm.name, s_erased.join(","));
                    out.push(IrMethod {
                        signature: sig, kind: "method".into(), name: sm.name.clone(), type_params: vec![],
                        params: sm.params.iter().enumerate().map(|(i, p)| IrParam { name: format!("a{i}"), ty: p.clone(), varargs: false }).collect(),
                        ret: sm.ret.clone(), erasure_params: s_erased.clone(), erasure_ret: sm.ret.erasure().type_name(),
                        throws: vec![], mods: vec![], dispatch: "virtual".into(), overrides: Some(own.signature.clone()), bridge: true,
                        explicit_ctor_call: None, body: vec![], span: own.span,
                    });
                }
            }
        }
    }
    out
}

impl<'a> Lowerer<'a> {
    fn is_explicit_ctor_call(&self, e: &Expr) -> bool {
        matches!(e, Expr::Call { receiver: Some(r), name, .. } if name == "<init>" && matches!(**r, Expr::This(_) | Expr::Super(_, _)))
            || matches!(e, Expr::Call { receiver: None, name, .. } if name == "<init>")
    }
}
// cur_selector_ty field added via extension struct trick: stored on Lowerer through a thread-local is fragile;
// instead Lowerer carries it as a field declared inline below by macro-free approach:
