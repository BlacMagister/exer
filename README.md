# Exer 0.1.0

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

## Aturan versi awal

- Satu blok dengan pembuka persis `fn main() {` dan penutup `}` di baris tersendiri. Satu pernyataan per baris tanpa titik koma. Komentar satu baris dimulai dengan //.
- Variabel bilangan bulat i64 hanya dapat diisi sekali. Operator + - * / % mengikuti prioritas Rust. Gunakan tanda kurung untuk mengubah urutan. Pembagian bulat membulatkan ke arah nol.
- print menerima angka, ekspresi atau teks literal dalam tanda petik ganda tanpa escape atau interpolasi.
- sum dan parallel_sum menerima rentang dengan batas akhir eksklusif dan ekspresi numerik. Keduanya dapat langsung dicetak atau ditugaskan ke variabel. Indeks hanya berlaku di dalam operasi itu. Rentang kosong menghasilkan nol.
- parallel_sum membagi rentang ke maksimal 64 pekerja sesuai kapasitas yang dilaporkan sistem. Satu pekerja berjalan langsung. Overhead thread bisa memperlambat pekerjaan kecil. Bandingkan dengan sum pada data Anda.
- Penjumlahan memakai akumulator i128 lalu memeriksa batas i64. Overflow ekspresi dan pembagian nol dapat menghentikan program saat dijalankan. Pesan runtime masih berasal dari Rust.
