use std::process::Command;
#[test]
fn native() {
    for (file, expected) in [
        (
            "examples/collections.exer",
            r#"["Kopi"]
["Kopi", "Teh"]
25000
["Kopi"]
"#,
        ),
        (
            "tests/memory.exer",
            "Some(10)\nNone\nNone\nSome([10, 11])\nSome([])\nNone\n2\nfalse\nabc\n",
        ),
        (
            "examples/shop.exer",
            "Kopi tersedia\nTotal = 90\nPromo\n81000000000000000000\n",
        ),
        (
            "examples/edge_cases.exer",
            "Harga tidak valid\n42\nTeh\n8\n✓ 9223372036854775809\nfalse\n6.25\n",
        ),
        ("examples/scores.exer", "Lulus\nBelajar lagi\nLulus\n230\n"),
        ("tests/features.exer", "[24, 0, -2]\n1\n2\nfalse\n"),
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

#[test]
fn type_errors() {
    for s in [
        "a: bool = 1",
        "a = [1,true]",
        "print(1[0])",
        "print([1][false])",
        "print(len(2))",
        "if 1 {\n}",
        "for i in true {\n}",
        "print(true + 2)",
        "print(square(false))",
        "print(square())",
        "print(square(1,2))",
        "print(sum(i in 1..2,true))",
    ] {
        let source = format!("fn square(x: i64) -> i64 {{\nreturn x*x\n}}\nfn main() {{\n{s}\n}}");
        assert!(
            exer::compile(&source).unwrap_err().starts_with("baris 5:"),
            "{s}"
        );
    }
}
#[test]
fn blocks() {
    for s in [
        "if true {\na = 3\n}\nprint(a)",
        "for i in 1..2 {\n}\nprint(i)",
        "} else {",
        "if true {",
    ] {
        assert!(
            exer::compile(&format!("fn main() {{\n{s}\n}}")).is_err(),
            "{s}"
        );
    }
}
#[test]
fn returns() {
    for body in [
        "return false",
        "if true {\nreturn 1\n}",
        "return 1\nprint(2)",
        "for i in 1..2 {\nreturn i\n}",
    ] {
        assert!(exer::compile(&format!(
            "fn test() -> i64 {{\n{body}\n}}\nfn main() {{\n}}"
        ))
        .is_err());
    }
}
