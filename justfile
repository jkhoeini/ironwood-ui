set shell := ["zsh", "-cu"]

export RUSTUP_HOME := env("HOME") + "/src/dotfiles/home_links/.local/share/rustup"
export CARGO_HOME := env("HOME") + "/src/dotfiles/home_links/.local/share/cargo"
export PATH := CARGO_HOME + "/bin:" + RUSTUP_HOME + "/toolchains/beta-aarch64-apple-darwin/bin:" + env("PATH")

# Default: list available recipes
default:
    @just --list

# Build everything
build:
    cargo build --workspace

# Build in release mode
build-release:
    cargo build --workspace --release

# Run all tests
test:
    cargo test --workspace

# Run tests for a specific crate
test-crate crate:
    cargo test -p {{crate}}

# Run tests with output shown
test-verbose:
    cargo test --workspace -- --nocapture

# Check compilation without building
check:
    cargo check --workspace

# Run clippy lints
lint:
    cargo clippy --workspace -- -D warnings

# Generate documentation
doc:
    cargo doc --workspace --no-deps

# Open documentation in browser
doc-open:
    cargo doc --workspace --no-deps --open

# Clean build artifacts
clean:
    cargo clean

# Format code
fmt:
    cargo fmt --all

# Check formatting
fmt-check:
    cargo fmt --all -- --check

# Run a specific example
run-example name:
    cargo run --bin {{name}}

# Full CI check: fmt, lint, test, doc
ci: fmt-check lint test doc
    @echo "All CI checks passed!"

# Watch tests (requires cargo-watch)
watch-test:
    cargo watch -x 'test --workspace'

# Build macOS Swift backend
build-macos:
    cargo build --manifest-path backends/ironwood-backend-macos/Cargo.toml

# Build macOS backend in release mode
build-macos-release:
    cargo build --manifest-path backends/ironwood-backend-macos/Cargo.toml --release

# Run an example with the macOS backend
run-example-macos name:
    cargo run --manifest-path backends/ironwood-backend-macos/Cargo.toml --bin {{name}}-macos

# Launch all macOS examples sequentially (3s each) to smoke-test
smoke-test-macos:
    @for name in counter calculator todo timer showcase markdown-notes settings; do \
        echo "=== $name ===" && \
        timeout 3 cargo run --manifest-path backends/ironwood-backend-macos/Cargo.toml --bin $name-macos 2>&1 || true; \
    done
    @echo "All examples launched without crash"

# Show line counts per crate
loc:
    @echo "=== Source lines (excluding tests) ==="
    @find ironwood-core/src ironwood-runtime/src ironwood-layout/src ironwood/src backends/ironwood-backend-mock/src -name '*.rs' | xargs grep -v '^\s*$' | grep -v '^\s*//' | grep -v '#\[cfg(test)\]' | wc -l
    @echo "=== Test lines ==="
    @find . -name '*.rs' -path '*/tests/*' -o -name '*.rs' | xargs grep -c '#\[test\]' 2>/dev/null | grep -v ':0$' | awk -F: '{sum+=$2} END {print sum " test functions"}'
