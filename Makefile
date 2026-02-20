.PHONY: build release check test clean run install fmt lint

# Default target
build:
	cargo build

# Optimized release binary
release:
	cargo build --release

# Type-check without building
check:
	cargo check

# Run all tests
test:
	cargo test

# Remove build artifacts
clean:
	cargo clean

# Run with default ticker (IBM)
run:
	cargo run

# Install to ~/.cargo/bin
install: release
	cargo install --path .

# Format code
fmt:
	cargo fmt

# Lint with clippy
lint:
	cargo clippy -- -W clippy::pedantic
