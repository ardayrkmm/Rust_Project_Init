# rust-project-init

Generate Rust project templates with consistent structure and best practices.

> Status: MVP v0.1.0 — Basic template available, CLI functional, tested on Windows/Linux/macOS

## Tujuan

Membantu developer membuat proyek Rust baru dengan struktur yang konsisten, dapat dipahami, dan dapat dikompilasi langsung. Proyek ini menyediakan:

1. **CLI generator** untuk menghasilkan project dari command line
2. **Template repository** (planned Phase 5) untuk GitHub template workflow

## Quick Start

### Installation

**Prerequisites:**
- Rust 1.70.0 or newer
- Cargo

**From source:**
```bash
git clone https://github.com/yourusername/rust-project-init.git
cd rust-project-init
cargo install --path crates/rust-project-init-cli
```

### Usage

**List available templates:**
```bash
rust-project-init list
```

**Generate a new project:**
```bash
rust-project-init generate --name my_app --template basic --path ./my_app
cd my_app
cargo check
```

**Get help:**
```bash
rust-project-init --help
rust-project-init generate --help
```

## Available Templates

| Template | Status | Description |
|----------|--------|-------------|
| `basic` | ✓ Available | Minimal Rust application with main.rs and Cargo.toml |
| `cli` | Planned (Phase 4) | CLI application with argument parsing |
| `rest-api` | Planned (Phase 4) | REST API with Axum |
| `library` | Planned (Phase 4) | Rust library crate |

See [templates/basic/TEMPLATE.md](templates/basic/TEMPLATE.md) for detailed documentation of the basic template.

## Features

**MVP v0.1.0:**
- ✓ Generate basic Rust projects
- ✓ Project name validation (Cargo package rules)
- ✓ Safe destination checking (won't overwrite existing files)
- ✓ Generated projects pass `cargo check` and `cargo test`
- ✓ Cross-platform (Linux, macOS, Windows)
- ✓ Non-interactive CLI (automation-friendly)

**Planned (Post-MVP):**
- Interactive mode with prompts (Phase 3)
- Additional templates: CLI, REST API, library (Phase 4)
- GitHub Template Repository integration (Phase 5)

## Project Structure

```
rust-project-init/
├── crates/
│   ├── rust-project-init-cli/    # CLI binary
│   └── rust-project-init-core/   # Core generator logic
├── templates/
│   └── basic/                    # Basic template documentation
├── docs/                         # Additional documentation
├── AGENTS.md                     # Development guidelines
├── ARCHITECTURE.md               # Architecture decisions
├── DECISIONS.md                  # Technical decisions log
├── PROJECT_SPEC.md               # Requirements specification
├── TASKS.md                      # Implementation roadmap
└── README.md                     # This file
```

## Development

**Build:**
```bash
cargo build
```

**Run tests:**
```bash
cargo test --workspace
```

**Run CLI locally:**
```bash
cargo run --bin rust-project-init -- generate --name test_app --template basic
```

**Format and lint:**
```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Technical Decisions

Key decisions for MVP:
- **CLI Framework:** Clap v4 (derive API)
- **Template Format:** Static files with simple string replacement
- **Versioning:** Template versions follow CLI version (monolithic)
- **MSRV:** Rust 1.70.0
- **License:** MIT OR Apache-2.0 (dual license)
- **OS Support:** Linux, macOS, Windows

See [DECISIONS.md](DECISIONS.md) for complete technical decisions and rationale.

## Documentation

- [PROJECT_SPEC.md](PROJECT_SPEC.md) — Requirements and MVP criteria
- [ARCHITECTURE.md](ARCHITECTURE.md) — Component design and data flow
- [DECISIONS.md](DECISIONS.md) — Technical decisions with trade-offs
- [TASKS.md](TASKS.md) — Implementation phases and progress
- [AGENTS.md](AGENTS.md) — Development workflow and rules

## Contributing

(Documentation planned for Phase 6 — T-061)

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Status

**Current Phase:** Phase 2 (Core generator implementation)

**MVP Progress:**
- [x] Phase 0: Repository discovery and decisions (T-000, T-001)
- [ ] Phase 1: Minimal workspace and first template (T-010, T-011)
- [ ] Phase 2: Core generator (T-020–T-023)
- [ ] Phase 3: CLI (T-030–T-031)
- [ ] Phase 4: More templates (T-040–T-043)
- [ ] Phase 5: GitHub templates (T-050–T-051)
- [ ] Phase 6: Quality, docs, release (T-060–T-062)

See [TASKS.md](TASKS.md) for detailed task breakdown and Definition of Done for each task.

## Minimum Supported Rust Version (MSRV)

Rust 1.70.0 or newer.

## Acknowledgments

Generated and developed with the assistance of AI coding tools and following Rust ecosystem best practices.
