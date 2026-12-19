# Exer 0.4.0

Prototipe bahasa untuk perhitungan numerik. Compiler ditulis dalam Rust tanpa dependensi eksternal. Exer menghasilkan kode Rust yang dikompilasi rustc menjadi program native.
## Koleksi dan memori di 0.4.0

Jalankan `cargo run -- run examples/collections.exer` untuk mencoba [contoh lengkap](examples/collections.exer).

```exer
fn main() {
    mut products = List<str>()
    push(products, "Kopi")
    snapshot = products
    push(products, "Teh")
    print(snapshot)
    print(products)
}
```

Baris pertama mencetak `["Kopi"]`, baris kedua mencetak `["Kopi", "Teh"]`. Saat snapshot dibuat, kedua nama berbagi data. Saat push berikutnya, Rust menyalin isi jika masih ada pemilik lain (copy-on-write). Setiap koleksi memakai Arc dan dibebaskan otomatis saat pemilik terakhir keluar dari cakupan.

| Tipe | Operasi |
| --- | --- |
| List<T> | push(list, nilai), get(list, indeks), len(list), for |
| HashMap<K,V> | put(map, kunci, nilai), get(map, kunci), len(map) |
| HashSet<K> | add(set, kunci), contains(set, kunci), len(set) |
| Shared<T> | share(nilai) membuat pointer bersama, load(pointer) menyalin nilai T |

- Gunakan konstruktor kosong seperti `HashMap<str, i64>()`. Kunci map dan anggota set harus bertipe str, bool, i64 atau i128. Nilai boleh berupa koleksi lain. Nama operasi dan tipe baru dicadangkan untuk fungsi dan deklarasi tipe.
- push, put dan add memerlukan variabel mut. put mengganti nilai untuk kunci yang sama. get mengembalikan Option dan menghasilkan None untuk indeks di luar batas atau kunci yang tidak ada. Iterasi List menggunakan snapshot sehingga perubahan di dalam loop tidak memperpanjang iterasi.
- Compiler meminjam variabel sederhana untuk print, len, indeks dan pencarian serta memindahkan nilai saat return langsung. Pembacaan field menghindari penyalinan seluruh struct. Inferensi kepemilikan masih lokal. Argumen fungsi, elemen hasil get dan nilai kompleks masih dapat disalin. Parser juga menghindari penyalinan ekspresi kiri saat memeriksa operator.

### Benchmark List

Jalankan `python3 bench/run.py`. Skrip mengompilasi [Exer](bench/list.exer) dan [Rust](bench/list.rs) menggunakan rustc -O dengan pemeriksaan overflow yang sama. Masing-masing mengisi satu juta elemen dan menjumlahkannya. Setelah empat pemanasan, skrip mengukur 20 eksekusi tiap program dengan urutan bergantian. Waktu mencakup peluncuran proses dan keluaran, tanpa kompilasi.

Pada satu pengukuran di lingkungan pengembangan, median Exer 5,728 ms dan Rust 4,386 ms. Keduanya menghasilkan 47999055. List dengan copy-on-write membutuhkan waktu sekitar 31% lebih lama daripada Vec pada uji ini. Angka tersebut bergantung pada mesin dan beban kerja.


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
