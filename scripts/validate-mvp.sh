#!/usr/bin/env bash
# Validation script for rust-project-init MVP
# Run this script after installing Rust toolchain

set -e

echo "=== rust-project-init MVP Validation ==="
echo ""

# Check Rust toolchain
echo "1. Checking Rust toolchain..."
rustc --version
cargo --version
echo "✓ Rust toolchain available"
echo ""

# Build workspace
echo "2. Building workspace..."
cargo build --workspace
echo "✓ Workspace builds successfully"
echo ""

# Run tests
echo "3. Running tests..."
cargo test --workspace
echo "✓ All tests pass"
echo ""

# Run clippy
echo "4. Running clippy..."
cargo clippy --workspace --all-targets -- -D warnings
echo "✓ No clippy warnings"
echo ""

# Check formatting
echo "5. Checking code formatting..."
cargo fmt --check
echo "✓ Code is properly formatted"
echo ""

# Generate a test project
echo "6. Generating test project..."
TEST_DIR=$(mktemp -d)
cargo run --bin rust-project-init -- generate --name test_project --template basic --path "$TEST_DIR/test_project"
echo "✓ Test project generated"
echo ""

# Validate generated project
echo "7. Validating generated project..."
cd "$TEST_DIR/test_project"
cargo metadata --format-version 1 > /dev/null
echo "✓ Generated project has valid Cargo.toml"

cargo check
echo "✓ Generated project passes cargo check"

cargo test
echo "✓ Generated project passes cargo test"

cargo build --release
echo "✓ Generated project builds in release mode"
echo ""

# Cleanup
cd -
rm -rf "$TEST_DIR"
echo "✓ Cleanup complete"
echo ""

echo "=== ALL VALIDATIONS PASSED ==="
echo ""
echo "MVP is ready for:"
echo "  - Local installation: cargo install --path crates/rust-project-init-cli"
echo "  - Publishing to crates.io (requires maintainer approval)"
echo "  - GitHub release creation"
