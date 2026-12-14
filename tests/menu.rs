use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn menu_session() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rust-final-exam"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let input = b"2\n9\n1\n  \n Ana Lee \nA001\nBSIT\n1\nBen\n002\nBSCS\n1\nAna\na001\n2\n3\na001\n3\n2\n4\n";
    child.stdin.take().unwrap().write_all(input).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    let text = String::from_utf8(result.stdout).unwrap();
    for message in [
        "No students yet.", "Choose a number", "Please enter a value.",
        "That ID already exists", "Student not found.", "Goodbye!",
    ] {
        assert!(text.contains(message), "Missing {message}");
    }
    assert_eq!(text.matches("Name: Ana Lee | ID: A001 | Course: BSIT").count(), 2);
    assert_eq!(text.matches("Name: Ben | ID: 002 | Course: BSCS").count(), 1);
}
