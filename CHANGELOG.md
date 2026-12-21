# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2024-12-21

### Added - Template Expansion
- **6 new templates** for different project types and architectures:
  - `cli` - Command-line application with Clap argument parsing
  - `library` - Rust library crate with public API and doc tests
  - `rest-api` - REST API server with Axum framework
  - `workspace` - Multi-crate Cargo workspace
  - `clean-architecture` - Layered architecture (domain/application/infrastructure)
  - `modular-monolith` - Domain-based modular structure
- Template documentation for all templates in `templates/<name>/TEMPLATE.md`
- Template-specific preview in dry-run mode
- Complete project structures with proper dependencies
- Working examples for each template

### Changed
- Preview function now shows template-specific file structures
- Updated README with all 7 available templates
- Enhanced template registry with descriptions

### Technical
- 6 new template generator functions in core
- Template-specific Cargo.toml with appropriate dependencies
- Multi-file project generation (workspace, clean-architecture, modular-monolith)
- Proper module structure for layered templates

### Templates Details
- **CLI**: clap 4.5 + anyhow, subcommand structure
- **Library**: Pure stdlib, doc tests, public API
- **REST API**: Axum 0.7 + tokio + serde, health check endpoint
- **Workspace**: 2 crates (core lib + cli binary), shared dependencies
- **Clean Architecture**: 3 layers with dependency inversion
- **Modular Monolith**: 2 domain modules (users, orders) with services

## [0.2.0] - 2024-12-21

### Added - Better CLI Experience
- **Interactive mode** (`rust-project-init new`) with guided prompts
  - Project name input with validation
  - Template selection menu
  - Destination path with smart defaults
  - Confirmation before generation
- **Dry-run mode** (`--dry-run`) to preview project structure without creating files
- **Template info** command (`rust-project-init info <template>`) for detailed template information
- **Preview** functionality showing file structure before generation
- **Force mode** (`--force`) to overwrite existing destinations
- Enhanced error messages with helpful suggestions and tips
- Colorful terminal output using console and dialoguer
- Better help text with usage examples
- Short argument aliases (`-n`, `-t`, `-p`, `-f`)

### Changed
- Improved `list` command with better formatting and usage examples
- Enhanced error handling with context-specific help messages
- Better validation messages for project names
- Destination conflict handling moved to CLI layer for force mode support
- Updated README with comprehensive command reference
- Version bumped to 0.2.0

### Dependencies
- Added `dialoguer` 0.11 for interactive prompts
- Added `console` 0.15 for terminal formatting

### Technical
- Refactored CLI into modules: `interactive`, `preview`, `error`
- Separated validation logic for better UX control
- Added comprehensive examples in `--help` output

## [0.1.0] - 2024-12-21

Initial MVP release.

### Added
- Core generator with template discovery and validation
- Basic template (Cargo.toml, main.rs, README.md, .gitignore)
- Non-interactive CLI with `generate` and `list` commands
- Project name validation following Cargo package rules
- Destination safety checks (prevent overwriting existing files)
- Comprehensive unit tests for core functionality
- Cross-platform support (Linux, macOS, Windows)
- Dual license (MIT OR Apache-2.0)
- Complete documentation (README, ARCHITECTURE, DECISIONS, CONTRIBUTING)
- Validation script for MVP acceptance criteria

### Technical Decisions
- CLI framework: Clap v4 (derive API)
- Template format: Static files with simple string replacement
- MSRV: Rust 1.70.0
- Monorepo with 2 crates: core and cli
- Monolithic versioning (templates follow CLI version)

### Implementation Status
- Phase 0: Complete (T-000, T-001)
- Phase 1: Complete (T-010, T-011)
- Phase 2: Complete (T-020, T-021, T-022, T-023)
- Phase 3: Complete (T-030)

[Unreleased]: https://github.com/yourusername/rust-project-init/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/yourusername/rust-project-init/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/yourusername/rust-project-init/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/yourusername/rust-project-init/releases/tag/v0.1.0
