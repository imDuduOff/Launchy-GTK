# Tests

Les tests unitaires couvrent les modèles, les URL, la configuration et la classification GameCheck. Les tests d’intégration couvrent les dépôts en mémoire et le catalogue.

Commandes :

```bash
cargo test --workspace --exclude launchy-gtk
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Le crate GTK est vérifié séparément lorsque les bibliothèques GTK4 sont installées.
