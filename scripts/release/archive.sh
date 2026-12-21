#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p dist
cargo build --release --locked -p launchy-gtk -p launchy-cli -p launchy-gamecheck
tar -czf "dist/launchy-$(date +%Y%m%d).tar.gz" target/release/launchy target/release/launchy-cli target/release/launchy-gamecheck assets
