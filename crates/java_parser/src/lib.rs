//! Java lexer + recursive-descent parser producing a source-faithful AST.
//! OD-01 outcome: custom parser ( Gate 1 spike; see spikes/od01 results in
//! the v1 completion package). Error recovery: sync to ';' or '}'.

use jtr_model::{Diagnostic, JType, Span, MAX_DEPTH, MAX_DIAGS_PER_FILE, MAX_FILE_BYTES, MAX_NODES_PER_FILE};

pub type NodeKey = (u32, u32, u32); // (file, span.start, span.end)

#[derive(Clone, Debug)]
pub struct TypeParam { pub name: String, pub bounds: Vec<JType>, pub span: Span }
#[derive(Clone, Debug)]
pub struct Annotation { pub name: String, pub span: Span }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeKind { Class, Interface, Enum, Record, AnnotationType }

#[derive(Clone, Debug)]
pub struct EnumConst { pub name: String, pub args: Vec<Expr>, pub body: Option<Vec<Member>>, pub span: Span }

#[derive(Clone, Debug)]
pub struct TypeDecl {
    pub kind: TypeKind,
    pub name: String,
    pub span: Span,
    pub modifiers: Vec<String>,
    pub annotations: Vec<Annotation>,
    pub type_params: Vec<TypeParam>,
    pub extends: Option<JType>,
    pub implements: Vec<JType>,
    pub permits: Vec<JType>,
    pub members: Vec<Member>,
    pub enum_consts: Vec<EnumConst>,
}

#[derive(Clone, Debug)]
pub enum Member {
    Field { ty: JType, name: String, init: Option<Expr>, mods: Vec<String>, span: Span },
    Method { ret: JType, name: String, type_params: Vec<TypeParam>, params: Vec<(JType, String, bool)>, body: Option<Vec<Stmt>>, throws: Vec<JType>, mods: Vec<String>, anns: Vec<Annotation>, span: Span },
    Ctor { params: Vec<(JType, String, bool)>, body: Vec<Stmt>, mods: Vec<String>, span: Span },
    InitBlock { is_static: bool, body: Vec<Stmt>, span: Span },
    Nested(Box<TypeDecl>),
}

#[derive(Clone, Debug)]
pub enum Lit {
    Int(String), Long(String), Float(String), Double(String),
    Bool(bool), Char(u16, String), Str(String), Null,
}

#[derive(Clone, Debug)]
pub enum Expr {
    Lit(Lit, Span),
    Name(Vec<String>, Span),          // qualified or simple name
    This(Span),
    Super(Option<String>, Span),     // optional type name
    Call { receiver: Option<Box<Expr>>, name: String, type_args: Vec<JType>, args: Vec<Expr>, span: Span },
    New { ty: JType, args: Vec<Expr>, anon: Option<Vec<Member>>, span: Span },
    AnonymousClassNew { ty: JType, args: Vec<Expr>, body: Vec<Member>, span: Span },
    InnerNew { enclosing: Box<Expr>, ty: JType, args: Vec<Expr>, span: Span },
    FieldAccess { target: Box<Expr>, name: String, span: Span },
    ArrayAccess { target: Box<Expr>, index: Box<Expr>, span: Span },
    ArrayCreate { ty: JType, dims: Vec<Option<Expr>>, init: Option<Vec<Expr>>, span: Span },
    Cast { ty: JType, expr: Box<Expr>, span: Span },
    Instanceof { expr: Box<Expr>, ty: JType, pattern_var: Option<String>, span: Span },
    Binary { op: String, left: Box<Expr>, right: Box<Expr>, span: Span },
    Unary { op: String, expr: Box<Expr>, prefix: bool, span: Span },
    Ternary { cond: Box<Expr>, a: Box<Expr>, b: Box<Expr>, span: Span },
    Assign { place: Box<Expr>, value: Box<Expr>, span: Span },
    CompoundAssign { op: String, place: Box<Expr>, value: Box<Expr>, span: Span },
    IncDec { op: String, expr: Box<Expr>, prefix: bool, span: Span },
    ClassLit(JType, Span),
    SwitchExpr { selector: Box<Expr>, arms: Vec<SwitchArm>, span: Span },
    LambdaUnsupported { span: Span },
    Error(Span),
}
impl Expr { pub fn span(&self) -> Span {
    match self {
        Expr::Lit(_, s) | Expr::Name(_, s) | Expr::This(s) | Expr::Super(_, s) => *s,
        Expr::Call { span, .. } | Expr::New { span, .. } | Expr::AnonymousClassNew { span, .. }
        | Expr::InnerNew { span, .. } | Expr::FieldAccess { span, .. } | Expr::ArrayAccess { span, .. }
        | Expr::ArrayCreate { span, .. } | Expr::Cast { span, .. } | Expr::Instanceof { span, .. }
        | Expr::Binary { span, .. } | Expr::Unary { span, .. } | Expr::Ternary { span, .. }
        | Expr::Assign { span, .. } | Expr::CompoundAssign { span, .. } | Expr::IncDec { span, .. }
        | Expr::ClassLit(_, span) | Expr::SwitchExpr { span, .. } | Expr::LambdaUnsupported { span }
        | Expr::Error(span) => *span,
    }
}}

#[derive(Clone, Debug)]
pub enum SwitchLabel {
    Const(Expr),
    EnumName(String, Span),
    Default(Span),
    Pattern { span: Span, guard: Option<Box<Expr>> },
}
#[derive(Clone, Debug)]
pub enum SwitchBody {
    Colon(Vec<Stmt>),
    ArrowExpr(Expr),
    ArrowBlock(Vec<Stmt>),
    ArrowThrow(Expr),
}
#[derive(Clone, Debug)]
pub struct SwitchArm { pub labels: Vec<SwitchLabel>, pub body: SwitchBody, pub span: Span }

#[derive(Clone, Debug)]
pub enum Stmt {
    Block(Vec<Stmt>, Span),
    LocalDecl { ty: JType, name: String, init: Option<Expr>, span: Span },
    ExprStmt(Expr),
    If { cond: Expr, then: Box<Stmt>, els: Option<Box<Stmt>>, span: Span },
    While { cond: Expr, body: Box<Stmt>, span: Span },
    DoWhile { body: Box<Stmt>, cond: Expr, span: Span },
    For { init: Option<Box<Stmt>>, cond: Option<Expr>, update: Vec<Expr>, body: Box<Stmt>, span: Span },
    ForEach { ty: JType, name: String, iter: Expr, body: Box<Stmt>, span: Span },
    SwitchStmt { selector: Expr, form: String, arms: Vec<SwitchArm>, span: Span },
    Return(Option<Expr>, Span),
    Throw(Expr, Span),
    Try { body: Vec<Stmt>, resources: Vec<(JType, String, Expr)>, catches: Vec<(Vec<JType>, String, Vec<Stmt>)>, finally: Option<Vec<Stmt>>, span: Span },
    Break(Option<String>, Span),
    Continue(Option<String>, Span),
    Yield(Expr, Span),
    Labeled { label: String, stmt: Box<Stmt>, span: Span },
    Synchronized { expr: Expr, body: Vec<Stmt>, span: Span },
    Empty(Span),
    Error(Span),
}
impl Stmt { pub fn span(&self) -> Span {
    match self {
        Stmt::Block(_, s) | Stmt::LocalDecl { span: s, .. } | Stmt::If { span: s, .. } | Stmt::While { span: s, .. }
        | Stmt::DoWhile { span: s, .. } | Stmt::For { span: s, .. } | Stmt::ForEach { span: s, .. }
        | Stmt::SwitchStmt { span: s, .. } | Stmt::Return(_, s) | Stmt::Throw(_, s) | Stmt::Try { span: s, .. }
        | Stmt::Break(_, s) | Stmt::Continue(_, s) | Stmt::Yield(_, s) | Stmt::Labeled { span: s, .. }
        | Stmt::Synchronized { span: s, .. } | Stmt::Empty(s) | Stmt::Error(s) => *s,
        Stmt::ExprStmt(e) => e.span(),
    }
}}

#[derive(Clone, Debug)]
pub struct ModuleDecl { pub name: String, pub directives: Vec<String>, pub span: Span }

