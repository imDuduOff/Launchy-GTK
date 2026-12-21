# Installation sous Arch Linux

## Dépendances système

```bash
sudo pacman -S --needed base-devel pkgconf gtk4 libadwaita librsvg rust
```

Pour utiliser rustup à la place du paquet `rust` :

```bash
sudo pacman -S --needed base-devel pkgconf gtk4 libadwaita librsvg rustup
rustup default stable
```

Vérifiez les versions :

```bash
rustc --version
cargo --version
pkg-config --modversion gtk4 libadwaita
```

## Compilation

```bash
git clone https://github.com/imDuduOff/Launchy-GTK.git
cd Launchy-GTK
cargo build --workspace
cargo run -p launchy
```

Compiler en mode release :

```bash
cargo build --release -p launchy -p launchy-gamecheck
```

Installer les deux exécutables pour l’utilisateur courant :

```bash
cargo install --path crates/launchy --locked
cargo install --path crates/launchy-gamecheck --locked
```

Le binaire `launchy-gamecheck` doit être présent à côté de `launchy` ou dans le `PATH` pour que la surveillance démarre avec un jeu.

## Vérifications

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node --test website/tests/site.test.mjs
```

Pour prévisualiser le site uniquement en loopback :

```bash
python3 -m http.server 8080 --bind 127.0.0.1 --directory website
```
