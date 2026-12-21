# Contributing to rust-project-init

Thank you for considering contributing to rust-project-init!

## Development Setup

### Prerequisites

- Rust 1.70.0 or newer
- Git
- A text editor or IDE with Rust support

### Clone and Build

```bash
git clone https://github.com/yourusername/rust-project-init.git
cd rust-project-init
cargo build
cargo test
```

### Project Structure

```
rust-project-init/
├── crates/
│   ├── rust-project-init-cli/    # CLI binary
│   └── rust-project-init-core/   # Core generator logic
├── templates/                    # Template documentation
├── scripts/                      # Validation and utility scripts
└── docs/                         # Additional documentation
```

## Workflow

### Before Making Changes

1. Read the relevant documentation:
   - `AGENTS.md` — Development guidelines
   - `PROJECT_SPEC.md` — Requirements
   - `ARCHITECTURE.md` — Design decisions
   - `DECISIONS.md` — Technical choices

2. Check `TASKS.md` for planned work
3. Open an issue to discuss non-trivial changes

### Making Changes

1. Create a feature branch:
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. Make your changes following the code style
3. Add tests for new functionality
4. Run validation:
   ```bash
   cargo fmt
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```

5. Update documentation if needed
6. Commit with clear messages

### Code Style

- Follow Rust standard style (enforced by `rustfmt`)
- Write idiomatic Rust
- Prefer simple solutions over clever ones
- Add comments for non-obvious logic
- Write tests for new functionality

### Testing

- Unit tests in the same file as the code
- Integration tests in `tests/` directories
- Use `tempfile` for filesystem testing
- Test both success and error cases

### Pull Requests

1. Push your branch to GitHub
2. Open a pull request with:
   - Clear title and description
   - Link to related issue
   - Summary of changes
   - Testing performed

3. Address review feedback
4. Wait for approval and merge

## Adding Templates

See `.agents/skills/rust-template-authoring/SKILL.md` for template authoring guidelines.

Each template must include:
- Clear purpose and use cases
- Documentation in `templates/<name>/TEMPLATE.md`
- Validation that generated projects compile
- Tests in core generator

## Reporting Issues

### Bug Reports

Include:
- Rust version (`rustc --version`)
- Operating system
- Steps to reproduce
- Expected vs actual behavior
- Error messages (full output)

### Feature Requests

Describe:
- Use case
- Proposed solution
- Alternatives considered
- Impact on existing functionality

## Code of Conduct

- Be respectful and constructive
- Welcome newcomers
- Focus on what is best for the project
- Assume good intentions

## License

By contributing, you agree that your contributions will be licensed under the same terms as the project (MIT OR Apache-2.0).

## Questions?

Open an issue or discussion on GitHub.
