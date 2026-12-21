# Launchy

Launchy est un lanceur de jeux Linux et Windows construit avec Rust, GTK 4 et libadwaita. Il réuni les exécutables locaux dans une bibliothèque, télécharge des manifests depuis `games.launchy.vynora.fr`, personnalise son onboarding avec un wallpaper et surveille les jeux avec Launchy GameCheck.

## Fonctionnalités

- Bibliothèque locale persistante avec favoris et temps de jeu.
- Lancement direct d’exécutables, sans passer par un shell.
- Téléchargement depuis `https://games.launchy.vynora.fr/game/:id` avec contrôle de taille et de SHA-256.
- Onboarding avec dossier de bibliothèque et wallpaper local.
- Interface GTK 4 et libadwaita avec ressources SVG embarquées.
- GameCheck en Rust pour la classification des diagnostics et l’arrêt contrôlé du jeu.
- Site vitrine statique sans framework ni ressource externe.

## Arborescence

```text
crates/
  launchy/          Application GTK et libadwaita
  launchy-core/     Configuration, catalogue, exécutables et téléchargements
  launchy-gamecheck/ Surveillance et réponse aux diagnostics
website/            Site statique et tests de cohérence
docs/               Architecture, installation et guides utilisateur
scripts/            Vérifications et compilations
```

Les polices ne sont pas embarquées. L’interface utilise la pile système `system-ui`, `Cantarell`, `Noto Sans`, `Segoe UI`, sans police externe à installer.

## Démarrage rapide sous Arch Linux

```bash
sudo pacman -S --needed base-devel pkgconf gtk4 libadwaita librsvg rustup
rustup default stable
cargo build --workspace
cargo run -p launchy
```

Le guide complet se trouve dans [docs/development/setup-arch.md](docs/development/setup-arch.md).

## Vérifications

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node --test website/tests/site.test.mjs
```

## Site

```bash
python3 -m http.server 8080 --bind 127.0.0.1 --directory website
```

Ouvrir `http://127.0.0.1:8080`.

## Statut

La version 0.1.0 concentre l’application, le catalogue local, le téléchargement vérifié, GameCheck et le site. Le CDN et le dépôt distant de paquets de jeux restent une évolution séparée.
