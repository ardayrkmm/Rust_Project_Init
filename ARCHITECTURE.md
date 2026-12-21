# Architecture — rust-project-init

## 1. Prinsip

Arsitektur repository harus mengikuti kebutuhan nyata. Mulai dari komponen minimum yang diperlukan dan pecah menjadi crate terpisah hanya jika batas tanggung jawab dan manfaatnya jelas.

## 2. Rancangan repository awal

Struktur berikut adalah target konseptual. Jangan membuat seluruh folder kosong sekaligus. Buat folder saat task yang membutuhkannya dikerjakan.

```text
rust-project-init/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── CONTRIBUTING.md
├── .gitignore
├── crates/
│   ├── rust-project-init-cli/
│   └── rust-project-init-core/
├── templates/
│   ├── basic/
│   ├── cli/
│   ├── rest-api-axum/
│   └── ...
├── docs/
├── tests/
└── .github/
    └── workflows/
```

## 3. Komponen

### CLI
Tanggung jawab:
- Parse argument dan opsi terminal.
- Menampilkan daftar template.
- Mengumpulkan input pengguna.
- Memanggil core generator.
- Menampilkan hasil dan error.

CLI tidak boleh menyimpan logika penyalinan/transformasi template yang terduplikasi.

### Core generator
Tanggung jawab:
- Menemukan dan memvalidasi template.
- Memvalidasi input dan target path.
- Merender placeholder yang didukung.
- Menyalin file ke lokasi output secara aman.
- Mengembalikan hasil/error terstruktur.

Core sebaiknya dapat diuji tanpa menjalankan sesi terminal interaktif.

### Templates
Setiap template adalah aset proyek dengan metadata yang eksplisit. Format metadata/template engine masih `OPEN DECISION`; jangan memilih library atau format placeholder tanpa membandingkan kebutuhan.

## 4. Alur data

```text
User input
   |
   v
CLI argument / interactive prompt
   |
   v
Input validation
   |
   v
Template resolution
   |
   v
Destination safety check
   |
   v
Template rendering
   |
   v
File generation
   |
   v
Generated project validation
   |
   v
Result summary
```

## 5. Aturan dependency

- Hindari dependency untuk fungsi yang mudah dan aman ditangani standard library.
- Sebelum menambah dependency, jelaskan kebutuhan, alternatif, dan alasan pemilihan.
- Jangan mengarang versi dependency. Periksa versi yang tersedia di registry atau gunakan versi yang sudah dikunci dan diuji dalam proyek.
- Pisahkan dependency runtime dan dev-dependency.
- Hindari dependency framework web pada generator inti.

## 6. GitHub template strategy — OPEN DECISION

Pilihan yang perlu dievaluasi:
1. Satu repository utama dengan folder `templates/` dan CLI menyalin dari folder tersebut.
2. Repository template GitHub terpisah per template.
3. Generate/sync repository template dari sumber canonical.

Jangan mengklaim sinkronisasi otomatis sebelum workflow-nya dibuat dan diuji. Untuk MVP, pilih satu sumber canonical agar tidak ada duplikasi manual.

## 7. Portabilitas

Target OS awal perlu diputuskan. Implementasi filesystem harus menghindari asumsi separator path Windows/Linux. Uji minimal pada platform yang dinyatakan didukung sebelum membuat klaim lintas platform.
