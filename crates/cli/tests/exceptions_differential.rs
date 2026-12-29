//! Differential tests for Stage 1 exception propagation and `finally` semantics.
//!
//! Compares `javac`/`java` against `cli` -> `cargo build --offline` -> generated
//! binary for stdout, exit code, and (on uncaught exceptions) JVM-style stderr.

use std::path::PathBuf;
use std::process::{Command, Output};

fn normalize(s: &str) -> String {
    let lf = s.replace("\r\n", "\n").replace('\r', "\n");
    lf.trim_end_matches('\n').to_string()
}

fn run_differential(class: &str, java_src: &str) {
    let tmp = std::env::temp_dir().join(format!("jtr-diff-exc-{class}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let classes_dir = tmp.join("classes");
    let out_dir = tmp.join("out");
    std::fs::create_dir_all(&classes_dir).unwrap();
    let java_file = tmp.join(format!("{class}.java"));
    std::fs::write(&java_file, java_src).unwrap();

    // Compile and run Java reference
    let javac = Command::new("javac")
        .arg("-d")
        .arg(&classes_dir)
        .arg(&java_file)
        .output()
        .expect("javac must be available");
    assert!(
        javac.status.success(),
        "javac failed for {class}: {}",
        String::from_utf8_lossy(&javac.stderr)
    );
    let java_out: Output = Command::new("java")
        .arg("-cp")
        .arg(&classes_dir)
        .arg(class)
        .output()
        .expect("java must be available");

    // Translate, build, and run Rust output
    let cli_out = Command::new(env!("CARGO_BIN_EXE_cli"))
        .arg(&java_file)
        .arg("-o")
        .arg(&out_dir)
        .arg("--force")
        .output()
        .expect("cli binary must run");
    assert!(
        cli_out.status.success(),
        "cli translation failed for {class} (exit {:?}):\nstdout: {}\nstderr: {}",
        cli_out.status.code(),
        String::from_utf8_lossy(&cli_out.stdout),
        String::from_utf8_lossy(&cli_out.stderr)
    );

    let build = Command::new("cargo")
        .args(["build", "--offline", "-q", "--manifest-path"])
        .arg(out_dir.join("Cargo.toml"))
        .output()
        .expect("cargo build must run");
    assert!(
        build.status.success(),
        "generated Rust build failed for {class}:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let dbg = out_dir.join("target").join("debug");
    let exe = std::fs::read_dir(&dbg)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name()
                    .map(|n| n.to_string_lossy().starts_with(class))
                    .unwrap_or(false)
        })
        .find(|p| p.extension().map(|e| e == "exe").unwrap_or(false))
        .unwrap_or_else(|| dbg.join(class));

    let rust_out: Output = Command::new(&exe).output().expect("generated binary must run");

    let j_code = java_out.status.code();
    let r_code = rust_out.status.code();
    let j_stdout = normalize(&String::from_utf8_lossy(&java_out.stdout));
    let r_stdout = normalize(&String::from_utf8_lossy(&rust_out.stdout));
    let j_stderr = normalize(&String::from_utf8_lossy(&java_out.stderr));
    let r_stderr = normalize(&String::from_utf8_lossy(&rust_out.stderr));

    let _ = std::fs::remove_dir_all(&tmp);

    assert_eq!(
        r_stdout, j_stdout,
        "{class}: stdout mismatch\n--- java ---\n{j_stdout}\n--- rust ---\n{r_stdout}\n--- rust stderr ---\n{r_stderr}"
    );
    assert_eq!(
        r_code, j_code,
        "{class}: exit code mismatch (java={j_code:?}, rust={r_code:?})\n--- java stderr ---\n{j_stderr}\n--- rust stderr ---\n{r_stderr}"
    );
    if j_code != Some(0) {
        assert_ne!(
            r_code,
            Some(101),
            "{class}: must not exit with Rust panic code 101"
        );
        assert!(
            !r_stderr.contains("panicked at"),
            "{class}: Rust stderr looks like an internal panic: {r_stderr}"
        );
        if let Some(first_line) = j_stderr.lines().next() {
            assert!(
                r_stderr.contains(first_line),
                "{class}: expected JVM-style stderr containing '{first_line}', got '{r_stderr}'"
            );
        }
    }
}

#[test]
fn one_level_call_caught() {
    run_differential(
        "OneLevelCaught",
        r#"
public class OneLevelCaught {
    static void boom() {
        System.out.println("before");
        throw new IllegalStateException("one");
    }
    public static void main(String[] args) {
        try {
            boom();
            System.out.println("unreachable");
        } catch (IllegalStateException e) {
            System.out.println("caught:" + e.getMessage());
        }
        System.out.println("after");
    }
}
"#,
    );
}

#[test]
fn one_level_call_uncaught() {
    run_differential(
        "OneLevelUncaught",
        r#"
public class OneLevelUncaught {
    static void boom() {
        System.out.println("before");
        throw new IllegalStateException("one-uncaught");
    }
    public static void main(String[] args) {
        boom();
        System.out.println("unreachable");
    }
}
"#,
    );
}

#[test]
fn multi_level_call_caught() {
    run_differential(
        "MultiLevelCaught",
        r#"
public class MultiLevelCaught {
    static void c() {
        System.out.println("c");
        throw new IllegalArgumentException("deep");
    }
    static void b() {
        System.out.println("b-enter");
        c();
        System.out.println("b-exit");
    }
    static void a() {
        System.out.println("a-enter");
        b();
        System.out.println("a-exit");
    }
    public static void main(String[] args) {
        try {
            a();
        } catch (RuntimeException e) {
            System.out.println("caught:" + e.getMessage());
        }
        System.out.println("done");
    }
}
"#,
    );
}

#[test]
fn multi_level_call_uncaught() {
    run_differential(
        "MultiLevelUncaught",
        r#"
public class MultiLevelUncaught {
    static void level2() {
        System.out.println("l2");
        throw new IllegalStateException("escape");
    }
    static void level1() {
        System.out.println("l1");
        level2();
        System.out.println("l1-after");
    }
    public static void main(String[] args) {
        level1();
        System.out.println("main-after");
    }
}
"#,
    );
}

#[test]
fn static_call_throws_caught() {
    run_differential(
        "StaticCallThrows",
        r#"
class HelperStatic {
    static int compute(int x) {
        if (x < 0) {
            throw new IllegalArgumentException("neg");
        }
        return x * 2;
    }
}
public class StaticCallThrows {
    public static void main(String[] args) {
        System.out.println(HelperStatic.compute(5));
        try {
            System.out.println(HelperStatic.compute(-1));
        } catch (IllegalArgumentException e) {
            System.out.println("static-caught:" + e.getMessage());
        }
    }
}
"#,
    );
}

#[test]
fn virtual_call_throws_caught() {
    run_differential(
        "VirtualCallThrows",
        r#"
class BaseV {
    int run(int x) {
        return x;
    }
}
class SubV extends BaseV {
    int run(int x) {
        if (x == 0) {
            throw new IllegalStateException("sub-zero");
        }
        return x + 10;
    }
}
public class VirtualCallThrows {
    public static void main(String[] args) {
        BaseV ok = new SubV();
        System.out.println(ok.run(3));
        try {
            System.out.println(ok.run(0));
        } catch (IllegalStateException e) {
            System.out.println("virtual-caught:" + e.getMessage());
        }
    }
}
"#,
    );
}

#[test]
fn interface_call_throws_caught() {
    run_differential(
        "InterfaceCallThrows",
        r#"
interface WorkerI {
    int work(int v);
}
class FailingWorker implements WorkerI {
    public int work(int v) {
        if (v < 0) {
            throw new IllegalStateException("iface-fail");
        }
        return v + 1;
    }
}
public class InterfaceCallThrows {
    public static void main(String[] args) {
        WorkerI w = new FailingWorker();
        System.out.println(w.work(4));
        try {
            System.out.println(w.work(-2));
        } catch (IllegalStateException e) {
            System.out.println("iface-caught:" + e.getMessage());
        }
    }
}
"#,
    );
}

#[test]
fn finally_on_caught_path() {
    run_differential(
        "FinallyCaught",
        r#"
public class FinallyCaught {
    static void step() {
        throw new IllegalStateException("c");
    }
    public static void main(String[] args) {
        int count = 0;
        try {
            System.out.println("try");
            step();
        } catch (IllegalStateException e) {
            System.out.println("catch:" + e.getMessage());
        } finally {
            count = count + 1;
            System.out.println("finally:" + count);
        }
        System.out.println("after:" + count);
    }
}
"#,
    );
}

#[test]
fn finally_on_uncaught_path() {
    run_differential(
        "FinallyUncaught",
        r#"
public class FinallyUncaught {
    static void inner(int[] count) {
        try {
            System.out.println("inner-try");
            throw new IllegalStateException("uncaught-from-inner");
        } catch (NullPointerException e) {
            System.out.println("wrong-catch");
        } finally {
            count[0] = count[0] + 1;
            System.out.println("inner-finally:" + count[0]);
        }
    }
    public static void main(String[] args) {
        int[] count = new int[1];
        try {
            inner(count);
        } catch (IllegalStateException e) {
            System.out.println("main-caught:" + e.getMessage());
        }
        try {
            System.out.println("outer-try");
            throw new IllegalArgumentException("top");
        } finally {
            count[0] = count[0] + 1;
            System.out.println("outer-finally:" + count[0]);
        }
    }
}
"#,
    );
}

#[test]
fn finally_on_return_path() {
    run_differential(
        "FinallyReturn",
        r#"
public class FinallyReturn {
    static int retVal(int[] count) {
        int x = 10;
        try {
            System.out.println("try-ret");
            return x;
        } finally {
            x = 99;
            count[0] = count[0] + 1;
            System.out.println("fin-ret:" + count[0] + ":" + x);
        }
    }
    static void retVoid(int[] count) {
        try {
            System.out.println("try-void");
            return;
        } finally {
            count[0] = count[0] + 1;
            System.out.println("fin-void:" + count[0]);
        }
    }
    public static void main(String[] args) {
        int[] count = new int[1];
        System.out.println("val=" + retVal(count));
        retVoid(count);
        System.out.println("total=" + count[0]);
    }
}
"#,
    );
}

#[test]
fn finally_on_break_path() {
    run_differential(
        "FinallyBreak",
        r#"
public class FinallyBreak {
    public static void main(String[] args) {
        int count = 0;
        for (int i = 0; i < 4; i++) {
            try {
                System.out.println("loop1:" + i);
                if (i == 1) {
                    break;
                }
            } finally {
                count = count + 1;
                System.out.println("fin1:" + count);
            }
        }
        outer:
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                try {
                    System.out.println("loop2:" + i + "," + j);
                    if (i == 1 && j == 1) {
                        break outer;
                    }
                } finally {
                    count = count + 1;
                    System.out.println("fin2:" + count);
                }
            }
        }
        System.out.println("total=" + count);
    }
}
"#,
    );
}

