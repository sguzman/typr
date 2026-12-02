use std::io::Write;
use std::process::{Command, Output, Stdio};

fn command() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_typr"));
    cmd.env_remove("RUST_LOG");
    cmd
}

fn script(input: &str) -> Output {
    let mut child = command()
        .args(["--script", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn stdin_preserves_session_state_and_has_no_prompt() {
    let output = script(
        "# research session\n\n:fn f Nat Nat\n:prop f produces_even\n\
         :query (all even (map f (range 0 100001)))\n:q\ninvalid\n",
    );
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("=> true"));
    assert!(!stdout.contains("tt>"));
    assert!(!stdout.contains("Typr REPL"));
}

#[test]
fn script_errors_fail_fast_with_line_number() {
    let output = script("# comment\n\n:fn f Nat Nat\ninvalid\n:eval (range 0 1)\n");
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("<stdin>:4:"));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("[0, 1]"));
}

#[test]
fn file_mode_and_cli_flags() {
    let path = std::env::temp_dir().join(format!("typr-script-{}.typr", std::process::id()));
    std::fs::write(&path, ":eval (range 1 3)\n").unwrap();
    let output = command().arg("--script").arg(&path).output().unwrap();
    std::fs::remove_file(&path).unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "[1, 2, 3]"
    );
    assert!(output.stderr.is_empty());
    let output = command().arg("--script").arg(&path).output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot open script"));
    for flag in ["--help", "--version"] {
        assert!(command().arg(flag).output().unwrap().status.success());
    }
    assert!(!command().arg("--script").output().unwrap().status.success());
    assert!(!command().arg("--bad").output().unwrap().status.success());
}
