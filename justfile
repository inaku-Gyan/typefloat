[default]
help:
    @just --list

# Build the library
build:
    cargo build --locked

# Run tests, including doctests
test:
    cargo test --locked

# Apply Rust formatting
fmt:
    cargo fmt --all

# Run Clippy with warnings denied
lint:
    cargo clippy --locked --all-targets -- -D warnings

# Generate API documentation
doc:
    cargo doc --locked --no-deps

# Check formatting, lint, and test
check: && lint test
    cargo fmt --all --check
