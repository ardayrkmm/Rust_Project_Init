# Decisions and Open Questions

## Keputusan yang sudah ditetapkan

| ID | Keputusan | Status |
|---|---|---|
| D-01 | Nama kerja proyek adalah `rust-project-init` | Tentatif; boleh diubah sebelum publikasi |
| D-02 | Produk menyediakan CLI generator dan jalur GitHub template | Disepakati |
| D-03 | Template harus memiliki tujuan dan dokumentasi, bukan sekadar folder | Disepakati |
| D-04 | CLI dan GitHub harus memakai sumber template yang konsisten | Disepakati sebagai prinsip |
| D-05 | Implementasi dilakukan bertahap dan setiap tahap divalidasi | Disepakati |
| D-06 | Nama final proyek: `rust-project-init` | Ditetapkan untuk MVP; deskriptif dan jelas |
| D-07 | Lisensi: MIT OR Apache-2.0 (dual license) | Ditetapkan; standar ekosistem Rust |
| D-08 | MSRV (Minimum Supported Rust Version): 1.70.0 | Ditetapkan; balance features dan compatibility |
| D-09 | OS target: Linux, macOS, Windows | Ditetapkan; std::path abstracts differences |
| D-10 | CLI approach untuk MVP: non-interactive (argument-based) | Ditetapkan; testable, automation-friendly |
| D-11 | Template format: file statis + placeholder manual | Ditetapkan untuk MVP; zero dependency, cukup untuk basic template |
| D-12 | GitHub strategy: monorepo dengan folder templates/ | Ditetapkan; single source of truth |
| D-13 | CLI framework: Clap (derive API) | Ditetapkan; de facto standard untuk Rust CLI |
| D-14 | Mode non-interactive untuk CI/script: Ya, sebagai mode utama | Ditetapkan; konsisten dengan D-10 |
| D-15 | Template versioning: mengikuti CLI version (monolithic) | Ditetapkan untuk MVP; versi awal 0.1.0 |

## Keputusan scope MVP

| ID | Keputusan | Alasan |
|---|---|---|
| D-16 | REST API template: skip untuk MVP | Tidak required untuk validate generator; masuk Phase 4 (T-041) |
| D-17 | Database template: skip untuk MVP | Complexity tinggi; tidak ada di MVP requirements |
| D-18 | Interactive mode: skip untuk MVP | Non-interactive cukup; interactive masuk Phase 3 (T-031) |

## Detail keputusan teknis

### D-06: Nama final proyek
**Keputusan:** `rust-project-init`

**Alasan:**
- Deskriptif dan jelas menggambarkan fungsi
- Konsisten dengan naming convention ekosistem Rust
- Mudah ditemukan dalam pencarian
- Dapat diubah sebelum publikasi crates.io jika diperlukan

**Trade-off:** Nama cukup panjang untuk typing, tetapi clarity > brevity untuk infrastructure tool.

---

### D-07: Lisensi
**Keputusan:** MIT OR Apache-2.0 (dual license)

**Alasan:**
- Standar de facto untuk 90%+ top Rust crates (Cargo, Clap, Tokio, Serde)
- Memberikan fleksibilitas maksimal untuk downstream users
- MIT: sederhana dan permisif
- Apache-2.0: proteksi patent grant eksplisit untuk enterprise users

**Implementasi:**
```toml
[package]
license = "MIT OR Apache-2.0"
```

**Files:** LICENSE-MIT dan LICENSE-APACHE di root repository

---

### D-08: MSRV (Minimum Supported Rust Version)
**Keputusan:** 1.70.0 (released May 2023)

**Alasan:**
- Sudah mature (1.5+ tahun)
- Fitur penting: OnceCell stable, improved error messages
- Cargo workspace inheritance stable
- Kebanyakan users sudah di versi ini atau lebih baru
- Balance antara modern features dan backward compatibility

**Update policy:** Bump MSRV hanya untuk minor version bump; dokumentasikan di CHANGELOG.

---

### D-09: OS yang didukung
**Keputusan:** Linux, macOS, Windows

**Alasan:**
- Coverage 99%+ desktop dan server users
- Rust standard library (`std::path`, `std::fs`) sudah abstracts differences
- Project generator tidak butuh OS-specific features kompleks
- Professional tool expectation
- CI di GitHub Actions gratis untuk 3 OS

**Implementation requirement:** 
- Gunakan `std::path::PathBuf` untuk semua path operations
- Hindari manual string concatenation untuk paths
- Testing di 3 platform via CI

---

### D-10: CLI approach untuk MVP
**Keputusan:** Non-interactive (argument-based)

**Alasan:**
- Mudah diimplementasikan dan ditest
- Cocok untuk automation, CI/CD, scripting
- Deterministic dan reproducible
- Foundation solid untuk add interactive mode di Phase 3 (T-031)

**Example usage:**
```bash
rust-project-init --name my-app --template basic --path ./my-app
rust-project-init --help
```

