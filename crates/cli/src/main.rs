//! Java.TO.Rust CLI: discover -> parse -> semantic -> IR -> translate ->
//! generate -> (optional verify). Exit codes per diagnostics spec §7.

use jtr_model::{BuildModel, Diagnostic, ProjectContext, Severity, MAX_PROJECT_BYTES, MAX_PROJECT_FILES};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(msg) => { eprintln!("java-to-rust: {msg}"); ExitCode::from(3) }
    }
}

struct Args {
    input: PathBuf,
    output: PathBuf,
    verify: bool,
    verify_differential: bool,
    strict: bool,
    force: bool,
    java_assertions: bool,
}

fn parse_args() -> Result<Args, String> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut verify = false;
    let mut verify_differential = false;
    let mut strict = false;
    let mut force = false;
    let mut java_assertions = false;
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        match a.as_str() {
            "-o" | "--output" => { i += 1; output = argv.get(i).map(PathBuf::from); }
            "--verify" => verify = true,
            "--verify-differential" => { verify_differential = true; verify = true; }
            "--strict" => strict = true,
            "--force" => force = true,
            "--java-assertions" => java_assertions = true,
            "-h" | "--help" => {
                println!("Usage: java-to-rust <INPUT_DIR_OR_FILE> -o <OUTPUT_DIR> [--verify] [--verify-differential] [--strict] [--force] [--java-assertions]");
                std::process::exit(0);
            }
            other if other.starts_with('-') => return Err(format!("unknown flag {other}")),
            other => { if input.is_some() { return Err("multiple input paths".into()); } input = Some(PathBuf::from(other)); }
        }
        i += 1;
    }
    let input = input.ok_or("missing input path (see --help)")?;
    let output = output.unwrap_or_else(|| PathBuf::from("translated-output"));
    Ok(Args { input, output, verify, verify_differential, strict, force, java_assertions })
}

fn discover(input: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut total_bytes: usize = 0;
    if input.is_file() {
        if input.extension().map(|e| e == "java").unwrap_or(false) {
            total_bytes += std::fs::metadata(input).map(|m| m.len() as usize).unwrap_or(0);
            files.push(input.to_path_buf());
        } else { return Err("input file is not a .java file".into()); }
    } else if input.is_dir() {
        fn walk(dir: &Path, files: &mut Vec<PathBuf>, total: &mut usize) -> Result<(), String> {
            let mut entries: Vec<_> = std::fs::read_dir(dir).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).collect();
            entries.sort_by_key(|e| e.path());
            for entry in entries {
                let p = entry.path();
                let ft = entry.file_type().map_err(|e| e.to_string())?;
                if ft.is_symlink() {
                    return Err(format!("symlink refused: {}", p.display()));
                }
                if ft.is_dir() {
                    let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                    if name == "target" || name == "java_compat" || name == ".git" { continue; }
                    walk(&p, files, total)?;
                } else if p.extension().map(|e| e == "java").unwrap_or(false) {
                    *total += std::fs::metadata(&p).map(|m| m.len() as usize).unwrap_or(0);
                    files.push(p);
                }
            }
            Ok(())
        }
        walk(input, &mut files, &mut total_bytes)?;
    } else {
        return Err(format!("input does not exist: {}", input.display()));
    }
    files.sort();
    if files.len() > MAX_PROJECT_FILES { return Err("project file cap exceeded".into()); }
    if total_bytes > MAX_PROJECT_BYTES { return Err("project size cap exceeded".into()); }
    if files.is_empty() { return Err("no .java files found".into()); }
    Ok(files)
}

fn canonical_parent_prefix(p: &Path) -> PathBuf {
    if let Ok(c) = std::fs::canonicalize(p) { return c; }
    let mut cur: PathBuf = p.to_path_buf();
    let mut suffix: Vec<std::ffi::OsString> = Vec::new();
    while let Some(parent) = cur.parent() {
        if let Ok(c) = std::fs::canonicalize(parent) {
            let mut out = c;
            for seg in suffix.iter().rev() { out.push(seg); }
            return out;
        }
        if let Some(name) = cur.file_name() { suffix.push(name.to_os_string()); }
        cur = parent.to_path_buf();
        if cur.as_os_str().is_empty() { break; }
    }
    p.to_path_buf()
}

