use std::process::Command;
#[test]
fn native() {
    for (file, expected) in [
        ("examples/demo.exer", "Halo, Exer!\n333333833333500000\n"),
        ("tests/program.exer", "14\n71904\n71904\n0\n7\n🌿 {ok}\n"),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_exer"))
            .args(["run", file])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8(out.stdout).unwrap(), expected);
    }
}
#[test]
fn errors() {
    for s in [
        "a = b",
        "print(2 + )",
        "a = 1;",
        "print(1) extra",
        "x = 9223372036854775808",
    ] {
        assert!(exer::compile(&format!("fn main() {{\n{s}\n}}"))
            .unwrap_err()
            .starts_with("baris 2:"));
    }
}
#[test]
fn scope() {
    for s in ["a = 1\na = 2", "a = sum(x in 1..4, x)\nprint(x)"] {
        assert!(exer::compile(&format!("fn main() {{\n{s}\n}}")).is_err());
    }
}