**Trade-off:** Kurang user-friendly untuk pemula, tetapi testability dan automation lebih prioritas untuk MVP.

---

### D-11: Template format
**Keputusan:** File statis + placeholder manual (string replacement)

**Alasan:**
- Zero dependency untuk template engine
- Transparent dan mudah di-debug
- Mudah dipahami kontributor
- Cukup untuk MVP (hanya placeholder `{{project_name}}`)
- Dapat migrate ke template engine nanti jika dibutuhkan

**Implementation:**
```rust
let content = template_content.replace("{{project_name}}", &project_name);
```

**Supported placeholders untuk MVP:** `{{project_name}}`

**Migration path:** Jika future templates butuh conditional logic, introduce TinyTemplate atau MiniJinja.

---

### D-12: GitHub template strategy
**Keputusan:** Monorepo dengan folder `templates/`

**Struktur:**
```
rust-project-init/
├── crates/
│   ├── rust-project-init-cli/
│   └── rust-project-init-core/
├── templates/
│   ├── basic/
│   ├── cli/           (Phase 4)
│   └── rest-api/      (Phase 4)
└── ...
```

**Alasan:**
- Single source of truth
- Atomic commits untuk CLI + template changes
- Easier testing (templates in-tree)
- Simpler CI
- Version sync automatic
- Konsisten dengan PROJECT_SPEC.md requirement: "CLI dan template harus konsisten"

**GitHub Template Repository strategy:** 
- Evaluate di Phase 5 (T-050)
- Untuk MVP: dokumentasikan cara clone + use template folder

---

### D-13: CLI framework
**Keputusan:** Clap v4 (derive API)

**Alasan:**
- De facto standard untuk Rust CLI (Cargo, rustup menggunakan Clap)
- Derive API type-safe dan ergonomic
- Excellent error messages dan help generation
- Shell completion generation built-in
- Mature dan actively maintained

**Dependency:**
```toml
clap = { version = "4.5", features = ["derive"] }
```

**Trade-off:** Compile time ~20-30s, tetapi benefit (type safety, help generation, ergonomics) worth it.

---

### D-14: Mode non-interactive untuk CI/script
**Keputusan:** Ya, sebagai mode utama MVP

**Alasan:**
- Konsisten dengan D-10 (non-interactive approach)
- Critical untuk testing dan validation
- Professional tool requirement
- Automation-friendly

**Use cases:**
```bash
# CI/CD pipeline
rust-project-init --name "$PROJECT" --template basic --path ./output

# Makefile
init-project:
    rust-project-init --name myapp --template basic
```

---

### D-15: Template versioning
**Keputusan:** Template version = CLI version (monolithic versioning)

**Spesifikasi:**
- Semua template mengikuti versi CLI untuk MVP
- Versi awal: 0.1.0
- Reproducibility: gunakan CLI version yang sama
- Independent template versioning dievaluasi post-MVP

**Alasan:**
- Simplest versioning story
- Natural fit dengan monorepo strategy (D-12)
- Clear: "rust-project-init v0.1.0 generates templates as of v0.1.0"
- Atomic releases

**Documentation:**
```
Reproducibility: To reproduce template generation, use the same 
rust-project-init version via:
  cargo install rust-project-init --version 0.1.0
```

---

### D-16: REST API template scope
**Keputusan:** Skip untuk MVP

**Alasan:**
- MVP requirement hanya butuh template `basic` (PROJECT_SPEC.md section 10)
- REST API tidak memvalidasi generator functionality yang berbeda
- Phase 4 (T-041) sudah explicitly plan REST API template
- Focus effort pada core generator quality

**Post-MVP:** Evaluate Axum vs Actix Web vs both di Phase 4.

---

### D-17: Database template scope
**Keputusan:** Skip untuk MVP

**Alasan:**
- Tidak ada di MVP requirements (PROJECT_SPEC.md)
- Complexity tinggi (migrations, connection pool, testing dengan external service)
- Tidak memvalidasi core generator functionality yang unik

**Post-MVP:** Jika add, mulai dengan SQLite (embedded, easier testing).

---

### D-18: Interactive mode scope
**Keputusan:** Skip untuk MVP

**Alasan:**
- Non-interactive sudah cukup untuk MVP (D-10)
- Interactive mode explicitly planned untuk Phase 3 (T-031)
- Testing complexity tinggi
- Foundation non-interactive lebih solid

**Phase 3:** Add interactive dengan dialoguer atau inquire.

---

## Aturan

- Keputusan D-06 sampai D-18 adalah final untuk MVP.
- Keputusan dapat direvisi post-MVP berdasarkan feedback dan kebutuhan.
- Breaking changes terhadap keputusan core (D-06 sampai D-15) harus melalui major version bump.
- Scope decisions (D-16 sampai D-18) dapat ditambahkan tanpa breaking changes.
