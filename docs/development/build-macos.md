# Build macOS

```bash
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
brew install gtk+4 pkg-config
cargo build --release -p launchy-gtk -p launchy-cli -p launchy-gamecheck
```

GTK4 doit être disponible via Homebrew et pkg-config avant la compilation du crate graphique.
