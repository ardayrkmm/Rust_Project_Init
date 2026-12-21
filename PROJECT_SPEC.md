# Project Specification — rust-project-init

## 1. Ringkasan

`rust-project-init` adalah alat open-source untuk menghasilkan kerangka proyek Rust yang konsisten. Produk memiliki dua cara distribusi/penggunaan:

1. **CLI generator** — pengguna menjalankan perintah untuk menghasilkan proyek baru.
2. **GitHub template repositories** — pengguna dapat membuat repository baru dari template GitHub atau melakukan clone.

CLI dan template GitHub harus menghasilkan struktur yang setara. Hindari memelihara dua versi template yang menyimpang.

## 2. Masalah yang ingin diselesaikan

Developer sering memulai proyek Rust dengan struktur yang berbeda-beda tanpa panduan yang jelas. Ini dapat membuat proyek sulit dipahami, diperluas, dan dipelihara.

Produk ini menyediakan pilihan struktur berdasarkan jenis aplikasi dan kebutuhan, bukan memaksakan satu arsitektur untuk semua kasus.

## 3. Tujuan

- Membuat proyek Rust baru dengan langkah yang sederhana.
- Menyediakan template yang memiliki tujuan dan batas penggunaan yang jelas.
- Menghasilkan proyek awal yang dapat diperiksa dan dikompilasi.
- Menjelaskan alasan struktur dan tanggung jawab setiap modul.
- Menyediakan jalur CLI dan GitHub yang konsisten.
- Memudahkan kontribusi template baru oleh komunitas.

## 4. Bukan tujuan (out of scope awal)

- Membuat framework aplikasi baru.
- Menjamin satu arsitektur sebagai standar terbaik untuk semua proyek.
- Menghasilkan seluruh fitur bisnis aplikasi.
- Menyediakan deployment cloud otomatis.
- Mengelola database atau infrastruktur pengguna setelah proyek dibuat.
- Menyediakan GUI.
- Menjanjikan kompatibilitas dengan semua OS sebelum diuji.

## 5. Pengguna sasaran

- Developer yang baru memulai proyek Rust.
- Developer yang ingin menggunakan struktur proyek yang konsisten.
- Tim yang ingin membuat starter project internal.
- Kontributor yang ingin menambahkan template.

## 6. Jenis template awal

Daftar berikut adalah kandidat ruang lingkup, bukan klaim bahwa semua sudah tersedia. Implementasikan bertahap dan tandai statusnya di dokumentasi.

| Template | Tujuan | Catatan |
|---|---|---|
| `basic` | Aplikasi Rust sederhana | Template pertama untuk memvalidasi generator |
| `cli` | Aplikasi command-line | Framework CLI perlu diputuskan |
| `rest-api-axum` | REST API menggunakan Axum | Versi dependency harus dipilih dan diuji |
| `rest-api-actix` | REST API menggunakan Actix Web | Kandidat setelah template dasar |
| `library` | Rust library/crate | Perlu contoh API publik dan test |
| `workspace` | Multi-crate Cargo workspace | Perlu contoh dependency antar-crate |
| `clean-architecture` | Contoh pemisahan domain/application/infrastructure | Harus menjelaskan trade-off; bukan default universal |
| `modular-monolith` | Aplikasi dengan modul bisnis terpisah | Hindari abstraksi kosong dan overengineering |
| `database` | Contoh integrasi database | Database dan driver masih perlu diputuskan |

### Aturan memilih template

- Jangan tampilkan pilihan framework yang belum diimplementasikan.
- Jangan menampilkan template sebagai production-ready jika hanya skeleton.
- Jelaskan kapan template cocok dan kapan tidak.
- Gunakan struktur sesederhana mungkin untuk kebutuhan yang dipilih.
- Jangan menambahkan dependency hanya karena populer.

## 7. Alur penggunaan yang diharapkan

### 7.1 CLI

Bentuk UX yang diinginkan (contoh konseptual, bukan kontrak CLI final):

```text
rust-project-init my-service

? Project type
  Basic application
  CLI application
  REST API
  Library
  Workspace

? Template/framework
  (Pilihan hanya ditampilkan jika relevan)

? Destination directory
  ./my-service

Creating project...
Validating generated project...

Project created successfully.
Next: cd my-service && cargo check
```

