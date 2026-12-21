#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo build --release -p launchy-gtk -p launchy-cli -p launchy-gamecheck