#[derive(Clone, Debug)]
pub struct CompilationUnit {
    pub file_id: u32,
    pub package: Option<String>,
    pub imports: Vec<String>,
    pub types: Vec<TypeDecl>,
    pub module: Option<ModuleDecl>,
}

#[derive(Debug)]
pub struct ParseOutcome { pub ast: Option<CompilationUnit>, pub diagnostics: Vec<Diagnostic> }

// ---------- lexer ----------
#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Int(String), Long(String), FloatLit(String), DoubleLit(String),
    CharLit(u16, String), StrLit(String),
    Sym(String),
    Eof,
}
#[derive(Clone, Debug)]
struct Token { tok: Tok, span: Span }
impl Token {
    fn text(&self) -> String { match &self.tok { Tok::Ident(s) | Tok::Sym(s) => s.clone(), _ => String::new() } }
}

fn lex(file: u32, text: &str, diags: &mut Vec<Diagnostic>) -> Vec<Token> {
    let b = text.as_bytes();
    let mut toks = Vec::new();
    let mut i = 0usize; let mut line = 1u32; let mut line_start = 0usize;
    let span = |s: usize, e: usize, ln: u32, ls: usize| Span::new(file, s as u32, e as u32, ln, (s - ls + 1) as u32);
    while i < b.len() {
        let c = b[i] as char;
        if c == '\n' { line += 1; i += 1; line_start = i; continue; }
        if c.is_whitespace() { i += 1; continue; }
        if text[i..].starts_with("//") { while i < b.len() && b[i] != b'\n' { i += 1; } continue; }
        if text[i..].starts_with("/*") {
            let st = i; i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') { if b[i] == b'\n' { line += 1; line_start = i + 1; } i += 1; }
            if i + 1 >= b.len() { diags.push(Diagnostic::error("JTR-E0100", "unterminated comment", Some(span(st, i, line, line_start)))); break; }
            i += 2; continue;
        }
        let st = i; let ln = line; let ls = line_start;
        // text block
        if text[i..].starts_with("\"\"\"") {
            i += 3;
            let content_start = i;
            while i + 2 < b.len() && !text[i..].starts_with("\"\"\"") { if b[i] == b'\n' { line += 1; line_start = i + 1; } i += 1; }
            let raw = &text[content_start..i.min(text.len())];
            i = (i + 3).min(text.len());
            toks.push(Token { tok: Tok::StrLit(text_block_value(raw)), span: span(st, i, ln, ls) });
            continue;
        }
        if c == '"' {
            i += 1; let mut s = String::new();
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' { i += 1; if i >= b.len() { break; } push_escape(&mut s, text, &mut i); }
                else { let ch_len = text[i..].chars().next().map(|ch| ch.len_utf8()).unwrap_or(1); s.push_str(&text[i..i + ch_len]); i += ch_len; }
            }
            i += 1;
            toks.push(Token { tok: Tok::StrLit(s), span: span(st, i, ln, ls) });
            continue;
        }
        if c == '\'' {
            i += 1; let mut raw = String::new(); let mut val: u16 = 0;
            if i < b.len() && b[i] == b'\\' { i += 1; let v = read_escape_u16(text, &mut i); val = v.0; raw = v.1; }
            else if i < b.len() { let ch = text[i..].chars().next().unwrap_or('\0'); val = ch as u32 as u16; raw.push(ch); i += ch.len_utf8(); }
            if i < b.len() && b[i] == b'\'' { i += 1; }
            toks.push(Token { tok: Tok::CharLit(val, format!("'{raw}'")), span: span(st, i, ln, ls) });
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && i + 1 < b.len() && (b[i + 1] as char).is_ascii_digit()) {
            let mut s = String::new(); let mut is_float = false;
            if text[i..].starts_with("0x") || text[i..].starts_with("0X") || text[i..].starts_with("0b") || text[i..].starts_with("0B") {
                s.push_str(&text[i..i + 2]); i += 2;
                while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') { s.push(b[i] as char); i += 1; }
            } else {
                while i < b.len() && ((b[i] as char).is_ascii_digit() || b[i] == b'_') { s.push(b[i] as char); i += 1; }
                if i < b.len() && b[i] == b'.' && text[i..].starts_with("..") == false {
                    // could be member access on int literal? Java: 1.toString invalid; treat '.' followed by digit as float
                    if i + 1 < b.len() && (b[i + 1] as char).is_ascii_digit() { is_float = true; s.push('.'); i += 1; while i < b.len() && ((b[i] as char).is_ascii_digit() || b[i] == b'_') { s.push(b[i] as char); i += 1; } }
                }
                if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
                    is_float = true; s.push(b[i] as char); i += 1;
                    if i < b.len() && (b[i] == b'+' || b[i] == b'-') { s.push(b[i] as char); i += 1; }
                    while i < b.len() && (b[i] as char).is_ascii_digit() { s.push(b[i] as char); i += 1; }
                }
            }
            let mut suffix = '\0';
            if i < b.len() && matches!(b[i] as char, 'f' | 'F' | 'd' | 'D' | 'l' | 'L') { suffix = b[i] as char; i += 1; }
            let tok = match suffix {
                'l' | 'L' => Tok::Long(s),
                'f' | 'F' => Tok::FloatLit(s),
                'd' | 'D' => Tok::DoubleLit(s),
                _ if is_float => Tok::DoubleLit(s),
                _ => Tok::Int(s),
            };
            toks.push(Token { tok, span: span(st, i, ln, ls) });
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' || c == '$' || (i < b.len() && !text.is_char_boundary(i)) {
            let start = i;
            while i < b.len() { let ch = text[i..].chars().next().unwrap_or('\0'); if ch.is_alphanumeric() || ch == '_' || ch == '$' { i += ch.len_utf8(); } else { break; } }
            toks.push(Token { tok: Tok::Ident(text[start..i].to_string()), span: span(st, i, ln, ls) });
            continue;
        }
        // symbols, longest first
        let syms = [">>>", "->", "::", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "==", "!=", "<=", ">=", "&&", "||", "<<", ">>", "..."];
        let mut matched: Option<&str> = None;
        for s in syms { if text[i..].starts_with(s) { matched = Some(s); break; } }
        if let Some(s) = matched { i += s.len(); toks.push(Token { tok: Tok::Sym(s.to_string()), span: span(st, i, ln, ls) }); continue; }
        i += 1;
        toks.push(Token { tok: Tok::Sym(c.to_string()), span: span(st, i, ln, ls) });
    }
    toks.push(Token { tok: Tok::Eof, span: span(i, i, line, line_start) });
    toks
}

fn push_escape(s: &mut String, text: &str, i: &mut usize) {
    let (v, raw) = read_escape_u16(text, i);
    let _ = raw;
    if let Some(ch) = char::from_u32(v as u32) { s.push(ch); } else { s.push('\u{fffd}'); }
}
fn read_escape_u16(text: &str, i: &mut usize) -> (u16, String) {
    let b = text.as_bytes();
    if *i >= b.len() { return (0, String::new()); }
    let c = b[*i] as char; *i += 1;
    match c {
        'n' => (10, "\\n".into()), 't' => (9, "\\t".into()), 'r' => (13, "\\r".into()),
        'b' => (8, "\\b".into()), 'f' => (12, "\\f".into()),
        'u' => {
            let mut v: u32 = 0;
            for _ in 0..4 { if *i < b.len() { if let Some(d) = (b[*i] as char).to_digit(16) { v = v * 16 + d; } *i += 1; } }
            (v as u16, "\\u".into())
        }
        '0'..='7' => {
            let mut v = c.to_digit(8).unwrap_or(0);
            for _ in 0..2 { if *i < b.len() && (b[*i] as char).is_digit(8) && v <= 31 { v = v * 8 + (b[*i] as char).to_digit(8).unwrap(); *i += 1; } else { break; } }
            (v as u16, "\\".into())
        }
        other => (other as u16, other.to_string()),
    }
}

fn text_block_value(raw: &str) -> String {
    // Simplified Java text-block processing (adequate for subset corpus).
    let s = raw.strip_prefix('\n').unwrap_or(raw);
    let lines: Vec<&str> = s.lines().collect();
    let mut indent = usize::MAX;
    for l in &lines { if !l.trim().is_empty() { indent = indent.min(l.len() - l.trim_start().len()); } }
    if indent == usize::MAX { indent = 0; }
    let mut out = String::new();
    for l in &lines { out.push_str(l.get(indent.min(l.len())..).unwrap_or("").trim_end()); out.push('\n'); }
    out
}

