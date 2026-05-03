#!/usr/bin/env bash
set -euo pipefail

echo "[pre-commit] running formatter check..."
cargo fmt --all -- --check

echo "[pre-commit] running linter check..."
cargo clippy --all-targets --all-features -- -D warnings
