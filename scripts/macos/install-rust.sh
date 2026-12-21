#!/usr/bin/env bash
set -euo pipefail
xcode-select --install || true
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
brew install gtk+4 pkg-config
