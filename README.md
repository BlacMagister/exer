# Exer 0.3.0

Prototipe bahasa untuk perhitungan numerik. Compiler ditulis dalam Rust tanpa dependensi eksternal. Exer menghasilkan kode Rust yang dikompilasi rustc menjadi program native.

## Fitur 0.3.0

Dengan Rust stable dan Cargo, jalankan dari direktori proyek

    cargo run -- check examples/shop.exer
    cargo run -- run examples/shop.exer

Program [shop.exer](examples/shop.exer) memakai [catalog.exer](examples/catalog.exer) untuk menghitung harga dua barang setelah diskon.

```exer
import catalog

fn main() {
    item = Item("Kopi", 50.0)
    name = item.name
    stock = Stock::Ready
    label = match stock { Ready => "tersedia", Empty => "habis" }
    print(f"{name} {label}")
    price = match discount(item.price) { Ok(p) => p, Err(msg) => 0.0 }
    mut total = 0.0
    for i in 0..2 {
        total = total + price
    }
    print(f"Total = {total}")
    note: Option<str> = choose(Some("Promo"), None<str>, true)
    print(match note { Some(text) => text, None => "-" })
    print(9000000000i128 * 9000000000i128)
}
```

Hasil

    Kopi tersedia
    Total = 90
    Promo
    81000000000000000000

### Sintaks dan batasan

- **Modul.** Tulis `import catalog` di awal berkas untuk membaca catalog.exer dari direktori yang sama. Deklarasi masuk ke ruang nama bersama. Impor berulang hanya dimuat sekali. Siklus ditolak. CLI dan API compile_file memuat impor, sedangkan compile menerima teks yang sudah digabung. Nomor baris diagnostik merujuk ke teks gabungan.
- **Struct.** `struct Item { name: str, price: f64 }` mendefinisikan konstruktor posisi. Akses field dengan `item.price`. Untuk mengubah data, buat nilai baru.
- **Enum.** `enum Stock { Ready, Empty }` berisi varian tanpa payload. Gunakan `Stock::Ready` untuk membuat nilai.
- **Match.** Tulis ekspresi dalam satu baris. Semua varian harus dicakup tepat sekali dan hasil tiap cabang bertipe sama. Pola bertingkat dan wildcard belum tersedia.
- **Option dan Result.** Gunakan `Some(1)` atau `None<i64>`. Untuk Result, tulis tipe yang tidak bisa disimpulkan. Contohnya `Ok<str>(1)` dan `Err<i64>("gagal")` sama-sama bertipe `Result<i64, str>`. Tangani dengan match. Lihat [contoh jalur gagal](examples/edge_cases.exer).
- **Generik.** Satu parameter tipe T pada fungsi, misalnya `fn choose<T>(a: T, b: T, first: bool) -> T`. T disimpulkan dari argumen dan harus konsisten. Hanya parameter atau hasil langsung, tanpa tipe gabungan seperti Option<T>.
- **Mutabilitas.** Deklarasikan `mut n = 0`, lalu tulis `n = n + 1`. Tipe tetap sama.
- **Angka.** Literal `2.5` bertipe f64, `42i128` bertipe i128. Tidak ada konversi implisit. Array, indeks, rentang loop dan reduksi tetap menggunakan i64.
- **Interpolasi.** `f"Halo {name}"` hanya menerima nama variabel. Teks tanpa awalan f tetap literal.

Nama mut, match, Some, None, Ok dan Err sekarang dicadangkan sebagai nama variabel. Gunakan nama lain apabila program lama memakainya.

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

## Contoh kompatibilitas 0.2.0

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
- Tipe dari versi 0.2 adalah `i64`, `bool`, `str` dan `[i64]`. Secara default variabel lokal hanya diisi sekali. Tipe disimpulkan dari nilai atau ditulis eksplisit seperti `ok: bool = true`. Nama di dalam blok tidak tersedia di luar blok. Nama yang masih aktif tidak dapat dideklarasikan ulang.
- Operator angka meliputi + - * / % dan perbandingan. Pembagian bulat membulatkan ke arah nol. Gunakan == atau != untuk dua nilai bertipe sama. Kondisi if harus boolean. Operator !, && dan || mendukung logika dengan evaluasi singkat untuk && dan ||.
- Teks literal menggunakan petik ganda tanpa escape. Untuk interpolasi gunakan awalan f. print menerima semua tipe.
- Array bilangan bulat bersifat tetap. Gunakan `len(a)`, `a[0]`, `for x in a {` atau `for i in 0..len(a) {`. Indeks mulai dari nol. Batas akhir rentang tidak disertakan.
- sum dan parallel_sum menerima rentang dan ekspresi i64. Rentang kosong menghasilkan nol. Akumulator menggunakan i128 lalu hasil diperiksa terhadap batas i64. parallel_sum menggunakan maksimal 64 pekerja sesuai kapasitas sistem. Untuk data kecil sum bisa lebih cepat.
- check memeriksa sintaks, nama, tipe, dan jalur return. Indeks di luar batas, pembagian dengan nol dan overflow dapat menghentikan program saat dijalankan. Diagnostik runtime masih memakai lokasi kode Rust.

Contoh rekursi dan logika tersedia di [tests/features.exer](tests/features.exer).
