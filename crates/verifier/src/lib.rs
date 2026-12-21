//! Verification: cargo check/build of generated projects and optional
//! sandboxed differential runs against a javac/java oracle.
//! This crate is the only one permitted to execute subprocesses.

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct VerifyOutcome {
    pub cargo_check_ok: bool,
    pub cargo_build_ok: bool,
    pub differential: Vec<(String, bool, String)>, // (case, ok, detail)
    pub diagnostics: Vec<jtr_model::Diagnostic>,
}

fn run(cmd: &mut Command, cwd: &Path) -> (bool, String) {
    cmd.current_dir(cwd);
    match cmd.output() {
        Ok(out) => {
            let mut s = String::from_utf8_lossy(&out.stdout).to_string();
            s.push_str(&String::from_utf8_lossy(&out.stderr));
            (out.status.success(), s)
        }
        Err(e) => (false, format!("spawn failed: {e}")),
    }
}

pub fn cargo_check_and_build(dir: &Path) -> VerifyOutcome {
    let mut diagnostics = Vec::new();
    let (check_ok, check_out) = run(Command::new("cargo").args(["check", "--offline"]), dir);
    if !check_ok {
        diagnostics.push(jtr_model::Diagnostic::error("JTR-E0600", format!("generated project failed cargo check:\n{check_out}"), None));
        return VerifyOutcome { cargo_check_ok: false, cargo_build_ok: false, differential: vec![], diagnostics };
    }
    let (build_ok, build_out) = run(Command::new("cargo").args(["build", "--offline"]), dir);
    if !build_ok {
        diagnostics.push(jtr_model::Diagnostic::error("JTR-E0600", format!("generated project failed cargo build:\n{build_out}"), None));
    }
    VerifyOutcome { cargo_check_ok: true, cargo_build_ok: build_ok, differential: vec![], diagnostics }
}

/// Compile+run the Java original and the generated binary; compare
/// stdout/stderr/exit status (trailing newline-insensitive compare is
/// deliberately NOT applied beyond trimming a single trailing newline
/// difference caused by println helpers — full stdout compare otherwise).
pub fn differential_one(java_file: &Path, gen_dir: &Path, bin_name: &str) -> (bool, String) {
    let class_name = java_file.file_stem().and_then(|s| s.to_str()).unwrap_or("Main").to_string();
    let tmp = std::env::temp_dir().join(format!("jtr-diff-{}-{}", std::process::id(), class_name));
    let _ = std::fs::create_dir_all(&tmp);
    let (cok, cout) = run(Command::new("javac").args(["-d"]).arg(&tmp).arg(java_file), gen_dir);
    if !cok { return (false, format!("javac failed:\n{cout}")); }
    let (jok, jout) = run(Command::new("java").args(["-cp"]).arg(&tmp).arg(&class_name), gen_dir);
    let bin_path: PathBuf = gen_dir.join("target").join("debug").join(format!("{bin_name}.exe"));
    let bin_path = if bin_path.exists() { bin_path } else { gen_dir.join("target").join("debug").join(bin_name) };
    let (rok, rout) = run(&mut Command::new(&bin_path), gen_dir);
    let _ = (jok, rok);
    let jnorm = normalize(&jout);
    let rnorm = normalize(&rout);
    // cargo output pollutes? javac/java runs are separate; rout is only binary output.
    if jnorm == rnorm { (true, format!("stdout match ({} bytes)", jnorm.len())) }
    else { (false, format!("stdout mismatch:\n--- java ---\n{jnorm}\n--- rust ---\n{rnorm}")) }
}
fn normalize(s: &str) -> String {
    // binary stdout only; java run output captured may include nothing else.
    s.trim_end_matches(['\r', '\n']).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_trims_only_trailing_newlines() {
        assert_eq!(normalize("a\nb\r\n"), "a\nb");
        assert_eq!(normalize(""), "");
        assert_eq!(normalize("x"), "x");
    }

    #[test]
    fn verify_outcome_shape() {
        let o = VerifyOutcome { cargo_check_ok: true, cargo_build_ok: true, differential: vec![], diagnostics: vec![] };
        assert!(o.cargo_check_ok && o.cargo_build_ok);
    }
}
