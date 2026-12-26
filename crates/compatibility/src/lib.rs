//! Compatibility policy: Java→Rust type/call mapping tables (single source
//! of truth), build-manifest parsing, subset catalog data.

use jtr_model::{BuildModel, BuildModule, Diagnostic, JType};
use semantic::ResolvedProgram;
use std::path::Path;

pub const SUBSET_FEATURES: &[&str] = &[
    "L-01", "L-02", "L-03", "L-04", "L-05", "L-06", "L-07", "L-08", "L-09", "L-10", "L-11",
    "S-01", "S-02", "S-03", "S-04", "S-05", "S-06", "S-07", "S-08",
];

/// Base (unwrapped) Rust type for a Java type. Reference types map to their
/// concrete struct name (translator adds Rc<>/dyn wrappers per context).
pub fn base_rust_type(ty: &JType, prog: &ResolvedProgram) -> String {
    match ty {
        JType::Primitive(p) => match p.as_str() {
            "boolean" => "bool".into(),
            "byte" => "i8".into(), "short" => "i16".into(), "int" => "i32".into(),
            "long" => "i64".into(), "char" => "u16".into(),
            "float" => "f32".into(), "double" => "f64".into(),
            _ => "i32".into(),
        },
        JType::Void => "()".into(),
        JType::Null | JType::Error => "i32".into(),
        JType::TypeVar(n) => sanitize_ty_name(n),
        JType::Array(e) => format!("java_compat::JavaArray<{}>", wrap_ref_type(e, prog)),
        JType::Wildcard { bound, .. } => wrap_ref_type(bound, prog),
        JType::Intersection(v) => v.first().map(|t| wrap_ref_type(t, prog)).unwrap_or_else(|| "i32".into()),
        JType::Ref { qualified, args } => {
            match qualified.as_str() {
                "java.lang.String" => "String".into(),
                "java.lang.Integer" => "i32".into(),
                "java.lang.Long" => "i64".into(),
                "java.lang.Double" => "f64".into(),
                "java.lang.Float" => "f32".into(),
                "java.lang.Boolean" => "bool".into(),
                "java.lang.Character" => "u16".into(),
                "java.lang.Byte" => "i8".into(),
                "java.lang.Short" => "i16".into(),
                "java.lang.Object" => "String".into(),
                "java.util.ArrayList" => {
                    let a = args.get(0).map(|t| wrap_ref_type(t, prog)).unwrap_or_else(|| "i32".into());
                    format!("java_compat::JavaArrayList<{a}>")
                }
                "java.util.HashMap" => {
                    let k = args.get(0).map(|t| wrap_ref_type(t, prog)).unwrap_or_else(|| "String".into());
                    let v = args.get(1).map(|t| wrap_ref_type(t, prog)).unwrap_or_else(|| "i32".into());
                    format!("java_compat::JavaHashMap<{k}, {v}>")
                }
                "java.util.HashSet" => {
                    let a = args.get(0).map(|t| wrap_ref_type(t, prog)).unwrap_or_else(|| "String".into());
                    format!("java_compat::JavaHashSet<{a}>")
                }
                "java.util.Optional" => {
                    let a = args.get(0).map(|t| wrap_ref_type(t, prog)).unwrap_or_else(|| "String".into());
                    format!("Option<{a}>")
                }
                "java.util.Random" => "java_compat::JavaRandom".into(),
                "java.lang.StringBuilder" => "java_compat::JavaStringBuilder".into(),
                _ => {
                    let simple = qualified.rsplit('.').next().unwrap_or(qualified);
                    let mut name = sanitize_ty_name(simple);
                    if prog.types.get(qualified).map(|i| !i.type_params.is_empty()).unwrap_or(false) {
                        let targs: Vec<String> = args.iter().map(|a| wrap_ref_type(a, prog)).collect();
                        if !targs.is_empty() { name = format!("{}<{}>", name, targs.join(", ")); }
                    }
                    name
                }
            }
        }
    }
}

