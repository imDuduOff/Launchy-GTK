#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
./packaging/linux/build.sh
sudo cp -R dist/usr/. /usr/
sudo desktop-file-validate /usr/share/applications/launchy.desktop || true
