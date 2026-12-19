use std::{env, fs};
fn reject(body: &str) {
    let source=format!("enum Color {{ Red, Blue }}\nstruct Point {{ x: f64 }}\nfn pick<T>(x: T, y: T) -> T {{\nreturn x\n}}\nfn main() {{\n{body}\n}}");
    assert!(exer::compile(&source).is_err(), "{body}");
}
#[test]
fn patterns() {
    for case in [
        "print(match Color::Red { Red => 1 })",
        "print(match Some(2) { Some(n) => n, None => false })",
        "print(match None<i64> { None => 0, None => 2 })",
        "a = match Some(1) { Some(x) => x, None => 0 }\nprint(x)",
        "v: Result<i64,str> = Ok<bool>(2)",
    ] {
        reject(case)
    }
}
#[test]
fn typing() {
    for case in [
        "p = Point(1)",
        "p = Point(1.0).y",
        "c = Color::Purple",
        "print(pick(1,false))",
        "print(1 + 2.0)",
        "mut a = 2\na = true",
        "print(f\"{missing}\")",
        "a = 170141183460469231731687303715884105728i128",
    ] {
        reject(case)
    }
}
#[test]
fn imports() {
    let dir = env::temp_dir().join(format!("exer-modules-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let entry = dir.join("a.exer");
    fs::write(&entry, "import b\nfn main() {\n}").unwrap();
    assert!(exer::compile_file(&entry).is_err());
    fs::write(dir.join("b.exer"), "import a").unwrap();
    assert!(exer::compile_file(&entry).unwrap_err().contains("siklik"));
    fs::remove_dir_all(dir).unwrap();
}
