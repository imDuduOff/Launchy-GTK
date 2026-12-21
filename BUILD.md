# Build Launchy

## Arch Linux

```bash
sudo pacman -S --needed rust gtk4 pkgconf git
cargo build --release -p launchy-gtk -p launchy-cli -p launchy-gamecheck
```

## Windows

Installez MSYS2 UCRT avec Rust, GTK4 et pkgconf, puis lancez `scripts/windows/build-windows.ps1`.

## macOS

```bash
xcode-select --install
brew install gtk+4 pkg-config
cargo build --release -p launchy-gtk -p launchy-cli -p launchy-gamecheck
```

Les binaires sont dans `target/release`.