// ---------- parser ----------
struct Parser { toks: Vec<Token>, pos: usize, file: u32, diags: Vec<Diagnostic>, depth: usize, nodes: usize }

const MODIFIERS: &[&str] = &["public", "private", "protected", "static", "final", "abstract", "synchronized", "volatile", "transient", "native", "strictfp", "default", "sealed", "non-sealed"];

impl Parser {
    fn cur(&self) -> &Token { &self.toks[self.pos.min(self.toks.len() - 1)] }
    fn peek(&self, n: usize) -> &Token { &self.toks[(self.pos + n).min(self.toks.len() - 1)] }
    fn at_eof(&self) -> bool { matches!(self.cur().tok, Tok::Eof) }
    fn text(&self) -> String { match &self.cur().tok { Tok::Ident(s) | Tok::Sym(s) => s.clone(), _ => String::new() } }
    fn text_at(&self, n: usize) -> String { match &self.peek(n).tok { Tok::Ident(s) | Tok::Sym(s) => s.clone(), _ => String::new() } }
    fn bump(&mut self) -> Token { let t = self.cur().clone(); if self.pos < self.toks.len() - 1 { self.pos += 1; } self.nodes += 1; t }
    fn eat(&mut self, s: &str) -> bool { if self.text() == s { self.bump(); true } else { false } }
    fn expect(&mut self, s: &str) -> bool {
        if self.eat(s) { true } else {
            self.diags.push(Diagnostic::error("JTR-E0100", format!("expected '{s}' found '{}'", self.text()), Some(self.cur().span)));
            self.sync(); false
        }
    }
    fn ident(&mut self) -> Option<(String, Span)> {
        if let Tok::Ident(s) = &self.cur().tok { let s = s.clone(); let sp = self.cur().span; self.bump(); Some((s, sp)) } else { None }
    }
    fn err(&mut self, msg: &str) {
        if self.diags.len() < MAX_DIAGS_PER_FILE {
            self.diags.push(Diagnostic::error("JTR-E0100", msg.to_string(), Some(self.cur().span)));
        }
        self.sync();
    }
    fn sync(&mut self) {
        let mut depth = 0i32;
        while !self.at_eof() {
            match self.text().as_str() {
                ";" if depth == 0 => { self.bump(); break; }
                "{" => { depth += 1; self.bump(); }
                "}" => { if depth == 0 { break; } depth -= 1; self.bump(); if depth == 0 { break; } }
                _ => { self.bump(); }
            }
        }
    }

    fn annotations(&mut self) -> Vec<Annotation> {
        let mut out = Vec::new();
        while self.text() == "@" {
            let sp = self.cur().span; self.bump();
            let mut name = String::new();
            if let Some((n, _)) = self.ident() { name = n; while self.eat(".") { if let Some((n2, _)) = self.ident() { name.push('.'); name.push_str(&n2); } } }
            if self.text() == "(" { self.skip_balanced("(", ")"); }
            out.push(Annotation { name, span: sp });
        }
        out
    }
    fn skip_balanced(&mut self, open: &str, close: &str) {
        if !self.eat(open) { return; }
        let mut depth = 1;
        while !self.at_eof() && depth > 0 {
            if self.text() == open { depth += 1; }
            if self.text() == close { depth -= 1; if depth == 0 { self.bump(); break; } }
            self.bump();
        }
    }
    fn modifiers(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        while MODIFIERS.contains(&self.text().as_str()) { out.push(self.bump().text()); }
        out
    }

