#!/bin/bash
set -e

echo "Running format check..."
cargo fmt --all -- --check

echo ""
echo "Building project..."
cargo build --all-features

echo ""
echo "Running tests..."
cargo test --all-features

echo ""
echo "✅ All checks passed!"
echo "Note: To run clippy, install via 'rustup component add clippy'"