#[test]
fn finally_overrides_earlier_throw() {
    run_differential(
        "FinallyOverridesThrow",
        r#"
public class FinallyOverridesThrow {
    static void throwOverThrow() {
        try {
            throw new IllegalStateException("first");
        } finally {
            throw new IllegalArgumentException("second");
        }
    }
    static int returnOverThrow() {
        try {
            throw new IllegalStateException("discarded");
        } finally {
            return 77;
        }
    }
    static void catchThrowOverridden() {
        try {
            throw new IllegalStateException("try-ex");
        } catch (IllegalStateException e) {
            throw new IllegalStateException("catch-ex");
        } finally {
            throw new IllegalArgumentException("finally-ex");
        }
    }
    public static void main(String[] args) {
        try {
            throwOverThrow();
        } catch (IllegalArgumentException e) {
            System.out.println("t1:" + e.getMessage());
        }
        System.out.println("t2:" + returnOverThrow());
        try {
            catchThrowOverridden();
        } catch (IllegalArgumentException e) {
            System.out.println("t3:" + e.getMessage());
        }
    }
}
"#,
    );
}

#[test]
fn finally_overrides_earlier_return() {
    run_differential(
        "FinallyOverridesReturn",
        r#"
public class FinallyOverridesReturn {
    static int returnOverReturn() {
        try {
            System.out.println("try-r1");
            return 10;
        } finally {
            System.out.println("fin-r1");
            return 20;
        }
    }
    static int throwOverReturn() {
        try {
            System.out.println("try-r2");
            return 10;
        } finally {
            System.out.println("fin-r2");
            throw new IllegalStateException("override-ret");
        }
    }
    public static void main(String[] args) {
        System.out.println("res1=" + returnOverReturn());
        try {
            System.out.println("res2=" + throwOverReturn());
        } catch (IllegalStateException e) {
            System.out.println("caught:" + e.getMessage());
        }
    }
}
"#,
    );
}

