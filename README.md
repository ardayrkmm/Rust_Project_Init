# rust-project-init

Generate Rust project templates with consistent structure and best practices.

> **Version:** 0.3.0 — 7 templates, covering simple to complex architectures

## Features

✨ **Interactive Mode** — Guided project creation with prompts  
🔍 **Dry Run** — Preview project structure before creating files  
📋 **Template Info** — Detailed template documentation  
✅ **Smart Validation** — Helpful error messages and suggestions  
🎨 **Beautiful CLI** — Colorful output and clear formatting  
⚡ **Fast & Safe** — Won't overwrite files without confirmation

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

**Interactive mode (recommended for first-time users):**
```bash
rust-project-init new
```

**Non-interactive with arguments:**
```bash
rust-project-init generate --name my_app --template basic
```

**Preview before creating (dry-run):**
```bash
rust-project-init generate --name my_app --template basic --dry-run
```

**Show template details:**
```bash
rust-project-init info basic
```

**List all templates:**
```bash
rust-project-init list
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
| `cli` | ✓ Available | CLI application with argument parsing and subcommands |
| `library` | ✓ Available | Rust library crate with public API and documentation |
| `rest-api` | ✓ Available | REST API server with Axum, routing, and health checks |
| `workspace` | ✓ Available | Multi-crate workspace with shared dependencies |
| `clean-architecture` | ✓ Available | Layered architecture with domain, application, and infrastructure |
| `modular-monolith` | ✓ Available | Monolithic app with domain-based module separation |

See template documentation in `templates/<template-name>/TEMPLATE.md` for detailed information.

## Command Reference

### `new` (Interactive Mode)
```bash
rust-project-init new
```
Launches interactive wizard with prompts for:
- Project name (with validation)
- Template selection
- Destination path
- Confirmation before generation

### `generate` (Non-Interactive)
```bash
rust-project-init generate [OPTIONS]
```

**Options:**
- `-n, --name <NAME>` — Project name (required)
- `-t, --template <TEMPLATE>` — Template to use (required)
- `-p, --path <PATH>` — Destination path (default: `./<name>`)
- `--dry-run` — Preview without creating files
- `-f, --force` — Overwrite existing destination

**Examples:**
```bash
# Basic usage
rust-project-init generate --name my_app --template basic

# Custom destination
rust-project-init generate -n my_app -t basic -p ./projects/my_app

# Preview only
rust-project-init generate -n my_app -t basic --dry-run

# Force overwrite
rust-project-init generate -n my_app -t basic --force
```

### `list`
```bash
rust-project-init list
```
Display all available templates with descriptions and usage examples.

### `info`
```bash
rust-project-init info <template>
```
Show detailed information about a specific template including:
- Description and use cases
- Generated file structure
- Best practices
- Limitations

**Example:**
```bash
rust-project-init info basic
```

## Features in Detail

### Interactive Mode
- **Guided experience** for new users
- **Validation** at each step
- **Preview** before generation
- **Confirmation** prompt
- **Smart defaults** (destination = project name)

### Dry Run
- Preview exact file structure
- See what will be created
- No filesystem changes
- Perfect for learning or verification

### Error Handling
- Clear error messages
- Helpful suggestions
- Validation feedback
- Recovery instructions

**Example error output:**
```
✗ Error:
  Destination path already exists and is not empty

💡 Tip:
  Use --force to overwrite existing files
  Or choose a different destination with --path
```

## Project Structure

```
rust-project-init/
├── crates/
│   ├── rust-project-init-cli/    # CLI binary
│   └── rust-project-init-core/   # Core generator logic
├── templates/
│   └── basic/                    # Basic template documentation
├── docs/                         # Additional documentation
├── scripts/                      # Validation scripts
└── [documentation files]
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
