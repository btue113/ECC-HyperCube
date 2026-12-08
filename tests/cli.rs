//! Runs the binary on the original C++ project's sample input and checks the
//! output against the C++ output, ignoring timings and the fixed typo.

use std::io::Write;
use std::process::{Command, Stdio};

fn normalize(output: &str) -> Vec<String> {
    output
        .lines()
        .filter(|l| !l.contains(" in:") && !l.starts_with("Cached:"))
        .map(|l| l.replace("Meassage", "Message"))
        .collect()
}

#[test]
fn matches_original_cpp_output() {
    let input = include_str!("fixtures/input");
    let expected = include_str!("fixtures/expected_output");

    let mut child = Command::new(env!("CARGO_BIN_EXE_cubecode"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    assert_eq!(normalize(&String::from_utf8(output.stdout).unwrap()), normalize(expected));
}

/// 1,080 jobs run through the original 2013 C++ program (scripts/cpp2013_fixture.py): every
/// RM(r, m) up to m = 8 in all three cache modes plus some at m = 9 and 10, encodes, random
/// words far beyond the error bound, and codewords with t, t + 1 and t + 2 flips. The fixture
/// is read at run time and is not in the published crate; the test is skipped without it.
#[test]
fn matches_original_cpp_on_1080_jobs() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/");
    let (Ok(input), Ok(expected)) = (
        std::fs::read_to_string(format!("{dir}cpp2013_input")),
        std::fs::read_to_string(format!("{dir}cpp2013_expected")),
    ) else {
        eprintln!("skipped: tests/fixtures/cpp2013_* not present");
        return;
    };

    let mut child = Command::new(env!("CARGO_BIN_EXE_cubecode"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()).unwrap());
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();

    assert!(output.status.success());
    let got = normalize(&String::from_utf8(output.stdout).unwrap());
    let want = normalize(&expected);
    assert_eq!(got.len(), want.len(), "line count");
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        assert_eq!(g, w, "line {}", i + 1);
    }
}
