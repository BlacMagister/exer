#[test]
fn reject_invalid_collections() {
    for line in [
        "a = List<i64>()\npush(a, 1)",
        "mut a = List<bool>()\npush(a, 1)",
        "mut a = HashSet<f64>()",
        "mut a = HashMap<str, i64>()\nput(a, 3, 4)",
        "print(get(List<str>(), true))",
        "print(load(1))",
        "a: Shared<str> = share(2)",
        "mut a = List<i64>()\nadd(a, 1)",
    ] {
        assert!(
            exer::compile(&format!("fn main() {{\n{line}\n}}")).is_err(),
            "{line}"
        );
    }
}

#[test]
fn ownership() {
    let code=exer::compile("fn pass(a: str) -> str {\nprint(a)\nreturn a\n}\nfn main() {\na = [1]\nprint(len(a))\nprint(a[0])\n}").unwrap();
    assert!(code.contains("return v_a;"));
    assert!(!code.contains("v_a.clone()"));
}
