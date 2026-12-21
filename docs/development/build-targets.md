# Compilation Windows et macOS

GTK 4 et libadwaita sont des dépendances système natives. Les crates Rust ne les compilent pas depuis leur code source.

## Linux natif

```bash
rustup target add x86_64-unknown-linux-gnu
cargo build --release --workspace --target x86_64-unknown-linux-gnu
```

## Windows avec MSYS2 UCRT64

Ouvrir le terminal **MSYS2 UCRT64**, puis :

```bash
pacman -S --needed mingw-w64-ucrt-x86_64-gcc \
  mingw-w64-ucrt-x86_64-pkgconf \
  mingw-w64-ucrt-x86_64-gtk4 \
  mingw-w64-ucrt-x86_64-libadwaita \
  mingw-w64-ucrt-x86_64-librsvg \
  mingw-w64-ucrt-x86_64-rust
cargo build --release --workspace
```

Pour une compilation croisée depuis Arch, il faut une chaîne MinGW-w64 contenant GTK 4 et libadwaita et configurer `PKG_CONFIG_PATH` vers cette chaîne. La compilation native MSYS2 est recommandée pour éviter les conflits de liens.

## macOS avec Homebrew

```bash
brew install gtk4 libadwaita librsvg pkg-config rustup
rustup default stable
cargo build --release --workspace
```

Sur Apple Silicon, ajouter si nécessaire :

```bash
rustup target add aarch64-apple-darwin
cargo build --release --workspace --target aarch64-apple-darwin
```

La présence de `libadwaita` dans Homebrew dépend de la version du tap. Si le paquet est absent, utiliser un environnement GTK/libadwaita natif plutôt que de contourner les vérifications de liaison.

## GameCheck

Le module UNIX couvre Linux et macOS. Le module Windows utilise `tasklist` et `taskkill`. Les tests de processus utilisent un contrôleur factice et ne nécessitent pas de tuer un vrai processus.
