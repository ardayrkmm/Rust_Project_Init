# Template: modular-monolith

## Tujuan

Template `modular-monolith` menghasilkan aplikasi monolithic dengan pemisahan modul berdasarkan domain.

## Cocok untuk

- Growing applications
- Domain-driven design
- Modular codebase
- Clear boundaries
- Team-based development

## Tidak cocok untuk

- Microservices (use workspace instead)
- Simple single-purpose apps
- Quick prototypes

## Struktur yang dihasilkan

```
project-name/
├── Cargo.toml
├── README.md
├── .gitignore
└── src/
    ├── users/
    │   ├── mod.rs
    │   ├── domain.rs
    │   └── service.rs
    ├── orders/
    │   ├── mod.rs
    │   ├── domain.rs
    │   └── service.rs
    └── main.rs
```

## Dependencies

- **anyhow 1.0** - Error handling

## Module Structure

Setiap modul memiliki:
- **domain.rs** - Domain models
- **service.rs** - Business logic
- **mod.rs** - Public interface

## Module Guidelines

- Each module is self-contained
- Modules communicate via public interfaces
- Avoid circular dependencies
- Keep module boundaries clear
- One module = one domain concern

## Cara menggunakan

```bash
rust-project-init generate --name my_app --template modular-monolith
cd my_app
cargo run
cargo test
```

## Validasi

Generated project harus:
- Lolos `cargo check`
- Lolos `cargo test`
- No circular dependencies
- Each module independently testable
- Clear public APIs

## Adding New Modules

1. Create new directory under `src/`
2. Add `mod.rs` with:
   ```rust
   pub mod domain;
   pub mod service;
   pub use service::MyService;
   ```
3. Create `domain.rs` with models
4. Create `service.rs` with logic
5. Add `mod my_module;` in `main.rs`

## Best Practices

- Keep modules independent
- Communicate through well-defined interfaces
- Each module should be extractable to separate crate
- Avoid cross-module imports
- Document module boundaries
