# Exer 0.2.0

Prototipe bahasa untuk perhitungan numerik. Compiler ditulis dalam Rust tanpa dependensi eksternal. Exer menghasilkan kode Rust yang dikompilasi rustc menjadi program native.

## Mulai

Pasang Rust stable dengan Cargo dan rustc di PATH. Dari direktori proyek jalankan

    cargo test
    cargo run -- run examples/demo.exer

Contoh program

    fn main() {
        print("Halo, Exer!")
        n = 1000000
        hasil = parallel_sum(x in 1..n + 1, x * x)
        print(hasil)
    }

Hasilnya

    Halo, Exer!
    333333833333500000

Gunakan `cargo run -- check examples/demo.exer` untuk memeriksa sintaks dan nama tanpa menjalankan rustc pada hasil terjemahan. Gunakan `cargo run -- emit examples/demo.exer > demo.rs` untuk melihat kode Rust. Untuk menyimpan executable jalankan `rustc --edition=2021 -O -C overflow-checks=yes demo.rs`.

## Fitur baru di 0.2.0

Jalankan `cargo run -- run examples/scores.exer` untuk melihat contoh lengkap. Program menilai tiga skor, lalu menjumlahkannya secara paralel.

```exer
fn status(score: i64) -> str {
    if score >= 75 {
        return "Lulus"
    } else {
        return "Belajar lagi"
    }
}

fn total(scores: [i64]) -> i64 {
    return parallel_sum(i in 0..len(scores), scores[i])
}

fn main() {
    scores: [i64] = [90, 65, 75]
    for score in scores {
        print(status(score))
    }
    print(total(scores))
}
```

Keluaran yang diharapkan

    Lulus
    Belajar lagi
    Lulus
    230

## Panduan bahasa

- Tulis satu pernyataan per baris tanpa titik koma. Gunakan // di awal baris untuk komentar. Buka blok di baris yang sama dengan deklarasi, kondisi atau loop. Tulis ` } else { ` dalam satu baris.
- Program memiliki satu `fn main()`. Deklarasikan fungsi lain sebelum dipanggil. Rekursi langsung didukung. Parameter dan hasil wajib memiliki tipe. Semua jalur fungsi selain main harus mengembalikan nilai dengan return.
- Tipe yang tersedia adalah `i64`, `bool`, `str` dan `[i64]`. Variabel lokal hanya diisi sekali. Tipe disimpulkan dari nilai atau ditulis eksplisit seperti `ok: bool = true`. Nama di dalam blok tidak tersedia di luar blok. Nama yang masih aktif tidak dapat dideklarasikan ulang.
- Operator angka meliputi + - * / % dan perbandingan. Pembagian bulat membulatkan ke arah nol. Gunakan == atau != untuk dua nilai bertipe sama. Kondisi if harus boolean. Operator !, && dan || mendukung logika dengan evaluasi singkat untuk && dan ||.
- Teks literal menggunakan petik ganda tanpa escape atau interpolasi. print menerima semua tipe.
- Array bilangan bulat bersifat tetap. Gunakan `len(a)`, `a[0]`, `for x in a {` atau `for i in 0..len(a) {`. Indeks mulai dari nol. Batas akhir rentang tidak disertakan.
- sum dan parallel_sum menerima rentang dan ekspresi i64. Rentang kosong menghasilkan nol. Akumulator menggunakan i128 lalu hasil diperiksa terhadap batas i64. parallel_sum menggunakan maksimal 64 pekerja sesuai kapasitas sistem. Untuk data kecil sum bisa lebih cepat.
- check memeriksa sintaks, nama, tipe, dan jalur return. Indeks di luar batas, pembagian dengan nol dan overflow dapat menghentikan program saat dijalankan. Diagnostik runtime masih memakai lokasi kode Rust.

Contoh rekursi dan logika tersedia di [tests/features.exer](tests/features.exer).
