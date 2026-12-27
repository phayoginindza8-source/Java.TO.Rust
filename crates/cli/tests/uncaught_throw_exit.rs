//! Regression tests for Java-level exception semantics at process exit.
//!
//! An uncaught Java exception must terminate the process with exit code 1
//! (JVM semantics) after printing the JVM-style first line to stderr —
//! not with 101 (a Rust panic). Internal Rust bugs must keep panicking so
//! they stay distinguishable from Java-level exceptions; this test file
//! only exercises Java-level `throw` lowering.

use std::path::PathBuf;
use std::process::{Command, Output};

/// Translate `java_src` (class name `class`) with the CLI binary, build the
/// generated project offline, and run the generated binary.
fn translate_build_run(class: &str, java_src: &str) -> (PathBuf, Output) {
    let tmp = std::env::temp_dir().join(format!("jtr-it-{class}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let java = tmp.join(format!("{class}.java"));
    std::fs::write(&java, java_src).unwrap();
    let out = tmp.join("out");
    let status = Command::new(env!("CARGO_BIN_EXE_cli"))
        .arg(&java)
        .arg("-o")
        .arg(&out)
        .status()
        .unwrap();
    assert!(status.success(), "cli translation failed for {class}");
    let build = Command::new("cargo")
        .args(["build", "--offline", "-q", "--manifest-path"])
        .arg(out.join("Cargo.toml"))
        .status()
        .unwrap();
    assert!(build.success(), "generated project failed to build for {class}");
    let dbg = out.join("target").join("debug");
    let candidates: Vec<PathBuf> = std::fs::read_dir(&dbg)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name()
                    .map(|n| n.to_string_lossy().starts_with(class))
                    .unwrap_or(false)
        })
        .collect();
    let exe = candidates
        .iter()
        .find(|p| p.extension().map(|e| e == "exe").unwrap_or(false))
        .or_else(|| candidates.iter().find(|p| p.extension().is_none()))
        .unwrap_or_else(|| panic!("generated binary not found for {class}"));
    let output = Command::new(exe).output().unwrap();
    (tmp, output)
}

#[test]
fn uncaught_throw_in_switch_exits_1() {
    let (tmp, output) = run_cli_switch();
    assert_eq!(
        output.status.code(),
        Some(1),
        "uncaught Java throw must exit 1, got {:?} (stderr: {})",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Exception in thread \"main\" java.lang.IllegalStateException: boom"),
        "unexpected stderr: {stderr}"
    );
    assert!(
        output.stdout.is_empty(),
        "stdout should be empty, got: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let _ = std::fs::remove_dir_all(&tmp);
}

fn run_cli_switch() -> (PathBuf, Output) {
    translate_build_run(
        "ThrowSwitch",
        "public class ThrowSwitch { public static void main(String[] args) { int r = switch (99) { case 1 -> 1; case 2 -> { int t = 2; yield t; } default -> throw new IllegalStateException(\"boom\"); }; System.out.println(r); } }",
    )
}

#[test]
fn throw_inside_try_is_caught() {
    let (tmp, output) = translate_build_run(
        "ThrowCaught",
        "public class ThrowCaught { public static void main(String[] args) { try { throw new IllegalStateException(\"boom\"); } catch (IllegalStateException e) { System.out.println(\"caught\"); } } }",
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "caught throw must exit 0, got {:?} (stderr: {})",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "caught");
    let _ = std::fs::remove_dir_all(&tmp);
}
