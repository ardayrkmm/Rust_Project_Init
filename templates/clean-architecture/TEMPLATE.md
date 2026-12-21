# Template: clean-architecture

## Tujuan

Template `clean-architecture` menghasilkan aplikasi dengan layered architecture mengikuti Clean Architecture principles.

## Cocok untuk

- Business-critical applications
- Complex domain logic
- Long-term maintainability
- Testable architecture
- Domain-driven design

## Tidak cocok untuk

- Simple CRUD applications
- Quick prototypes
- Scripts dan utilities
- Learning projects (too complex)

## Struktur yang dihasilkan

```
project-name/
├── Cargo.toml
├── README.md
├── .gitignore
└── src/
    ├── domain/
    │   ├── mod.rs
    │   ├── entities.rs
    │   └── repositories.rs
    ├── application/
    │   ├── mod.rs
    │   └── use_cases.rs
    ├── infrastructure/
    │   ├── mod.rs
    │   └── repositories.rs
    └── main.rs
```

## Dependencies

- **anyhow 1.0** - Error handling
- **async-trait 0.1** - Async trait support
- **tokio 1** - Async runtime

## Layers

### Domain Layer
- Business entities
- Repository interfaces
- Domain logic
- No external dependencies

### Application Layer
- Use cases
- Application services
- Orchestrates domain logic
- Depends only on domain

### Infrastructure Layer
- Repository implementations
- External API clients
- Database adapters
- Depends on domain interfaces

## Dependency Rule

```
Infrastructure → Application → Domain
```

Dependencies point **inward**. Domain has zero dependencies on outer layers.

## Cara menggunakan

```bash
rust-project-init generate --name my_app --template clean-architecture
cd my_app
cargo run
cargo test
```

## Validasi

Generated project harus:
- Lolos `cargo check`
- Lolos `cargo test`
- Dependency rule terpenuhi
- Domain layer tidak import infrastructure
- Use cases dapat di-unit test dengan mock repositories

## Best Practices

- Keep domain pure (no external crates)
- Define interfaces di domain layer
- Implement interfaces di infrastructure
- Use dependency injection
- Write tests untuk each layer