Perintah dan opsi final harus ditetapkan setelah desain CLI dan library dipilih.

### 7.2 GitHub template

Pengguna dapat:
- Memilih **Use this template** jika template dipublikasikan sebagai GitHub Template Repository; atau
- Melakukan clone repository template.

Dokumentasi harus menjelaskan perbedaan kedua cara tersebut. Jangan menyebut sebuah repository sebagai GitHub Template sebelum pengaturan repository benar-benar diaktifkan.

## 8. Kebutuhan fungsional

### FR-01 — Generate project
Generator menerima nama proyek dan lokasi output, lalu membuat file template ke direktori tujuan.

### FR-02 — Select template
Pengguna dapat memilih template yang benar-benar tersedia.

### FR-03 — Safe output
Generator tidak boleh menimpa file pengguna secara diam-diam. Jika direktori tujuan sudah ada dan berisi file, tampilkan error atau minta konfirmasi eksplisit.

### FR-04 — Project name validation
Validasi nama proyek sesuai aturan crate/package Rust/Cargo. Pesan error harus menjelaskan cara memperbaikinya.

### FR-05 — Template variables
Template dapat menggunakan variabel yang didefinisikan secara eksplisit, misalnya nama proyek. Semua placeholder harus diganti; jangan meninggalkan placeholder tak sengaja.

### FR-06 — Generated project validation
Setelah generate, jalankan validasi yang sesuai, minimal `cargo metadata` atau `cargo check` untuk template executable/library jika lingkungan mendukung. Jika validasi tidak dapat dijalankan, laporkan secara jujur.

### FR-07 — Help
CLI menyediakan bantuan penggunaan dan daftar template yang tersedia.

### FR-08 — GitHub parity
Dokumentasi dan mekanisme sinkronisasi memastikan template GitHub tidak berbeda diam-diam dari template yang digunakan CLI.

### FR-09 — Error handling
Error filesystem, template tidak ditemukan, input tidak valid, dan proses validasi gagal harus ditangani dengan pesan yang jelas.

## 9. Kebutuhan non-fungsional

- Kode idiomatis Rust dan mudah dipelihara.
- Pemisahan tanggung jawab yang masuk akal; jangan membuat crate hanya demi terlihat modular.
- Tidak ada operasi overwrite destruktif tanpa persetujuan.
- Dokumentasi menjelaskan prasyarat dan langkah penggunaan.
- Test untuk jalur sukses dan kegagalan penting.
- Dependency harus memiliki alasan dan dicatat.
- Build dan test harus dapat dijalankan dari root repository.

## 10. Kriteria penerimaan MVP

MVP belum dianggap selesai sampai:
- [ ] Repository dapat dibangun dengan Cargo.
- [ ] Minimal satu template `basic` dapat dihasilkan.
- [ ] CLI menerima nama proyek dan lokasi output.
- [ ] Nama proyek tidak valid ditolak dengan pesan yang membantu.
- [ ] Direktori tujuan yang berisi file tidak ditimpa tanpa persetujuan.
- [ ] Hasil generate memiliki `Cargo.toml` dan source code yang valid.
- [ ] Generated project lolos `cargo check` pada environment pengujian.
- [ ] Unit/integration test untuk generator tersedia.
- [ ] README menjelaskan instalasi/penggunaan yang benar-benar sudah didukung.
- [ ] GitHub template path didokumentasikan atau secara eksplisit ditandai belum tersedia.

## 11. Dokumentasi setiap template

Setiap template harus memiliki:
- Nama dan tujuan.
- Cocok untuk / tidak cocok untuk.
- Diagram atau penjelasan struktur.
- Penjelasan tanggung jawab setiap modul.
- Daftar dependency dan alasan penggunaannya.
- Cara menjalankan, menguji, dan membangun.
- Status dukungan dan keterbatasan.
- Perintah validasi yang sudah diuji.

## 12. Kebijakan klaim

Jangan gunakan istilah seperti `production-ready`, `secure by default`, `best practice`, atau `fully supported` tanpa kriteria dan bukti pengujian yang relevan. Gunakan deskripsi faktual seperti `starter template`, `example implementation`, atau `validated with cargo check`.
