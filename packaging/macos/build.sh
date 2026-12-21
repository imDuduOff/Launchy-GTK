#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo build --release --locked -p launchy-gtk -p launchy-cli -p launchy-gamecheck
mkdir -p dist/Launchy.app/Contents/MacOS dist/Launchy.app/Contents/Resources
cp target/release/launchy dist/Launchy.app/Contents/MacOS/launchy
cp packaging/macos/Info.plist dist/Launchy.app/Contents/Info.plist
cp -R assets/icons dist/Launchy.app/Contents/Resources/icons
cp -R assets/wallpapers dist/Launchy.app/Contents/Resources/wallpapers
