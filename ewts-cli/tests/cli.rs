use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ewts"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdin.take().unwrap();
    let stdin = stdin.to_string();
    // Written from another thread: a large input would fill the pipe while the output is not read yet.
    let writer = std::thread::spawn(move || pipe.write_all(stdin.as_bytes()).unwrap());
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    output
}

fn stdout(output: &Output) -> &str {
    std::str::from_utf8(&output.stdout).unwrap()
}

#[test]
fn text_argument() {
    let output = run(&["bkra shis bde legs/"], "");
    assert!(output.status.success());
    assert_eq!(stdout(&output), "བཀྲ་ཤིས་བདེ་ལེགས།\n");

    let output = run(&["-s", "unicode", "བཀྲ་ཤིས་བདེ་ལེགས།"], "");
    assert_eq!(stdout(&output), "bkra shis bde legs/\n");
}

// Text from stdin comes back as is, line breaks included, with no line break added.
#[test]
fn stdin() {
    let output = run(&[], "bkra shis\nbde legs/\n");
    assert!(output.status.success());
    assert_eq!(stdout(&output), "བཀྲ་ཤིས\nབདེ་ལེགས།\n");

    let output = run(&["--source-type", "unicode"], "བཀྲ་ཤིས\nབདེ་ལེགས།");
    assert_eq!(stdout(&output), "bkra shis\nbde legs/");
}

// Larger than the ~128 KB a single command line argument can have on Linux.
#[test]
fn large_stdin() {
    let src = "bkra shis bde legs/\n".repeat(10_000);
    let output = run(&[], &src);
    assert!(output.status.success());
    assert_eq!(stdout(&output), "བཀྲ་ཤིས་བདེ་ལེགས།\n".repeat(10_000));
}

#[test]
fn warnings_to_stderr() {
    let output = run(&[], "kqa");
    assert_eq!(stdout(&output), "ཀqཨ");
    assert_eq!(
        std::str::from_utf8(&output.stderr).unwrap(),
        "warning at byte 1: not EWTS \"q\"\n"
    );
}
