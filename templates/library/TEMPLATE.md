# Template: library

## Tujuan

Template `library` menghasilkan Rust library crate dengan public API dan documentation examples.

## Cocok untuk

- Reusable libraries
- Shared utilities
- API clients
- Framework components

## Tidak cocok untuk

- Binary applications
- Command-line tools
- Standalone executables

## Struktur yang dihasilkan

```
project-name/
├── Cargo.toml
├── README.md
├── .gitignore
└── src/
    └── lib.rs
```

## Dependencies

Tidak ada runtime dependencies (pure stdlib).

## Features

- Public API dengan documentation
- Doc tests dalam comments
- Unit tests
- Example functions
- Cargo doc compatible

## Cara menggunakan

```bash
rust-project-init generate --name my_lib --template library
cd my_lib
cargo doc --open
cargo test
```

## Validasi

Generated project harus:
- Lolos `cargo check`
- Lolos `cargo test`
- Lolos `cargo doc`
- Doc tests pass
- No warnings pada `cargo clippy`

## Best Practices

- Semua public items harus didokumentasikan
- Provide examples dalam doc comments
- Write comprehensive tests
- Follow Rust API guidelines
