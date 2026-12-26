//! Foundation types shared by all Java.TO.Rust crates (Gate 0-R DAG root).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    pub file: u32,
    pub start: u32,
    pub end: u32,
    pub line: u32,
    pub col: u32,
}
impl Span {
    pub fn new(file: u32, start: u32, end: u32, line: u32, col: u32) -> Self {
        Self { file, start, end, line, col }
    }
    pub fn dummy() -> Self { Self { file: 0, start: 0, end: 0, line: 1, col: 1 } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity { Error, Warning, Info }

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub span: Option<Span>,
    pub feature: Option<String>,
}
impl Diagnostic {
    pub fn error(code: &str, msg: impl Into<String>, span: Option<Span>) -> Self {
        Self { code: code.into(), severity: Severity::Error, message: msg.into(), span, feature: None }
    }
    pub fn warning(code: &str, msg: impl Into<String>, span: Option<Span>) -> Self {
        Self { code: code.into(), severity: Severity::Warning, message: msg.into(), span, feature: None }
    }
}

// Frozen caps (diagnostics-verification-and-security.md §6, Gate 0-R).
pub const MAX_PROJECT_FILES: usize = 20_000;
pub const MAX_PROJECT_BYTES: usize = 512 * 1024 * 1024;
pub const MAX_FILE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_NODES_PER_FILE: usize = 2_000_000;
pub const MAX_DEPTH: usize = 512;
pub const MAX_DIAGS_PER_FILE: usize = 50;

#[derive(Clone, Debug, PartialEq)]
pub enum JType {
    Primitive(String),
    Void,
    Null,
    Error,
    TypeVar(String),
    Ref { qualified: String, args: Vec<JType> },
    Array(Box<JType>),
    Wildcard { upper: bool, bound: Box<JType> }, // true = ? extends, false = ? super
    Intersection(Vec<JType>),
}
impl JType {
    pub fn prim(n: &str) -> Self { JType::Primitive(n.into()) }
    pub fn r#ref(q: &str) -> Self { JType::Ref { qualified: q.into(), args: vec![] } }
    pub fn ref_with(q: &str, args: Vec<JType>) -> Self { JType::Ref { qualified: q.into(), args } }
    pub fn type_name(&self) -> String {
        match self {
            JType::Primitive(p) => p.clone(),
            JType::Void => "void".into(),
            JType::Null => "null".into(),
            JType::Error => "<error>".into(),
            JType::TypeVar(n) => n.clone(),
            JType::Ref { qualified, args } => {
                if args.is_empty() { qualified.clone() }
                else { format!("{}<{}>", qualified, args.iter().map(|a| a.type_name()).collect::<Vec<_>>().join(",")) }
            }
            JType::Array(e) => format!("{}[]", e.type_name()),
            JType::Wildcard { upper, bound } => format!("? {} {}", if *upper { "extends" } else { "super" }, bound.type_name()),
            JType::Intersection(v) => v.iter().map(|t| t.type_name()).collect::<Vec<_>>().join(" & "),
        }
    }
    pub fn simple_name(&self) -> String {
        let n = self.type_name();
        n.rsplit('.').next().unwrap_or(&n).to_string()
    }
    pub fn is_primitive(&self) -> bool { matches!(self, JType::Primitive(_)) }
    pub fn erasure(&self) -> JType {
        match self {
            JType::Wildcard { bound, .. } => bound.erasure(),
            JType::Ref { qualified, .. } => JType::Ref { qualified: qualified.clone(), args: vec![] },
            JType::Intersection(v) => v.first().map(|t| t.erasure()).unwrap_or(JType::Error),
            other => other.clone(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BuildModule {
    pub name: String,
    pub source_roots: Vec<String>,
    pub deps: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct BuildModel {
    pub java_version: String,
    pub encoding: String,
    pub modules: Vec<BuildModule>,
    pub dependencies: Vec<String>,
    pub main_class: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ProjectContext {
    pub build: BuildModel,
    pub source_files: Vec<String>,
    pub java_assertions: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_names_and_erasures() {
        assert_eq!(JType::prim("int").type_name(), "int");
        assert_eq!(JType::r#ref("java.lang.String").type_name(), "java.lang.String");
        assert_eq!(JType::r#ref("java.lang.String").simple_name(), "String");
        let list = JType::ref_with("java.util.List", vec![JType::r#ref("java.lang.Integer")]);
        assert_eq!(list.type_name(), "java.util.List<java.lang.Integer>");
        assert_eq!(list.erasure().type_name(), "java.util.List");
        let arr = JType::Array(Box::new(JType::prim("int")));
        assert_eq!(arr.type_name(), "int[]");
        let wild = JType::Wildcard { upper: true, bound: Box::new(JType::r#ref("java.lang.Number")) };
        assert_eq!(wild.type_name(), "? extends java.lang.Number");
        assert_eq!(wild.erasure().type_name(), "java.lang.Number");
    }

    #[test]
    fn diagnostics_carry_severity() {
        let e = Diagnostic::error("JTR-E0000", "boom", None);
        assert_eq!(e.severity, Severity::Error);
        let w = Diagnostic::warning("JTR-W0000", "careful", Some(Span::dummy()));
        assert_eq!(w.severity, Severity::Warning);
        assert!(w.span.is_some());
    }
}
