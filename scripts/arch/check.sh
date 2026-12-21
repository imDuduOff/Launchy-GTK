#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo fmt --all -- --check
cargo test --workspace --exclude launchy-gtk
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace
