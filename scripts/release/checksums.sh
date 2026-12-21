#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
find dist -maxdepth 1 -type f -name '*.tar.gz' -print0 | sort -z | xargs -0 sha256sum > dist/SHA256SUMS
