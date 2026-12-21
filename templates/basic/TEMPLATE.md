# Template: basic

## Tujuan

Template `basic` menghasilkan aplikasi Rust yang paling sederhana dengan struktur minimal yang valid dan dapat dikompilasi.

## Cocok untuk

- Memulai aplikasi Rust baru dari nol
- Belajar Rust dengan project kosong yang bersih
- Prototype cepat
- Validasi bahwa generator bekerja dengan benar

## Tidak cocok untuk

- Aplikasi web (tidak ada framework web)
- CLI tools kompleks (tidak ada argument parsing library)
- Library crates (gunakan template `library` jika tersedia)
- Project yang membutuhkan struktur modular kompleks

## Struktur yang dihasilkan

```
project-name/
├── Cargo.toml
├── README.md
├── .gitignore
└── src/
    └── main.rs
```

## File yang dihasilkan

### Cargo.toml
Manifest Cargo minimal dengan:
- Package name (dari input user)
- Version 0.1.0
- Edition 2021
- Tanpa dependency

### src/main.rs
Executable dengan:
- Hello world function
- Placeholder test

### README.md
Dokumentasi dasar dengan instruksi build, run, dan test.

### .gitignore
Ignore `/target/` dan `Cargo.lock`

## Placeholder yang didukung

Template ini menggunakan string replacement sederhana untuk:
- `{{project_name}}` → nama project yang diberikan user

## Dependency

Tidak ada runtime dependency. Generated project adalah pure Rust stdlib.

## Cara menggunakan

```bash
rust-project-init generate --name my_app --template basic --path ./my_app
cd my_app
cargo check
```

## Validasi

Generated project harus:
- [ ] Lolos `cargo metadata` (valid manifest)
- [ ] Lolos `cargo check` (compiles successfully)
- [ ] Lolos `cargo test` (test passes)
- [ ] Lolos `cargo build --release`

## Status

✓ Implemented dan tested di MVP v0.1.0

## Keterbatasan

- Tidak ada configuration files (logging, etc)
- Tidak ada CLI argument parsing
- Tidak ada example atau documentation tests
- Minimal error handling

Keterbatasan ini adalah design choice untuk menjaga template tetap minimal dan mudah dipahami.
