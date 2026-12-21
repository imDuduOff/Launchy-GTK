#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo build --release --locked -p launchy-gtk -p launchy-cli -p launchy-gamecheck
install -Dm755 target/release/launchy "dist/usr/bin/launchy"
install -Dm755 target/release/launchy-cli "dist/usr/bin/launchy-cli"
install -Dm755 target/release/launchy-gamecheck "dist/usr/bin/launchy-gamecheck"
install -Dm644 assets/desktop/launchy.desktop "dist/usr/share/applications/launchy.desktop"
install -Dm644 assets/metainfo/fr.launchy.Launchy.metainfo.xml "dist/usr/share/metainfo/fr.launchy.Launchy.metainfo.xml"
install -Dm644 assets/icons/application/logo.svg "dist/usr/share/icons/hicolor/scalable/apps/fr.launchy.Launchy.svg"