/// Type used inside containers (ArrayList<T> elements etc.): primitives stay
/// primitive; reference types become their (possibly boxed) base type.
pub fn wrap_ref_type(ty: &JType, prog: &ResolvedProgram) -> String { base_rust_type(ty, prog) }

pub fn sanitize_ty_name(name: &str) -> String {
    // Take the last segment (handles qualified names and nested types using '$'),
    // strip non-identifier characters, and guard keywords.
    let tail = name.rsplit(&['.', '$'][..]).next().unwrap_or(name);
    let cleaned: String = tail.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    let cleaned = if cleaned.is_empty() { "_".to_string() }
        else if cleaned.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) { format!("_{cleaned}") }
        else { cleaned };
    match cleaned.as_str() {
        "type" | "ref" | "box" | "Self" | "self" | "crate" | "super" => format!("{cleaned}_"),
        _ => cleaned,
    }
}
pub fn sanitize_ident(name: &str) -> String {
    match name {
        "type" | "ref" | "box" | "move" | "loop" | "match" | "self" | "Self" | "crate" | "super" | "where" | "async" | "await" | "dyn" | "abstract" | "become" | "do" | "final" | "macro" | "override" | "priv" | "typeof" | "unsized" | "virtual" | "yield" | "try" => format!("{name}_"),
        other => other.to_string(),
    }
}
pub fn trait_name(qualified: &str) -> String {
    format!("{}Trait", sanitize_ty_name(qualified.rsplit('.').next().unwrap_or(qualified)))
}
pub fn is_trait_type(qualified: &str, prog: &ResolvedProgram) -> bool {
    prog.types.get(qualified).map(|i| i.kind == java_parser::TypeKind::Interface).unwrap_or(false)
}

#[derive(Clone, Debug)]
pub enum CallMap {
    /// call inherent Rust method with this name on receiver
    Inherent(String),
    /// free function in java_compat takes receiver as first arg
    CompatFn(String),
    /// static helper in java_compat
    StaticFn(String),
    /// println helper chosen by arg type (receiver is PrintStream)
    Print(bool), // true = println
}

