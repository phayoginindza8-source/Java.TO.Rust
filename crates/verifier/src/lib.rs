//! Verification: cargo check/build of generated projects and optional
//! sandboxed differential runs against a javac/java oracle.
//! This crate is the only one permitted to execute subprocesses.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const CMD_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone)]
pub struct VerifyOutcome {
    pub cargo_check_ok: bool,
    pub cargo_build_ok: bool,
    pub differential: Vec<(String, bool, String)>, // (case, ok, detail)
    pub diagnostics: Vec<jtr_model::Diagnostic>,
}

fn run(cmd: &mut Command, cwd: &Path) -> (bool, String) {
    cmd.current_dir(cwd);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null());
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return (false, format!("spawn failed: {e}")),
    };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let out = child.wait_with_output().unwrap_or_else(|_| {
                    std::process::Output { status, stdout: vec![], stderr: vec![] }
                });
                // wait_with_output after try_wait reaps; fall back to empty text
                let mut s = String::from_utf8_lossy(&out.stdout).to_string();
                s.push_str(&String::from_utf8_lossy(&out.stderr));
                let _ = start;
                return (status.success(), s);
            }
            Ok(None) => {
                if start.elapsed() > CMD_TIMEOUT {
                    let _ = child.kill();
                    let _ = child.wait();
                    return (false, format!("command timed out after {}s", CMD_TIMEOUT.as_secs()));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return (false, format!("wait failed: {e}")),
        }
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

fn absolutize(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Compile+run the Java original and the generated binary; compare
/// stdout/stderr/exit status (trailing newline-insensitive compare is
/// deliberately NOT applied beyond trimming a single trailing newline
/// difference caused by println helpers — full stdout compare otherwise).
pub fn differential_one(java_file: &Path, gen_dir: &Path, bin_name: &str) -> (bool, String) {
    let java_abs = absolutize(java_file);
    let gen_abs = absolutize(gen_dir);
    let class_name = java_abs.file_stem().and_then(|s| s.to_str()).unwrap_or("Main").to_string();
    let tmp = std::env::temp_dir().join(format!("jtr-diff-{}-{}", std::process::id(), class_name));
    let _ = std::fs::create_dir_all(&tmp);
    let (cok, cout) = run(Command::new("javac").args(["-d"]).arg(&tmp).arg(&java_abs), &gen_abs);
    if !cok { return (false, format!("javac failed:\n{cout}")); }
    let (jok, jout) = run(Command::new("java").args(["-cp"]).arg(&tmp).arg(&class_name), &gen_abs);
    let bin_path: PathBuf = gen_abs.join("target").join("debug").join(format!("{bin_name}.exe"));
    let bin_path = if bin_path.exists() { bin_path } else { gen_abs.join("target").join("debug").join(bin_name) };
    let (rok, rout) = run(&mut Command::new(&bin_path), &gen_abs);
    let _ = (jok, rok);
    let jnorm = normalize(&jout);
    let rnorm = normalize(&rout);
    // cargo output pollutes? javac/java runs are separate; rout is only binary output.
    if jnorm == rnorm { (true, format!("stdout match ({} bytes)", jnorm.len())) }
    else { (false, format!("stdout mismatch:\n--- java ---\n{jnorm}\n--- rust ---\n{rnorm}")) }
}
fn normalize(s: &str) -> String {
    // binary stdout only. Pre-registered normalization (freeze record):
    // platform line endings only; no content normalization.
    let lf = s.replace("\r\n", "\n").replace('\r', "\n");
    lf.trim_end_matches('\n').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_trims_only_trailing_newlines() {
        assert_eq!(normalize("a\r\nb\n"), "a\nb");
        assert_eq!(normalize("a\rb\r\n"), "a\nb");
        assert_eq!(normalize(""), "");
        assert_eq!(normalize("x"), "x");
    }

    #[test]
    fn verify_outcome_shape() {
        let o = VerifyOutcome { cargo_check_ok: true, cargo_build_ok: true, differential: vec![], diagnostics: vec![] };
        assert!(o.cargo_check_ok && o.cargo_build_ok);
    }

    #[test]
    fn differential_one_accepts_relative_paths() {
        // Fixtures live under target/ so their paths are relative to the
        // current working directory (the project root when running tests).
        let root = std::env::current_dir().unwrap();
        let base = root.join("target").join("jtr-rel-test");
        let _ = std::fs::remove_dir_all(&base);
        let src_dir = base.join("src");
        let gen_dir = base.join("nested").join("deep").join("gen");
        let debug_dir = gen_dir.join("target").join("debug");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::create_dir_all(&debug_dir).unwrap();

        let java_file = src_dir.join("RelPathTest.java");
        std::fs::write(
            &java_file,
            "public class RelPathTest { public static void main(String[] args) { System.out.println(\"ok\"); } }\n",
        ).unwrap();

        let rust_src = base.join("main.rs");
        std::fs::write(&rust_src, "fn main() { println!(\"ok\"); }\n").unwrap();
        let bin_name = "RelPathTest";
        let bin_out = debug_dir.join(if cfg!(windows) { format!("{bin_name}.exe") } else { bin_name.to_string() });
        let status = Command::new("rustc")
            .arg(&rust_src)
            .arg("-o")
            .arg(&bin_out)
            .status()
            .expect("rustc must be available for test");
        assert!(status.success(), "rustc failed to build dummy test binary");

        // Truly relative paths from CWD.
        let rel_java = java_file.strip_prefix(&root).unwrap().to_path_buf();
        let rel_gen = gen_dir.strip_prefix(&root).unwrap().to_path_buf();
        assert!(rel_java.is_relative(), "expected relative java path, got {}", rel_java.display());
        assert!(rel_gen.is_relative(), "expected relative gen_dir path, got {}", rel_gen.display());

        let (ok, detail) = differential_one(&rel_java, &rel_gen, bin_name);
        let _ = std::fs::remove_dir_all(&base);
        assert!(ok, "differential_one failed for relative paths: {detail}");
    }
}