#[test]
fn division_by_zero_in_callee_propagates() {
    run_differential(
        "DivZeroCallee",
        r#"
public class DivZeroCallee {
    static int div(int a, int b) {
        return a / b;
    }
    public static void main(String[] args) {
        try {
            System.out.println(div(10, 0));
        } catch (ArithmeticException e) {
            System.out.println("caught-div0");
        }
    }
}
"#,
    );
}

// R1/R2/R3 cases below are catch-based and therefore also depend on the
// exception-propagation work (R4) tracked separately; any failure there
// is reported as-is, not masked.

#[test]
fn throwable_to_string_dynamic_receiver() {
    run_differential(
        "ThrowableToString",
        r#"
public class ThrowableToString {
    public static void main(String[] args) {
        try {
            throw new IllegalStateException("boom");
        } catch (Throwable e) {
            System.out.println(e.toString());
            System.out.println(e.getMessage());
        }
    }
}
"#,
    );
}

#[test]
fn get_message_null_concat_print_compare() {
    run_differential(
        "NullMessage",
        r#"
public class NullMessage {
    public static void main(String[] args) {
        try {
            throw new IllegalStateException();
        } catch (IllegalStateException e) {
            System.out.println("msg:" + e.getMessage());
            System.out.println(e.getMessage());
            System.out.println(e.getMessage() == null);
            System.out.println(e.getMessage() != null);
            System.out.println(e.getMessage() == "x");
        }
    }
}
"#,
    );
}

#[test]
fn interrupted_exception_catch() {
    run_differential(
        "InterruptedCatch",
        r#"
public class InterruptedCatch {
    public static void main(String[] args) {
        try {
            throw new InterruptedException("halt");
        } catch (InterruptedException e) {
            System.out.println("caught:" + e.getMessage());
            System.out.println(e.toString());
        }
    }
}
"#,
    );
}

#[test]
fn get_message_nonnull_value_contexts() {
    run_differential(
        "MessageValueContexts",
        r#"
public class MessageValueContexts {
    public static void main(String[] args) {
        try {
            throw new IllegalArgumentException("bad");
        } catch (IllegalArgumentException e) {
            String m = e.getMessage();
            System.out.println(m);
            System.out.println(m.length());
            System.out.println(e.getMessage().length());
        }
    }
}
"#,
    );
}
