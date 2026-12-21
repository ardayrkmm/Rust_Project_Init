# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
- Phase 4-6: Planned for future releases

## [0.1.0] - Unreleased (MVP Target)

Initial MVP release.

### Features
- Generate basic Rust projects from CLI
- Template: `basic` (minimal executable)
- Validation: project names and destination paths
- Documentation: usage examples and template guide
- Testing: comprehensive unit test coverage

### Not Included in MVP
- Interactive mode (planned Phase 3)
- Additional templates: cli, rest-api, library (planned Phase 4)
- GitHub Template Repository integration (planned Phase 5)
- crates.io publication (requires maintainer approval)

[Unreleased]: https://github.com/yourusername/rust-project-init/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/yourusername/rust-project-init/releases/tag/v0.1.0
