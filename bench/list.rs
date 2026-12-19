fn main() {
    let mut data = Vec::new();
    for i in 0..1_000_000i64 {
        data.push(i % 97);
    }
    let mut total = 0i64;
    for &n in &data {
        total += n;
    }
    println!("{total}");
}