pub fn map_call(recv_ty: &JType, name: &str) -> Option<CallMap> {
    let q = recv_ty.erasure().type_name();
    match q.as_str() {
        "java.lang.String" => Some(CallMap::CompatFn(match name {
            "length" => "java_compat::utf16_len_str".into(),
            "substring" => "java_compat::substring_call".into(),
            "toUpperCase" => "java_compat::string_upper".into(),
            "toLowerCase" => "java_compat::string_lower".into(),
            "charAt" => "java_compat::char_at_call".into(),
            "contains" => "java_compat::string_contains".into(),
            "startsWith" => "java_compat::string_starts".into(),
            "endsWith" => "java_compat::string_ends".into(),
            "equals" => "java_compat::string_equals".into(),
            "equalsIgnoreCase" => "java_compat::string_equals_ignore_case".into(),
            "compareTo" => "java_compat::string_compare".into(),
            "compareToIgnoreCase" => "java_compat::string_compare_ignore".into(),
            "indexOf" => "java_compat::string_index".into(),
            "isEmpty" => "java_compat::string_is_empty".into(),
            "trim" => "java_compat::string_trim".into(),
            "replace" => "java_compat::string_replace_call".into(),
            "valueOf" => "value_of_dispatch".into(),
            "hashCode" => "java_compat::java_string_hash".into(),
            "toString" => "identity_str".into(),
            _ => return None,
        })),
        "java.lang.StringBuilder" => Some(CallMap::Inherent(match name {
            "append" => "append_dispatch".into(),
            "length" => "length".into(), "capacity" => "capacity".into(),
            "charAt" => "char_at".into(), "substring" => "substring1".into(),
            "toString" => "to_java_string".into(), "reverse" => "reverse".into(),
            _ => return None,
        })),
        "java.lang.Math" => Some(CallMap::CompatFn(match name {
            "abs" => "math_abs_dispatch".into(), "max" => "math_max_dispatch".into(),
            "min" => "math_min_dispatch".into(), "sqrt" => "java_compat::math_sqrt".into(),
            "pow" => "java_compat::math_pow".into(), "floor" => "java_compat::math_floor".into(),
            "ceil" => "java_compat::math_ceil".into(), "round" => "math_round_dispatch".into(),
            "random" => "math_random".into(),
            _ => return None,
        })),
        "java.io.PrintStream" => Some(CallMap::Print(name == "println")),
        "java.util.ArrayList" | "java.util.List" => Some(CallMap::Inherent(match name {
            "add" => "add".into(), "get" => "get".into(), "set" => "set".into(),
            "size" => "size".into(), "isEmpty" => "is_empty".into(), "clear" => "clear".into(),
            "contains" => "contains".into(), "indexOf" => "index_of".into(),
            "lastIndexOf" => "last_index_of".into(), "remove" => "remove_dispatch".into(),
            "iterator" => "iterator".into(),
            _ => return None,
        })),
        "java.util.HashMap" | "java.util.Map" => Some(CallMap::Inherent(match name {
            "put" => "put".into(), "get" => "get".into(), "containsKey" => "contains_key".into(),
            "containsValue" => "contains_value".into(), "remove" => "remove".into(),
            "size" => "size".into(), "isEmpty" => "is_empty".into(), "clear" => "clear".into(),
            "keySet" => "keys".into(), "values" => "values".into(), "entrySet" => "entries".into(),
            _ => return None,
        })),
        "java.util.HashSet" => Some(CallMap::Inherent(match name {
            "add" => "add".into(), "contains" => "contains".into(), "remove" => "remove".into(),
            "size" => "size".into(), "isEmpty" => "is_empty".into(), "clear" => "clear".into(),
            "iterator" => "iterator".into(),
            _ => return None,
        })),
        "java.util.Random" => Some(CallMap::Inherent(match name {
            "nextInt" => "next_int_dispatch".into(), "nextLong" => "next_long".into(),
            "nextDouble" => "next_double".into(), "nextBoolean" => "next_boolean".into(),
            _ => return None,
        })),
        "java.util.Optional" => Some(CallMap::Inherent(match name {
            "get" => "get".into(), "isPresent" => "is_present".into(), "orElse" => "or_else".into(),
            _ => return None,
        })),
        "java.util.Arrays" => Some(CallMap::CompatFn(match name {
            "sort" => "java_compat::arrays_sort_dispatch".into(),
            "asList" => "java_compat::arrays_as_list".into(),
            "toString" => "java_compat::arrays_to_string".into(),
            "equals" => "java_compat::arrays_equals".into(),
            "copyOf" => "java_compat::arrays_copy_of".into(),
            _ => return None,
        })),
        "java.util.Collections" => Some(CallMap::CompatFn(match name {
            "sort" => "java_compat::collections_sort".into(),
            "reverse" => "java_compat::collections_reverse".into(),
            "singletonList" => "java_compat::collections_singleton".into(),
            "emptyList" => "java_compat::collections_empty_list".into(),
            "unmodifiableList" => "identity_list".into(),
            "max" => "java_compat::collections_max".into(),
            "min" => "java_compat::collections_min".into(),
            "fill" => "java_compat::collections_fill".into(),
            _ => return None,
        })),
        "java.util.Objects" => Some(CallMap::CompatFn(match name {
            "equals" => "java_compat::objects_equals_str".into(),
            "hashCode" => "java_compat::objects_hash_str".into(),
            "requireNonNull" => "identity_obj".into(),
            "toString" => "java_compat::objects_to_string".into(),
            _ => return None,
        })),
        _ => {
            let simple = q.rsplit('.').next().unwrap_or(&q);
            match simple {
                "Integer" if name == "parseInt" => Some(CallMap::StaticFn("java_compat::parse_int".into())),
                "Long" if name == "parseLong" => Some(CallMap::StaticFn("java_compat::parse_long".into())),
                "Double" if name == "parseDouble" => Some(CallMap::StaticFn("java_compat::parse_double".into())),
                "Boolean" if name == "parseBoolean" => Some(CallMap::StaticFn("java_compat::parse_bool".into())),
                "String" if name == "valueOf" => Some(CallMap::StaticFn("value_of_dispatch".into())),
                "String" if name == "join" => Some(CallMap::StaticFn("java_compat::string_join".into())),
                "Optional" if name == "of" || name == "ofNullable" => Some(CallMap::StaticFn("optional_of".into())),
                "Optional" if name == "empty" => Some(CallMap::StaticFn("optional_empty".into())),
                _ => None,
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct MappingOutcome { pub diagnostics: Vec<Diagnostic> }

pub fn parse_manifests(dir: &Path) -> (BuildModel, Vec<Diagnostic>) {
    let mut model = BuildModel::default();
    model.java_version = "21".into();
    model.encoding = "UTF-8".into();
    let mut diags = Vec::new();
    let pom = dir.join("pom.xml");
    if pom.is_symlink() {
        diags.push(Diagnostic::error("JTR-E0400", "pom.xml symlink refused", None));
        return (model, diags);
    }
    if pom.exists() {
        if let Ok(text) = std::fs::read_to_string(&pom) {
            if text.contains("<!DOCTYPE") || text.contains("<!ENTITY") || text.contains("<![" ) {
                diags.push(Diagnostic::error("JTR-E0400", "pom.xml with DTD/entities is rejected (XXE defense)", None));
                return (model, diags);
            }
            model.java_version = extract_tag(&text, "maven.compiler.release")
                .or_else(|| extract_tag(&text, "maven.compiler.source"))
                .unwrap_or_else(|| "21".into());
            let mut mods = Vec::new();
            if let Some(mstart) = text.find("<modules>") {
                let seg = &text[mstart..];
                let mut rest = seg;
                while let Some(ms) = rest.find("<module>") {
                    let after = &rest[ms..];
                    if let Some(me) = after.find("</module>") {
                        let name = after["<module>".len()..me].trim().to_string();
                        if !name.is_empty() { mods.push(BuildModule { name, source_roots: vec!["src/main/java".into()], deps: vec![] }); }
                        rest = &after[me..];
                    } else { break; }
                }
            }
            if mods.is_empty() {
                let art = extract_tag(&text, "artifactId").unwrap_or_else(|| "app".into());
                mods.push(BuildModule { name: art, source_roots: vec!["src/main/java".into()], deps: vec![] });
            }
            model.modules = mods;
            model.main_class = extract_tag(&text, "mainClass").or_else(|| extract_tag(&text, "start-class"));
            let mut rest = text.as_str();
            while let Some(ds) = rest.find("<dependency>") {
                let after = &rest[ds..];
                if let Some(de) = after.find("</dependency>") {
                    let seg = &after[..de];
                    let g = extract_tag(seg, "groupId").unwrap_or_default();
                    let a = extract_tag(seg, "artifactId").unwrap_or_default();
                    if !a.is_empty() { model.dependencies.push(format!("{g}:{a}")); }
                    rest = &after[de..];
                } else { break; }
            }
            return (model, diags);
        }
    }
    for gradle_name in ["build.gradle", "build.gradle.kts"] {
        let gp = dir.join(gradle_name);
        if gp.exists() {
            if let Ok(text) = std::fs::read_to_string(&gp) {
                // static declarative scan only (DEC-06); dynamic content diagnosed
                let dynamic = ["ext.", "project(", "file(", "files(", "evaluate", "apply from:", "apply plugin:", "buildscript", "System.getenv", "new File", "GroovyShell"];
                for d in dynamic {
                    if text.contains(d) {
                        diags.push(Diagnostic::error("JTR-E0400", format!("dynamic Gradle content '{d}' is outside the v1 static-declarative subset (DEC-06); supply an explicit mapping file"), None));
                        break;
                    }
                }
                for line in text.lines() {
                    let t = line.trim();
                    if (t.starts_with("implementation") || t.starts_with("api ") || t.starts_with("compileOnly"))
                        && (t.contains(':') || t.contains('"')) {
                        if let Some(coord) = quoted_coord(t) { model.dependencies.push(coord); }
                    }
                }
                if text.contains("application") { model.main_class = None; }
            }
            model.modules.push(BuildModule { name: "app".into(), source_roots: vec!["src/main/java".into(), "src".into()], deps: vec![] });
            return (model, diags);
        }
    }
    model.modules.push(BuildModule { name: "app".into(), source_roots: vec!["src/main/java".into(), "src".into(), ".".into()], deps: vec![] });
    (model, diags)
}

/// DEC-05 Option A: a Java package spanning multiple build modules is
/// diagnosed by default; merging requires an explicit allowlist entry
/// (`module_merge_allowlist` in the build model). Returns diagnostics.
pub fn check_split_packages(model: &BuildModel, package_modules: &[(String, String)]) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    if model.modules.len() <= 1 { return diags; }
    let mut by_pkg: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    for (pkg, module) in package_modules { by_pkg.entry(pkg.clone()).or_default().push(module.clone()); }
    for (pkg, mods) in &by_pkg {
        let uniq: std::collections::HashSet<&String> = mods.iter().collect();
        if uniq.len() > 1 {
            diags.push(Diagnostic::error(
                "JTR-E0401",
                format!("split package '{pkg}' spans modules {:?}; add an explicit merge-mapping allowlist entry (DEC-05 Option A)", uniq.iter().collect::<Vec<_>>()),
                None,
            ));
        }
    }
    diags
}

fn quoted_coord(line: &str) -> Option<String> {
    let s = line.find('"')?;
    let rest = &line[s + 1..];
    let e = rest.find('"')?;
    let coord = &rest[..e];
    if coord.matches(':').count() >= 1 && !coord.contains(' ') { Some(coord.to_string()) } else { None }
}

fn extract_tag(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = text.find(&open)? + open.len();
    let e = text[s..].find(&close)? + s;
    Some(text[s..e].trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn pom_with_dtd_is_rejected() {
        let dir = std::env::temp_dir().join("jtr-compat-test-xee");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("pom.xml"), "<project><!DOCTYPE x [<!ENTITY e \"v\">]></project>").unwrap();
        let (_m, diags) = parse_manifests(&dir);
        assert!(diags.iter().any(|d| d.code == "JTR-E0400"), "expected XXE rejection: {diags:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dynamic_gradle_is_diagnosed() {
        let dir = std::env::temp_dir().join("jtr-compat-test-gradle");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("build.gradle"), "dependencies { implementation ext.dep }\n").unwrap();
        let (_m, diags) = parse_manifests(&dir);
        assert!(diags.iter().any(|d| d.code == "JTR-E0400"), "expected dynamic-gradle diagnostic: {diags:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn split_package_diagnoses_by_default() {
        let mut model = BuildModel::default();
        model.modules = vec![
            BuildModule { name: "api".into(), source_roots: vec![], deps: vec![] },
            BuildModule { name: "impl".into(), source_roots: vec![], deps: vec![] },
        ];
        let pairs = vec![
            ("com.example".to_string(), "api".to_string()),
            ("com.example".to_string(), "impl".to_string()),
            ("com.other".to_string(), "api".to_string()),
        ];
        let diags = check_split_packages(&model, &pairs);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "JTR-E0401");
    }

    #[test]
    fn map_call_covers_string_length() {
        let m = map_call(&JType::r#ref("java.lang.String"), "length");
        assert!(matches!(m, Some(CallMap::CompatFn(_))));
    }

    #[test]
    fn sanitize_handles_nested_and_keywords() {
        assert_eq!(sanitize_ty_name("a.b.Outer$Inner"), "Inner");
        assert_eq!(sanitize_ty_name("type"), "type_");
        assert_eq!(sanitize_ty_name("9Lives"), "_9Lives");
    }
}
