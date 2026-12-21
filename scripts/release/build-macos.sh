#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"
target="${1:-aarch64-apple-darwin}"
rustup target add "$target"
cargo build --release --workspace --target "$target"