fn run() -> Result<u8, String> {
    let args = parse_args()?;
    // output must not overlap input (checked before the dir exists too)
    let canon_in = std::fs::canonicalize(&args.input).unwrap_or_else(|_| args.input.clone());
    let canon_out_prefix = canonical_parent_prefix(&args.output);
    if canon_out_prefix.starts_with(&canon_in) {
        eprintln!("[JTR-E0600] output inside input is refused");
        return Ok(1);
    }
    if args.output.exists() && !args.force {
        let non_empty = std::fs::read_dir(&args.output).map(|mut d| d.next().is_some()).unwrap_or(false);
        if non_empty { eprintln!("java-to-rust: output directory exists and is non-empty (use --force to overwrite)"); return Ok(1); }
    }
    if let Ok(canon_out) = std::fs::canonicalize(&args.output) {
        if canon_out.starts_with(&canon_in) { eprintln!("java-to-rust: output inside input is refused"); return Ok(1); }
    }
    let files = discover(&args.input)?;
    let mut units = Vec::new();
    let mut all_diags: Vec<Diagnostic> = Vec::new();
    let mut rel_files: Vec<String> = Vec::new();
    for (idx, f) in files.iter().enumerate() {
        let text = std::fs::read_to_string(f).map_err(|e| format!("cannot read {}: {e}", f.display()))?;
        let outcome = java_parser::parse_file(idx as u32, &text);
        rel_files.push(f.strip_prefix(&canon_in).unwrap_or(f).to_string_lossy().replace('\\', "/"));
        all_diags.extend(outcome.diagnostics);
        if let Some(ast) = outcome.ast { units.push(ast); }
    }
    // manifest (project root = input dir or input file's parent)
    let root_dir: PathBuf = if args.input.is_dir() { args.input.clone() } else { args.input.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from(".")) };
    let (build_model, manifest_diags) = compatibility::parse_manifests(&root_dir);
    all_diags.extend(manifest_diags);
    let ctx = ProjectContext {
        build: build_model.clone(),
        source_files: rel_files.clone(),
        java_assertions: args.java_assertions,
    };
    let sem = semantic::analyze(&units, &ctx);
    all_diags.extend(sem.diagnostics);
    let lowered = java_ir::lower(&units, &sem.program);
    all_diags.extend(lowered.diagnostics.clone());
    let translated = translator::translate(&lowered.document, &sem.program);
    all_diags.extend(translated.diagnostics.clone());
    let crate_name = rust_codegen::sanitize_crate_name(&args.input.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "app".into()));
    let emitted = rust_codegen::emit(&translated, &rust_codegen::EmitOptions { out_dir: args.output.clone(), crate_name: crate_name.clone() });
    all_diags.extend(emitted.diagnostics.clone());

    let has_error = all_diags.iter().any(|d| d.severity == Severity::Error);
    let has_unsupported = all_diags.iter().any(|d| matches!(d.severity, Severity::Error) && (d.code.starts_with("JTR-E02") || d.code.starts_with("JTR-E04") || d.code.starts_with("JTR-E05")));
    for d in &all_diags {
        let loc = d.span.map(|s| format!(" ({}:{}:{})", s.file, s.line, s.col)).unwrap_or_default();
        eprintln!("[{}] {}{}", d.code, d.message, loc);
    }

    let mut verify_failed = false;
    if args.verify {
        let v = verifier::cargo_check_and_build(&args.output);
        all_diags.extend(v.diagnostics.clone());
        verify_failed = !v.cargo_check_ok || !v.cargo_build_ok;
        if !verify_failed && args.verify_differential {
            let mut fail = false;
            for bin in &translated.binaries {
                // find java source containing matching main class name
                for f in &files {
                    if let Ok(text) = std::fs::read_to_string(f) {
                        if text.contains("static void main") {
                            let (ok, detail) = verifier::differential_one(f, &args.output, &bin.0);
                            eprintln!("differential {}: {} {detail}", f.display(), if ok { "PASS" } else { "FAIL" });
                            if !ok { fail = true; }
                            break;
                        }
                    }
                }
            }
            verify_failed = fail;
        }
    }
    // report json always reflects the final diagnostic set
    write_report(&args.output, &all_diags, &emitted.files, &build_model);

    if verify_failed { return Ok(4); }
    if has_error {
        if args.strict { return Ok(2); }
        return Ok(1);
    }
    if args.strict && all_diags.iter().any(|d| d.severity == Severity::Warning) { return Ok(1); }
    let _ = has_unsupported;
    Ok(0)
}

fn write_report(out_dir: &Path, diags: &[Diagnostic], files: &[PathBuf], build: &BuildModel) {
    let _ = std::fs::create_dir_all(out_dir);
    let report = serde_json::json!({
        "tool": "Java.TO.Rust",
        "version": "1.0.0",
        "build": {
            "java_version": build.java_version,
            "encoding": build.encoding,
            "modules": build.modules.iter().map(|m| m.name.clone()).collect::<Vec<_>>(),
            "dependencies": build.dependencies,
            "main_class": build.main_class,
        },
        "diagnostics": diags.iter().map(|d| serde_json::json!({
            "code": d.code,
            "severity": match d.severity { Severity::Error => "error", Severity::Warning => "warning", Severity::Info => "info" },
            "message": d.message,
            "span": d.span.map(|s| serde_json::json!({"file": s.file, "line": s.line, "col": s.col, "start": s.start, "end": s.end})),
            "feature": d.feature,
        })).collect::<Vec<_>>(),
        "emitted_files": files.iter().map(|f| f.to_string_lossy().to_string()).collect::<Vec<_>>(),
        "ir_schema_version": java_ir::IR_SCHEMA_VERSION,
    });
    let _ = std::fs::write(out_dir.join("java-to-rust-report.json"), serde_json::to_string_pretty(&report).unwrap_or_default());
}
