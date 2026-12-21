# Template: workspace

## Tujuan

Template `workspace` menghasilkan Cargo workspace dengan multiple crates.

## Cocok untuk

- Multi-crate projects
- Monorepos
- Shared dependencies
- Library + CLI combinations

## Tidak cocok untuk

- Simple single-crate projects
- Quick prototypes
- Learning projects

## Struktur yang dihasilkan

```
project-name/
├── Cargo.toml (workspace)
├── README.md
├── .gitignore
└── crates/
    ├── core/
    │   ├── Cargo.toml
    │   └── src/
    │       └── lib.rs
    └── cli/
        ├── Cargo.toml
        └── src/
            └── main.rs
```

## Features

- Workspace dependencies management
- Shared version and edition
- Internal crate dependencies
- Build all crates together

## Dependencies

- **anyhow 1.0** (workspace-level)

## Cara menggunakan

```bash
rust-project-init generate --name my_workspace --template workspace
cd my_workspace
cargo build --workspace
cargo run -p my_workspace
cargo test --workspace
```

## Validasi

Generated project harus:
- Lolos `cargo check --workspace`
- Lolos `cargo test --workspace`
- Lolos `cargo build --workspace`
- Internal dependencies resolve correctly
- CLI dapat menggunakan core library

## Best Practices

- Keep workspace.dependencies untuk shared deps
- Use workspace.package untuk shared metadata
- Build dan test semua crates together
- Document inter-crate dependencies
