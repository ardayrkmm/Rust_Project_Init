# Agent Instructions — rust-project-init

Baca file ini sebelum melakukan perubahan apa pun. Dokumen spesifikasi yang relevan juga wajib dibaca.

## 1. Sumber kebenaran

Urutan prioritas:
1. Instruksi eksplisit maintainer pada percakapan/task saat ini.
2. `DECISIONS.md` untuk keputusan produk.
3. `PROJECT_SPEC.md` untuk scope dan requirement.
4. `ARCHITECTURE.md` untuk batas komponen.
5. `TASKS.md` untuk urutan pekerjaan.
6. Kode dan test yang sudah ada.

Jika dokumen bertentangan, jangan memilih diam-diam. Laporkan konflik dan minta klarifikasi.

## 2. Anti-assumption rules

- Jangan mengarang requirement, fitur, folder, file, dependency, versi, API, atau command.
- Jangan menganggap semua template dalam spesifikasi sudah harus dibuat pada MVP.
- Jangan menganggap framework atau database tertentu telah dipilih jika `DECISIONS.md` masih menyatakannya terbuka.
- Jangan mengklaim fitur selesai tanpa implementasi dan bukti validasi.
- Jangan mengubah scope atau arsitektur besar tanpa persetujuan.
- Jika informasi tidak tersedia, tulis `UNKNOWN` atau tanyakan; jangan mengisi dengan tebakan.

## 3. Workflow wajib

Untuk setiap task:
1. Baca dokumen yang relevan.
2. Periksa struktur repository dan `git status`.
3. Identifikasi task ID yang sedang dikerjakan.
4. Tulis rencana singkat dan file yang diperkirakan perlu diubah.
5. Implementasikan hanya scope task tersebut.
6. Jalankan formatter, test, lint, dan build yang relevan serta tersedia.
7. Periksa diff untuk perubahan tak disengaja.
8. Laporkan file yang berubah, perintah validasi, hasil aktual, dan blocker.
9. Update checkbox task hanya jika DoD terpenuhi.

Jangan lanjut ke task berikutnya tanpa instruksi maintainer, kecuali maintainer secara eksplisit meminta beberapa task sekaligus.

## 4. Perubahan kode

- Utamakan solusi paling sederhana yang memenuhi requirement.
- Jangan membuat abstraksi generik sebelum ada kebutuhan nyata.
- Jangan menambahkan dependency tanpa menjelaskan alasan dan alternatif.
- Jangan melakukan refactor yang tidak terkait dengan task.
- Jangan menghapus file atau data pengguna.
- Jangan menjalankan perintah destruktif tanpa persetujuan.
- Pertahankan gaya dan konvensi yang sudah ada jika konsisten.

## 5. Rust quality

- Tulis Rust yang idiomatis dan mudah dibaca.
- Hindari `unwrap()`/`expect()` pada jalur runtime yang dapat menerima input atau kegagalan eksternal; gunakan error handling yang sesuai.
- Jangan menambahkan `unsafe` kecuali benar-benar diperlukan dan disetujui dengan alasan jelas.
- Perhatikan error path, filesystem path, dan portabilitas.
- Jangan menyembunyikan error validasi.
- Jangan menambahkan dependency runtime pada crate core tanpa kebutuhan.
- Gunakan `cargo fmt --check`, `cargo test`, `cargo clippy` dan `cargo check` sesuai ruang lingkup dan ketersediaan toolchain.

## 6. Template quality

- Template harus menghasilkan proyek yang valid, bukan hanya kumpulan folder kosong.
- Setiap template harus memiliki dokumentasi tujuan, trade-off, dependency, dan cara validasi.
- Semua placeholder harus didefinisikan dan dirender.
- Jangan menyertakan secret, token, credential, atau `.env` berisi nilai rahasia.
- Gunakan `.env.example` bila diperlukan.
- Jangan menimpa target directory tanpa persetujuan eksplisit.
- Template yang belum diuji harus diberi label belum tervalidasi.

## 7. Pelaporan

Gunakan format:
- **Task:** ID dan nama.
- **Perubahan:** file dan ringkasan.
- **Validasi:** perintah yang benar-benar dijalankan.
- **Hasil:** pass/fail beserta detail.
- **Belum selesai / blocker:** fakta yang masih belum diketahui.
- **Task berikutnya:** jangan mulai otomatis.

Jangan pernah menulis `all tests pass` jika tidak menjalankan test. Bedakan `not run`, `failed`, dan `passed`.