    fn parse_type(&mut self) -> JType {
        let _anns = self.annotations();
        if self.eat("void") { return JType::Void; }
        if self.eat("?") {
            if self.eat("extends") { let b = self.parse_type(); return JType::Wildcard { upper: true, bound: Box::new(b) }; }
            if self.eat("super") { let b = self.parse_type(); return JType::Wildcard { upper: false, bound: Box::new(b) }; }
            return JType::Wildcard { upper: true, bound: Box::new(JType::r#ref("java.lang.Object")) };
        }
        // var handled as name type "var" (semantic resolves)
        let mut name = String::new();
        match self.ident() {
            Some((n, _)) => name = n,
            None => { self.err("type expected"); return JType::Error; }
        }
        while self.text() == "." && matches!(self.peek(1).tok, Tok::Ident(_)) {
            self.bump(); let (n, _) = self.ident().unwrap(); name.push('.'); name.push_str(&n);
        }
        let mut args = Vec::new();
        if self.eat("<") {
            if !self.eat(">") {
                // explicit type arguments (diamond <> handled by the eat(">") above)
                loop {
                    if self.eat("?") {
                        if self.eat("extends") { let b = self.parse_type_bounds(); args.push(JType::Wildcard { upper: true, bound: Box::new(b) }); }
                        else if self.eat("super") { let b = self.parse_type_bounds(); args.push(JType::Wildcard { upper: false, bound: Box::new(b) }); }
                        else { args.push(JType::Wildcard { upper: true, bound: Box::new(JType::r#ref("java.lang.Object")) }); }
                    } else {
                        args.push(self.parse_type_bounds());
                    }
                    if self.eat(",") { continue; }
                    break;
                }
                self.expect(">");
            }
        }
        let mut ty = if args.is_empty() && matches!(name.as_str(), "boolean" | "byte" | "short" | "int" | "long" | "char" | "float" | "double") {
            JType::Primitive(name)
        } else {
            JType::Ref { qualified: name, args }
        };
        while self.eat("[") { self.expect("]"); ty = JType::Array(Box::new(ty)); }
        if self.eat("...") { ty = JType::Array(Box::new(ty)); }
        ty
    }
    fn parse_type_base(&mut self) -> JType {
        // type name + type args only (no []/... suffix) — used by array creation
        let _anns = self.annotations();
        if self.eat("void") { return JType::Void; }
        let mut name = String::new();
        match self.ident() { Some((n, _)) => name = n, None => { self.err("type expected"); return JType::Error; } }
        while self.text() == "." && matches!(self.peek(1).tok, Tok::Ident(_)) {
            self.bump(); let (n, _) = self.ident().unwrap(); name.push('.'); name.push_str(&n);
        }
        let mut args = Vec::new();
        if self.eat("<") {
            if !self.eat(">") {
                loop {
                    if self.eat("?") {
                        if self.eat("extends") { let b = self.parse_type_bounds(); args.push(JType::Wildcard { upper: true, bound: Box::new(b) }); }
                        else if self.eat("super") { let b = self.parse_type_bounds(); args.push(JType::Wildcard { upper: false, bound: Box::new(b) }); }
                        else { args.push(JType::Wildcard { upper: true, bound: Box::new(JType::r#ref("java.lang.Object")) }); }
                    } else { args.push(self.parse_type_bounds()); }
                    if self.eat(",") { continue; }
                    break;
                }
                self.expect(">");
            }
        }
        if args.is_empty() && matches!(name.as_str(), "boolean" | "byte" | "short" | "int" | "long" | "char" | "float" | "double") {
            JType::Primitive(name)
        } else { JType::Ref { qualified: name, args } }
    }
    fn parse_type_bounds(&mut self) -> JType {
        let first = self.parse_type_no_array_suffix();
        if self.text() == "&" {
            let mut v = vec![first];
            while self.eat("&") { v.push(self.parse_type_no_array_suffix()); }
            return JType::Intersection(v);
        }
        first
    }
    fn parse_type_no_array_suffix(&mut self) -> JType {
        // parse_type() already consumes arrays; for bounds this is acceptable at sketch level
        self.parse_type()
    }
    fn type_params(&mut self) -> Vec<TypeParam> {
        let mut out = Vec::new();
        if !self.eat("<") { return out; }
        loop {
            let sp = self.cur().span;
            let (name, _) = self.ident().unwrap_or_else(|| { self.err("type parameter expected"); ("T".into(), sp) });
            let mut bounds = Vec::new();
            if self.eat("extends") { bounds.push(self.parse_type_bounds()); while self.eat("&") { bounds.push(self.parse_type_bounds()); } }
            out.push(TypeParam { name, bounds, span: sp });
            if self.eat(",") { continue; }
            break;
        }
        self.expect(">");
        out
    }

    fn parse_unit(&mut self) -> CompilationUnit {
        let mut package = None;
        let mut imports = Vec::new();
        let mut types = Vec::new();
        let mut module = None;
        if self.eat("package") {
            let mut p = String::new();
            if let Some((n, _)) = self.ident() { p = n; }
            while self.eat(".") { if let Some((n, _)) = self.ident() { p.push('.'); p.push_str(&n); } }
            self.expect(";");
            package = Some(p);
        }
        if self.eat("open") || self.text() == "module" {
            // module declaration (heuristic: 'module' at unit level)
            if self.text() == "module" {
                let sp = self.cur().span; self.bump();
                let mut name = String::new();
                if let Some((n, _)) = self.ident() { name = n; }
                while self.eat(".") { if let Some((n, _)) = self.ident() { name.push('.'); name.push_str(&n); } }
                let mut directives = Vec::new();
                if self.eat("{") {
                    while !self.at_eof() && self.text() != "}" {
                        let mut d = String::new();
                        while !self.at_eof() && self.text() != ";" && self.text() != "}" { d.push_str(&self.bump().text()); d.push(' '); }
                        self.eat(";");
                        if !d.trim().is_empty() { directives.push(d.trim().to_string()); }
                    }
                    self.expect("}");
                }
                module = Some(ModuleDecl { name, directives, span: sp });
            }
        }
        while self.text() == "import" {
            self.bump();
            let _is_static = self.eat("static");
            let mut p = String::new();
            if let Some((n, _)) = self.ident() { p = n; }
            while self.text() == "." {
                self.bump();
                if self.eat("*") { p.push_str(".*"); break; }
                if let Some((n, _)) = self.ident() { p.push('.'); p.push_str(&n); }
            }
            self.expect(";");
            imports.push(p);
        }
        while !self.at_eof() {
            if self.eat(";") { continue; }
            let before = self.pos;
            if let Some(td) = self.parse_type_decl() { types.push(td); }
            if self.pos == before { self.bump(); }
        }
        CompilationUnit { file_id: self.file, package, imports, types, module }
    }

    fn parse_type_decl(&mut self) -> Option<TypeDecl> {
        let anns = self.annotations();
        let mods = self.modifiers();
        let sp = self.cur().span;
        let (kind, kw) = if self.eat("class") { (TypeKind::Class, "class") }
            else if self.eat("interface") { (TypeKind::Interface, "interface") }
            else if self.eat("enum") { (TypeKind::Enum, "enum") }
            else if self.eat("record") { (TypeKind::Record, "record") }
            else if self.text() == "@" && self.text_at(1) == "interface" { self.bump(); self.bump(); (TypeKind::AnnotationType, "@interface") }
            else { let _ = kw_marker(); return None; };
        let _ = kw;
        let (name, _) = self.ident().unwrap_or_else(|| { self.err("type name expected"); ("Unknown".into(), sp) });
        let tps = if kind == TypeKind::Class || kind == TypeKind::Interface || kind == TypeKind::Record { self.type_params() } else { vec![] };
        let mut extends = None;
        let mut implements = Vec::new();
        let mut permits = Vec::new();
        let mut enum_consts = Vec::new();
        if kind == TypeKind::Enum {
            // extends/implements for enums come after constants in source order generally `enum E implements I { A }`
            if self.eat("implements") { loop { implements.push(self.parse_type()); if !self.eat(",") { break; } } }
            self.expect("{");
            loop {
                if self.eat("}") || self.at_eof() { break; }
                if self.eat(";") { break; }
                let csp = self.cur().span;
                match self.ident() {
                    Some((cn, _)) => {
                        let mut args = Vec::new();
                        if self.eat("(") { args = self.arg_list_after_open(); }
                        let mut body = None;
                        if self.eat("{") { body = Some(self.parse_members_until_close()); }
                        enum_consts.push(EnumConst { name: cn, args, body, span: csp });
                        if !self.eat(",") { if self.eat(";") { break; } if self.text() == "}" { break; } }
                    }
                    None => { self.err("enum constant expected"); break; }
                }
            }
            // members after ';' already consumed by break above losing them: parse remaining until }
            let mut members = Vec::new();
            if !self.at_eof() && self.text() != "}" { members = self.parse_members_until_close(); }
            return Some(TypeDecl { kind, name, span: sp, modifiers: mods, annotations: anns, type_params: tps, extends, implements, permits, members, enum_consts });
        }
        if kind == TypeKind::Record {
            // record header: (components) [extends/implements] { }
            if self.eat("(") { self.skip_balanced_after_open_for_record(); }
        }
        if self.eat("extends") {
            extends = Some(self.parse_type_bounds());
            if kind == TypeKind::Interface {
                // interface extends lists multiple
                while self.eat(",") { implements.push(self.parse_type_bounds()); }
            }
        }
        if self.eat("implements") { loop { implements.push(self.parse_type_bounds()); if !self.eat(",") { break; } } }
        if self.eat("permits") { loop { permits.push(self.parse_type()); if !self.eat(",") { break; } } }
        self.expect("{");
        let members = self.parse_members_until_close();
        Some(TypeDecl { kind, name, span: sp, modifiers: mods, annotations: anns, type_params: tps, extends, implements, permits, members, enum_consts })
    }
    fn skip_balanced_after_open_for_record(&mut self) {
        let mut depth = 1;
        while !self.at_eof() && depth > 0 {
            if self.text() == "(" { depth += 1; }
            if self.text() == ")" { depth -= 1; if depth == 0 { self.bump(); break; } }
            self.bump();
        }
    }
    fn arg_list_after_open(&mut self) -> Vec<Expr> {
        let mut args = Vec::new();
        if self.eat(")") { return args; }
        loop {
            args.push(self.parse_expr());
            if self.eat(",") { continue; }
            break;
        }
        self.expect(")");
        args
    }

    fn parse_members_until_close(&mut self) -> Vec<Member> {
        let mut out = Vec::new();
        while !self.at_eof() && self.text() != "}" {
            let before = self.pos;
            if let Some(m) = self.parse_member() { out.push(m); }
            if self.pos == before { self.bump(); }
            if self.nodes > MAX_NODES_PER_FILE { self.diags.push(Diagnostic::error("JTR-E0100", "node cap exceeded", Some(self.cur().span))); break; }
        }
        self.expect("}");
        out
    }

    fn parse_member(&mut self) -> Option<Member> {
        let anns = self.annotations();
        let mods = self.modifiers();
        let sp = self.cur().span;
        if mods.iter().any(|m| m == "static") && self.text() == "{" {
            self.bump();
            let body = self.parse_block_stmts();
            return Some(Member::InitBlock { is_static: true, body, span: sp });
        }
        if self.text() == "{" {
            self.bump();
            let body = self.parse_block_stmts();
            return Some(Member::InitBlock { is_static: false, body, span: sp });
        }
        // nested type?
        if matches!(self.text().as_str(), "class" | "interface" | "enum" | "record") || (self.text() == "@" && self.text_at(1) == "interface") {
            // rewind modifiers/annotations not trivial: parse_type_decl re-reads them; acceptable since nested parsing starts fresh
            // NOTE: mods/anns already consumed are lost for nested decls (rare in subset; recorded limitation)
            let _ = (mods, anns);
            // put back not possible; instead parse with consumed mods passed via thread-local hack avoided:
            // parse_type_decl will parse its own annotations/modifiers (none left) — nested mods lost.
            return self.parse_type_decl().map(|td| Member::Nested(Box::new(td)));
        }
        // constructor? Ident '(' where Ident == enclosing handled at semantic; syntactic: Name '('
        if matches!(self.cur().tok, Tok::Ident(_)) && self.text_at(1) == "(" {
            // Could be constructor or method without return type (only ctor legal)
            let (cname, csp) = self.ident().unwrap();
            self.bump(); // (
            let params = self.parse_params_after_open();
            let mut throws = Vec::new();
            if self.eat("throws") { loop { throws.push(self.parse_type()); if !self.eat(",") { break; } } }
            let _ = throws;
            let body = if self.eat(";") { vec![] } else if self.text() == "{" { self.bump(); self.parse_block_stmts() } else { vec![] };
            return Some(Member::Ctor { params, body, mods, span: csp });
        }
        let ty = self.parse_type();
        let (name, nsp) = self.ident().unwrap_or_else(|| { self.err("member name expected"); ("_err".into(), sp) });
        let _ = nsp;
        // method?
        let tps = if self.text() == "<" { self.type_params() } else { vec![] };
        if self.eat("(") {
            let params = self.parse_params_after_open();
            let mut throws = Vec::new();
            if self.eat("throws") { loop { throws.push(self.parse_type()); if !self.eat(",") { break; } } }
            let body = if self.eat(";") { None } else if self.text() == "{" { self.bump(); Some(self.parse_block_stmts()) } else { None };
            return Some(Member::Method { ret: ty, name: name.clone(), type_params: tps, params, body, throws, mods, anns, span: sp });
        }
        // field(s)
        let mut init = None;
        if self.eat("=") { init = Some(self.parse_expr()); }
        // multiple declarators: keep first, skip rest to ';' (subset limitation noted)
        while self.eat(",") { let _ = self.parse_expr_no_comma(); if self.eat("=") { let _ = self.parse_expr_no_comma(); } }
        self.expect(";");
        Some(Member::Field { ty, name, init, mods, span: sp })
    }
    fn parse_params_after_open(&mut self) -> Vec<(JType, String, bool)> {
        let mut out = Vec::new();
        if self.eat(")") { return out; }
        loop {
            let _a = self.annotations();
            let _fin = self.eat("final");
            let ty = self.parse_type();
            let varargs = ty.strip_array_is_varargs(self);
            let (pname, _) = self.ident().unwrap_or_else(|| { self.err("parameter name expected"); ("_p".into(), self.cur().span) });
            // array brackets after name
            let mut ty2 = ty.clone();
            if varargs == false { while self.eat("[") { self.expect("]"); ty2 = JType::Array(Box::new(ty2)); } }
            out.push((ty2, pname, varargs));
            if self.eat(",") { continue; }
            break;
        }
        self.expect(")");
        out
    }
    fn parse_expr_no_comma(&mut self) -> Expr { self.parse_expr_bp(0) }

    fn parse_block_stmts(&mut self) -> Vec<Stmt> {
        let mut out = Vec::new();
        while !self.at_eof() && self.text() != "}" {
            let before = self.pos;
            out.push(self.parse_stmt());
            if self.pos == before { self.bump(); }
        }
        self.expect("}");
        out
    }

    fn parse_stmt(&mut self) -> Stmt {
        self.depth += 1;
        if self.depth > MAX_DEPTH { self.depth -= 1; self.diags.push(Diagnostic::error("JTR-E0100", "nesting depth exceeded", Some(self.cur().span))); self.sync(); return Stmt::Error(self.cur().span); }
        let s = self.parse_stmt_inner();
        self.depth -= 1;
        s
    }
    fn parse_stmt_inner(&mut self) -> Stmt {
        let sp = self.cur().span;
        // labeled statement?
        if matches!(self.cur().tok, Tok::Ident(_)) && self.text_at(1) == ":" {
            let (label, _) = self.ident().unwrap(); self.bump();
            let inner = self.parse_stmt();
            return Stmt::Labeled { label, stmt: Box::new(inner), span: sp };
        }
        if self.eat("{") { let body = self.parse_block_stmts(); return Stmt::Block(body, sp); }
        if self.eat(";") { return Stmt::Empty(sp); }
        if self.eat("if") {
            self.expect("("); let cond = self.parse_expr(); self.expect(")");
            let then = self.parse_stmt();
            let els = if self.eat("else") { Some(Box::new(self.parse_stmt())) } else { None };
            return Stmt::If { cond, then: Box::new(then), els, span: sp };
        }
        if self.eat("while") { self.expect("("); let c = self.parse_expr(); self.expect(")"); let b = self.parse_stmt(); return Stmt::While { cond: c, body: Box::new(b), span: sp }; }
        if self.eat("do") { let b = self.parse_stmt(); self.expect("while"); self.expect("("); let c = self.parse_expr(); self.expect(")"); self.expect(";"); return Stmt::DoWhile { body: Box::new(b), cond: c, span: sp }; }
        if self.eat("for") { return self.parse_for(sp); }
        if self.eat("switch") { return self.parse_switch_stmt(sp); }
        if self.eat("return") {
            if self.eat(";") { return Stmt::Return(None, sp); }
            let e = self.parse_expr(); self.expect(";"); return Stmt::Return(Some(e), sp);
        }
        if self.eat("throw") { let e = self.parse_expr(); self.expect(";"); return Stmt::Throw(e, sp); }
        if self.eat("break") {
            let label = if self.text() == ";" { None } else { self.ident().map(|(n, _)| n) };
            self.expect(";"); return Stmt::Break(label, sp);
        }
        if self.eat("continue") {
            let label = if self.text() == ";" { None } else { self.ident().map(|(n, _)| n) };
            self.expect(";"); return Stmt::Continue(label, sp);
        }
        if self.eat("yield") { let e = self.parse_expr(); self.expect(";"); return Stmt::Yield(e, sp); }
        if self.eat("synchronized") {
            self.expect("("); let e = self.parse_expr(); self.expect(")");
            let body = if self.eat("{") { self.parse_block_stmts() } else { vec![self.parse_stmt()] };
            return Stmt::Synchronized { expr: e, body, span: sp };
        }
        if self.eat("try") { return self.parse_try(sp); }
        if self.eat("assert") {
            let _e = self.parse_expr();
            if self.eat(":") { let _ = self.parse_expr(); }
            self.expect(";");
            return Stmt::ExprStmt(Expr::Error(sp));
        }
        // local variable declaration? lookahead: type-ish then ident then (=|;|,|[)
        if let Some(decl) = self.try_parse_local_decl() { return decl; }
        // expression statement
        let e = self.parse_expr();
        self.expect(";");
        Stmt::ExprStmt(e)
    }
    fn try_parse_local_decl(&mut self) -> Option<Stmt> {
        let save_pos = self.pos; let save_diags = self.diags.len();
        let sp = self.cur().span;
        let _a = self.annotations();
        let _fin = self.eat("final");
        // 'var' type
        let ty = if self.text() == "var" && matches!(self.peek(1).tok, Tok::Ident(_)) { self.bump(); JType::r#ref("var") } else { self.parse_type() };
        if ty == JType::Error { self.pos = save_pos; self.diags.truncate(save_diags); return None; }
        let (name, _) = match self.ident() { Some(v) => v, None => { self.pos = save_pos; self.diags.truncate(save_diags); return None; } };
        // must be followed by = ; , [ :
        if !matches!(self.text().as_str(), "=" | ";" | "," | "[" | ":") {
            self.pos = save_pos; self.diags.truncate(save_diags); return None;
        }
        if self.text() == ":" {
            // for-each handled by caller? parse_for handles its own; here: treat as foreach stmt
            self.bump(); let iter = self.parse_expr(); self.expect(")"); // NOTE: caller consumed '(' of for(
            // This path is only reached from parse_for's internal handling; unreachable normally.
            let _ = iter; return None;
        }
        let mut ty2 = ty.clone();
        while self.eat("[") { self.expect("]"); ty2 = JType::Array(Box::new(ty2)); }
        let mut init = None;
        if self.eat("=") {
            if self.text() == "{" {
                init = Some(self.parse_array_init_expr());
            } else { init = Some(self.parse_expr()); }
        }
        // additional declarators skipped (subset limitation, recorded as diag-free)
        while self.eat(",") { let _ = self.ident(); if self.eat("=") { let _ = self.parse_expr_no_comma(); } }
        self.expect(";");
        Some(Stmt::LocalDecl { ty: ty2, name, init, span: sp })
    }
    fn parse_array_init_expr(&mut self) -> Expr {
        let sp = self.cur().span;
        self.expect("{");
        let mut items = Vec::new();
        if !self.eat("}") {
            loop {
                if self.text() == "{" { items.push(self.parse_array_init_expr()); } else { items.push(self.parse_expr()); }
                if self.eat(",") { if self.eat("}") { break; } continue; }
                self.expect("}"); break;
            }
        }
        Expr::ArrayCreate { ty: JType::Null, dims: vec![], init: Some(items), span: sp }
    }
    fn parse_for(&mut self, sp: Span) -> Stmt {
        self.expect("(");
        // try for-each: type name ':'
        let save = self.pos; let sdiags = self.diags.len();
        let _a = self.annotations(); let _fin = self.eat("final");
        let ty = self.parse_type();
        if let Some((name, _)) = self.ident() {
            if self.eat(":") {
                let iter = self.parse_expr(); self.expect(")");
                let body = self.parse_stmt();
                return Stmt::ForEach { ty, name, iter, body: Box::new(body), span: sp };
            }
        }
        self.pos = save; self.diags.truncate(sdiags);
        // classic for
        let mut init: Option<Box<Stmt>> = None;
        if !self.eat(";") {
            // local decl or expression list ending with ;
            if let Some(decl) = self.try_parse_local_decl_no_semi() { init = Some(Box::new(decl)); }
            else {
                let e = self.parse_expr();
                while self.eat(",") { let _ = self.parse_expr(); }
                self.expect(";");
                init = Some(Box::new(Stmt::ExprStmt(e)));
            }
        }
        let cond = if self.text() == ";" { None } else { Some(self.parse_expr()) };
        self.expect(";");
        let mut update = Vec::new();
        if self.text() != ")" {
            update.push(self.parse_expr());
            while self.eat(",") { update.push(self.parse_expr()); }
        }
        self.expect(")");
        let body = self.parse_stmt();
        Stmt::For { init, cond, update, body: Box::new(body), span: sp }
    }
    fn try_parse_local_decl_no_semi(&mut self) -> Option<Stmt> {
        // like try_parse_local_decl but caller already positioned; reuse by parsing decl then expecting ';' handled inside
        self.try_parse_local_decl()
    }
    fn parse_switch_stmt(&mut self, sp: Span) -> Stmt {
        self.expect("("); let sel = self.parse_expr(); self.expect(")");
        let (form, arms) = self.parse_switch_arms(false);
        // A switch whose arms yield is a switch *expression* in statement
        // position (AC-V1-12 nested case); represent it via the expr path.
        fn stmt_has_yield(s: &Stmt) -> bool {
            match s {
                Stmt::Yield(_, _) => true,
                Stmt::Block(b, _) => b.iter().any(stmt_has_yield),
                Stmt::If { then, els, .. } => stmt_has_yield(then) || els.as_ref().map(|e| stmt_has_yield(e)).unwrap_or(false),
                Stmt::While { body, .. } | Stmt::DoWhile { body, .. } => stmt_has_yield(body),
                Stmt::For { body, .. } => stmt_has_yield(body),
                Stmt::ForEach { body, .. } => stmt_has_yield(body),
                Stmt::Try { body, catches, finally, .. } => {
                    body.iter().any(stmt_has_yield)
                        || catches.iter().any(|c| c.2.iter().any(stmt_has_yield))
                        || finally.as_ref().map(|f| f.iter().any(stmt_has_yield)).unwrap_or(false)
                }
                Stmt::Labeled { stmt, .. } => stmt_has_yield(stmt),
                Stmt::Synchronized { body, .. } => body.iter().any(stmt_has_yield),
                _ => false,
            }
        }
        fn arm_has_yield(a: &SwitchArm) -> bool {
            match &a.body {
                SwitchBody::ArrowBlock(stmts) => stmts.iter().any(stmt_has_yield),
                SwitchBody::Colon(stmts) => stmts.iter().any(stmt_has_yield),
                _ => false,
            }
        }
        if arms.iter().any(arm_has_yield) {
            return Stmt::ExprStmt(Expr::SwitchExpr { selector: Box::new(sel), arms, span: sp });
        }
        Stmt::SwitchStmt { selector: sel, form, arms, span: sp }
    }
    fn parse_switch_expr_at(&mut self, sp: Span) -> Expr {
        // positioned just after the 'switch' keyword
        self.expect("("); let sel = self.parse_expr(); self.expect(")");
        let (_form, arms) = self.parse_switch_arms(true);
        Expr::SwitchExpr { selector: Box::new(sel), arms, span: sp }
    }
    fn parse_switch_arms(&mut self, is_expr: bool) -> (String, Vec<SwitchArm>) {
        self.expect("{");
        let mut arms = Vec::new();
        let mut form: Option<String> = None;
        let _ = is_expr;
        while !self.at_eof() && self.text() != "}" {
            let asp = self.cur().span;
            if self.text() == "case" || self.text() == "default" {
                let mut labels = Vec::new();
                loop {
                    if self.eat("default") { labels.push(SwitchLabel::Default(asp)); }
                    else if self.eat("case") { labels.push(self.parse_case_label()); }
                    else if !labels.is_empty() { labels.push(self.parse_case_label()); }
                    else { break; }
                    if self.eat(",") { continue; }
                    break;
                }
                if self.eat("->") {
                    if form.is_none() { form = Some("arrow".into()); }
                    // An arrow arm whose block is a single switch expression
                    // statement still yields a value (Java: the switch expr
                    // statement in a block arm completes the arm normally).
                    let body = if self.eat("{") { SwitchBody::ArrowBlock(self.parse_block_stmts()) }
                        else if self.eat("throw") { let e = self.parse_expr(); self.expect(";"); SwitchBody::ArrowThrow(e) }
                        else { let e = self.parse_expr(); self.expect(";"); SwitchBody::ArrowExpr(e) };
                    arms.push(SwitchArm { labels, body, span: asp });
                } else if self.eat(":") {
                    if form.is_none() { form = Some("colon".into()); }
                    let mut stmts = Vec::new();
                    while !self.at_eof() && self.text() != "}" && self.text() != "case" && self.text() != "default" {
                        stmts.push(self.parse_stmt());
                    }
                    arms.push(SwitchArm { labels, body: SwitchBody::Colon(stmts), span: asp });
                } else { self.err("expected -> or : in switch arm"); break; }
            } else { self.err("switch label expected"); break; }
        }
        self.expect("}");
        (form.unwrap_or_else(|| "arrow".into()), arms)
    }
    fn parse_case_label(&mut self) -> SwitchLabel {
        let sp = self.cur().span;
        // numeric/string/char constants go straight to Const (never type-pattern attempt)
        if matches!(self.cur().tok, Tok::Int(_) | Tok::Long(_) | Tok::StrLit(_) | Tok::CharLit(_, _) | Tok::Sym(_)) && self.text() != "default" {
            // unary minus constant handled by parse_expr below via Const path
            if !matches!(self.cur().tok, Tok::Ident(_)) {
                return SwitchLabel::Const(self.parse_expr());
            }
        }
        // enum constant name: single ident followed by , -> or :
        if matches!(self.cur().tok, Tok::Ident(_)) && matches!(self.text_at(1).as_str(), "," | "->" | ":") {
            let (n, _) = self.ident().unwrap();
            return SwitchLabel::EnumName(n, sp);
        }
        // pattern: TypeName patternVar [when guard]
        let save = self.pos;
        let _ty = self.parse_type();
        if matches!(self.cur().tok, Tok::Ident(_)) && matches!(self.text_at(1).as_str(), "when" | "->" | ":" | ",") {
            let _var = self.ident();
            let mut guard = None;
            if self.eat("when") { guard = Some(Box::new(self.parse_expr())); }
            return SwitchLabel::Pattern { span: sp, guard };
        }
        self.pos = save;
        SwitchLabel::Const(self.parse_expr())
    }
    fn parse_try(&mut self, sp: Span) -> Stmt {
        let mut resources = Vec::new();
        if self.eat("(") {
            loop {
                let _fin = self.eat("final");
                let ty = self.parse_type();
                let (name, _) = self.ident().unwrap_or_else(|| { self.err("resource name expected"); ("_r".into(), sp) });
                self.expect("=");
                let init = self.parse_expr();
                resources.push((ty, name, init));
                if self.eat(";") { if self.text() == ")" { break; } continue; }
                break;
            }
            self.expect(")");
        }
        self.expect("{");
        let body = self.parse_block_stmts();
        let mut catches = Vec::new();
        while self.eat("catch") {
            self.expect("(");
            let mut tys = Vec::new();
            tys.push(self.parse_type());
            while self.eat("|") { tys.push(self.parse_type()); }
            let (pname, _) = self.ident().unwrap_or_else(|| ("_e".into(), sp));
            self.expect(")");
            self.expect("{");
            let cbody = self.parse_block_stmts();
            catches.push((tys, pname, cbody));
        }
        let finally = if self.eat("finally") { self.expect("{"); Some(self.parse_block_stmts()) } else { None };
        Stmt::Try { body, resources, catches, finally, span: sp }
    }

    // expressions with precedence climbing
    fn parse_expr(&mut self) -> Expr { self.parse_assign() }
    fn parse_assign(&mut self) -> Expr {
        let lhs = self.parse_expr_bp(0);
        let t = self.text();
        if t == "=" { self.bump(); let v = self.parse_assign(); let mut sp = lhs.span(); sp.end = v.span().end; return Expr::Assign { place: Box::new(lhs), value: Box::new(v), span: sp }; }
        if ["+=", "-=", "*=", "/=", "%=", "&=", "|=", "^="].contains(&t.as_str()) {
            self.bump(); let v = self.parse_assign(); let mut sp = lhs.span(); sp.end = v.span().end;
            return Expr::CompoundAssign { op: t, place: Box::new(lhs), value: Box::new(v), span: sp };
        }
        lhs
    }
    fn parse_expr_bp(&mut self, min_bp: u8) -> Expr {
        let mut lhs = self.parse_unary();
        loop {
            if self.text() == "instanceof" {
                let sp = lhs.span();
                self.bump();
                let ty = self.parse_type();
                let mut pattern_var = None;
                if matches!(self.cur().tok, Tok::Ident(_)) && matches!(self.text_at(1).as_str(), ")" | ";" | "&&" | "||" | "?" | ":" | "," | "==" | "!=") {
                    pattern_var = self.ident().map(|(n, _)| n);
                }
                let mut sp2 = sp;
                if self.pos > 0 { sp2.end = self.toks[self.pos - 1].span.end; }
                lhs = Expr::Instanceof { expr: Box::new(lhs), ty, pattern_var, span: sp2 };
                continue;
            }
            let t = self.text();
            let (op, l_bp, _) = match t.as_str() {
                "||" => ("||", 1, 1), "&&" => ("&&", 2, 2),
                "|" => ("|", 3, 3), "^" => ("^", 4, 4), "&" => ("&", 5, 5),
                "==" => ("==", 6, 6), "!=" => ("!=", 6, 6),
                "<" => ("<", 7, 7), ">" => (">", 7, 7), "<=" => ("<=", 7, 7), ">=" => (">=", 7, 7),
                "<<" => ("<<", 8, 8), ">>" => (">>", 8, 8), ">>>" => (">>>", 8, 8),
                "+" => ("+", 9, 9), "-" => ("-", 9, 9),
                "*" => ("*", 10, 10), "/" => ("/", 10, 10), "%" => ("%", 10, 10),
                _ => break,
            };
            if l_bp < min_bp { break; }
            self.bump();
            let rhs = self.parse_expr_bp(l_bp + 1);
            let mut sp = lhs.span(); sp.end = rhs.span().end;
            lhs = Expr::Binary { op: op.into(), left: Box::new(lhs), right: Box::new(rhs), span: sp };
        }
        // ternary (only at bp 0: otherwise a binary RHS recursion would claim the ? branch)
        if min_bp == 0 && self.text() == "?" {
            self.bump();
            let a = self.parse_expr();
            self.expect(":");
            let b = self.parse_assign();
            let mut sp = lhs.span(); sp.end = b.span().end;
            lhs = Expr::Ternary { cond: Box::new(lhs), a: Box::new(a), b: Box::new(b), span: sp };
        }
        lhs
    }
    fn parse_unary(&mut self) -> Expr {
        let sp = self.cur().span;
        if self.eat("++") { let e = self.parse_unary(); return Expr::IncDec { op: "inc".into(), expr: Box::new(e), prefix: true, span: sp }; }
        if self.eat("--") { let e = self.parse_unary(); return Expr::IncDec { op: "dec".into(), expr: Box::new(e), prefix: true, span: sp }; }
        if matches!(self.text().as_str(), "-" | "+" | "!" | "~") {
            let op = self.bump().text();
            let e = self.parse_unary();
            return Expr::Unary { op, expr: Box::new(e), prefix: true, span: sp };
        }
        // cast: '(' type ')' unary
        if self.text() == "(" {
            let save = self.pos; let sd = self.diags.len();
            self.bump();
            let ty = self.parse_type();
            if ty != JType::Error && self.eat(")") {
                // ensure next can start unary expr (heuristic: not binary op handled by caller loop anyway)
                let e = self.parse_unary();
                return Expr::Cast { ty, expr: Box::new(e), span: sp };
            }
            self.pos = save; self.diags.truncate(sd);
        }
        self.parse_postfix()
    }
    fn parse_postfix(&mut self) -> Expr {
        let mut e = self.parse_primary();
        loop {
            let sp = self.cur().span;
            if self.eat(".") {
                if self.eat("<") {
                    // generic method qualified call: obj.<T>name(...)
                    let mut targs = Vec::new();
                    loop { targs.push(self.parse_type()); if self.eat(",") { continue; } break; }
                    self.expect(">");
                    let (name, _) = self.ident().unwrap_or_else(|| { self.err("method name expected"); ("_m".into(), sp) });
                    let a = if self.eat("(") { self.arg_list_after_open() } else { vec![] };
                    e = Expr::Call { receiver: Some(Box::new(e)), name, type_args: targs, args: a, span: sp };
                    continue;
                }
                let (name, _) = self.ident().unwrap_or_else(|| { self.err("field/method name expected"); ("_f".into(), sp) });
                if self.text() == "(" {
                    self.bump(); let a = self.arg_list_after_open();
                    e = Expr::Call { receiver: Some(Box::new(e)), name, type_args: vec![], args: a, span: sp };
                } else {
                    e = Expr::FieldAccess { target: Box::new(e), name, span: sp };
                }
                continue;
            }
            if self.eat("::") {
                let _ = self.ident(); // method ref -> unsupported (semantic diagnoses via Lambda node replacement below)
                e = Expr::LambdaUnsupported { span: sp };
                continue;
            }
            if self.eat("[") {
                let idx = self.parse_expr(); self.expect("]");
                e = Expr::ArrayAccess { target: Box::new(e), index: Box::new(idx), span: sp };
                continue;
            }
            if self.eat("++") { e = Expr::IncDec { op: "inc".into(), expr: Box::new(e), prefix: false, span: sp }; continue; }
            if self.eat("--") { e = Expr::IncDec { op: "dec".into(), expr: Box::new(e), prefix: false, span: sp }; continue; }
            break;
        }
        e
    }
    fn parse_primary(&mut self) -> Expr {
        let tok = self.cur().clone();
        match &tok.tok {
            Tok::Int(s) => { self.bump(); Expr::Lit(Lit::Int(s.clone()), tok.span) }
            Tok::Long(s) => { self.bump(); Expr::Lit(Lit::Long(s.clone()), tok.span) }
            Tok::FloatLit(s) => { self.bump(); Expr::Lit(Lit::Float(s.clone()), tok.span) }
            Tok::DoubleLit(s) => { self.bump(); Expr::Lit(Lit::Double(s.clone()), tok.span) }
            Tok::CharLit(v, raw) => { self.bump(); Expr::Lit(Lit::Char(*v, raw.clone()), tok.span) }
            Tok::StrLit(s) => { self.bump(); Expr::Lit(Lit::Str(s.clone()), tok.span) }
            Tok::Sym(s) if s == "(" => {
                self.bump();
                // lambda params? '(' ... ')' '->'
                let save = self.pos;
                // try lambda lookahead: scan to matching ')' then '->'
                if self.looks_like_lambda_params() {
                    self.skip_balanced("(", ")");
                    self.eat("->");
                    // body: block or expr
                    if self.text() == "{" { self.skip_balanced("{", "}"); } else { let _ = self.parse_expr(); }
                    return Expr::LambdaUnsupported { span: tok.span };
                }
                self.pos = save;
                let e = self.parse_expr();
                self.expect(")");
                e
            }
            Tok::Sym(s) if s == "{" => self.parse_array_init_expr(),
            Tok::Ident(id) => {
                let id = id.clone();
                match id.as_str() {
                    "true" => { self.bump(); Expr::Lit(Lit::Bool(true), tok.span) }
                    "false" => { self.bump(); Expr::Lit(Lit::Bool(false), tok.span) }
                    "null" => { self.bump(); Expr::Lit(Lit::Null, tok.span) }
                    "this" => { self.bump(); Expr::This(tok.span) }
                    "super" => {
                        self.bump();
                        if self.eat(".") {
                            let (n, _) = self.ident().unwrap_or_else(|| { self.err("member expected after super."); ("_s".into(), tok.span) });
                            if self.eat("(") { let a = self.arg_list_after_open(); Expr::Call { receiver: Some(Box::new(Expr::Super(None, tok.span))), name: n, type_args: vec![], args: a, span: tok.span } }
                            else { Expr::FieldAccess { target: Box::new(Expr::Super(None, tok.span)), name: n, span: tok.span } }
                        } else if self.text() == "(" {
                            // explicit ctor invocation handled at stmt level usually; as expr fallthrough
                            Expr::Super(None, tok.span)
                        } else { Expr::Super(None, tok.span) }
                    }
                    "new" => {
                        self.bump();
                        // qualified this new? Type '.' 'new' handled via postfix on Name below (approximate)
                        let ty = self.parse_type_base();
                        let mut args = Vec::new();
                        if self.eat("(") { args = self.arg_list_after_open(); }
                        if self.eat("{") {
                            let members = self.parse_members_until_close();
                            return Expr::AnonymousClassNew { ty, args, body: members, span: tok.span };
                        }
                        if self.text() == "." && self.text_at(1) == "new" {
                            // enclosing instance new — approximate as InnerNew with enclosing = name expr
                            self.bump(); self.bump();
                            let ty2 = self.parse_type();
                            let a2 = if self.eat("(") { self.arg_list_after_open() } else { vec![] };
                            return Expr::InnerNew { enclosing: Box::new(Expr::Name(vec![], tok.span)), ty: ty2, args: a2, span: tok.span };
                        }
                        if self.eat("[") {
                            // array creation with dims
                            let mut dims: Vec<Option<Expr>> = Vec::new();
                            let mut first = true;
                            loop {
                                if self.text() == "]" { dims.push(None); }
                                else { dims.push(Some(self.parse_expr())); }
                                self.expect("]");
                                if self.eat("[") { first = false; continue; }
                                break;
                            }
                            let _ = first;
                            let init = if self.text() == "{" { match self.parse_array_init_expr() { Expr::ArrayCreate { init, .. } => init, _ => None } } else { None };
                            return Expr::ArrayCreate { ty, dims, init, span: tok.span };
                        }
                        Expr::New { ty, args, anon: None, span: tok.span }
                    }
                    "switch" => {
                        self.bump();
                        self.parse_switch_expr_at(tok.span)
                    }
                    _ => {
                        // name / qualified call / lambda single-param
                        self.bump();
                        if self.eat("->") {
                            if self.text() == "{" { self.skip_balanced("{", "}"); } else { let _ = self.parse_expr(); }
                            return Expr::LambdaUnsupported { span: tok.span };
                        }
                        let mut parts = vec![id];
                        let mut e = Expr::Name(parts.clone(), tok.span);
                        loop {
                            if self.text() == "." && matches!(self.peek(1).tok, Tok::Ident(_)) && self.text_at(2) != "(" {
                                // qualified name segment (but postfix loop will handle calls/fields)
                                // Only fold pure name chains when next-next isn't '(' method call handled by postfix.
                                // Fold anyway into Name for type names in casts handled elsewhere; for exprs, break to postfix.
                                break;
                            }
                            break;
                        }
                        // class literal: Name '.' 'class' — handled in postfix via field 'class'? do here:
                        if self.text() == "." && self.text_at(1) == "class" {
                            self.bump(); self.bump();
                            let qn = parts.join(".");
                            return Expr::ClassLit(JType::r#ref(&qn), tok.span);
                        }
                        if self.eat("(") {
                            let a = self.arg_list_after_open();
                            return Expr::Call { receiver: None, name: parts.pop().unwrap(), type_args: vec![], args: a, span: tok.span };
                        }
                        if self.text() == "<" {
                            // unqualified generic call name<T>(args): only if the full shape matches,
                            // otherwise this '<' is a comparison operator — restore and fall through.
                            let save_pos = self.pos; let save_diags = self.diags.len();
                            self.bump();
                            let mut targs = Vec::new();
                            let mut ok = true;
                            loop {
                                if matches!(self.cur().tok, Tok::Eof) { ok = false; break; }
                                targs.push(self.parse_type());
                                if self.eat(",") { continue; }
                                break;
                            }
                            if ok && self.eat(">") && matches!(self.cur().tok, Tok::Ident(_)) && self.text_at(1) == "(" {
                                let (n, _) = self.ident().unwrap();
                                self.bump(); // (
                                let a = self.arg_list_after_open();
                                return Expr::Call { receiver: None, name: n, type_args: targs, args: a, span: tok.span };
                            }
                            self.pos = save_pos; self.diags.truncate(save_diags);
                        }
                        let _ = &mut e;
                        Expr::Name(parts, tok.span)
                    }
                }
            }
            _ => {
                self.diags.push(Diagnostic::error("JTR-E0100", format!("unexpected token '{}'", self.text()), Some(tok.span)));
                self.bump();
                Expr::Error(tok.span)
            }
        }
    }
    fn looks_like_lambda_params(&self) -> bool {
        // cur is just after '('; scan token texts to matching ')' then '->'
        let mut depth = 1i32; let mut i = self.pos;
        while i < self.toks.len() {
            match &self.toks[i].tok {
                Tok::Sym(s) if s == "(" => depth += 1,
                Tok::Sym(s) if s == ")" => { depth -= 1; if depth == 0 { let n = &self.toks[(i + 1).min(self.toks.len() - 1)].tok; return matches!(n, Tok::Sym(s) if s == "->"); } }
                Tok::Eof => return false,
                _ => {}
            }
            i += 1;
        }
        false
    }
}

trait StripArrayVarargs { fn strip_array_is_varargs(&self, p: &mut Parser) -> bool; }
// parse_type already consumes trailing []/... into Array; varargs detection:
// JType::Array created via '...' is indistinguishable — parser records varargs
// by checking token stream is overkill; pragmatic: treat last-param Array as
// varargs at semantic/IR layer. This helper returns false (see parse_params).
impl StripArrayVarargs for JType {
    fn strip_array_is_varargs(&self, _p: &mut Parser) -> bool { false }
}

fn kw_marker() {}

/// Parse one Java source file. Returns partial AST (None only if file-level fatal).
pub fn parse_file(file_id: u32, text: &str) -> ParseOutcome {
    let mut diags = Vec::new();
    if text.len() > MAX_FILE_BYTES {
        diags.push(Diagnostic::error("JTR-E0100", "file size cap exceeded", None));
        return ParseOutcome { ast: None, diagnostics: diags };
    }
    let toks = lex(file_id, text, &mut diags);
    let mut p = Parser { toks, pos: 0, file: file_id, diags, depth: 0, nodes: 0 };
    let ast = p.parse_unit();
    let node_count = p.nodes;
    let _ = node_count;
    ParseOutcome { ast: Some(ast), diagnostics: p.diags }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> CompilationUnit {
        parse_file(0, src).ast.expect("parse must succeed")
    }

    #[test]
    fn parses_class_with_main() {
        let u = parse("public class A { public static void main(String[] args) { int x = 1 + 2; } }");
        assert_eq!(u.types.len(), 1);
        assert_eq!(u.types[0].name, "A");
    }

    #[test]
    fn ternary_precedence_is_lowest() {
        let u = parse("class A { int f(int a) { return a >= 0 ? 1 : 0; } }");
        let body = match &u.types[0].members[0] {
            Member::Method { body, .. } => body.as_ref().expect("method body"),
            other => panic!("expected method, got {other:?}"),
        };
        let dbg = format!("{body:?}");
        assert!(dbg.contains("Ternary"), "expected a Ternary node in {dbg}");
    }

    #[test]
    fn malformed_input_diagnoses_not_panics() {
        let out = parse_file(0, "class { broken !!!");
        assert!(!out.diagnostics.is_empty(), "expected parser diagnostics");
    }
}
