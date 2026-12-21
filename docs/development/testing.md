# Tests et contribution

## Commandes

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node --test website/tests/site.test.mjs
```

Les tests du catalogue et de la configuration utilisent des dossiers temporaires. Les tests GameCheck simulent le contrôle de processus. Les tests du site vérifient les références locales, l’absence de ressources distantes et l’absence de dossiers vides.

## Principes

- Garder la logique métier hors de GTK.
- Ne pas ajouter de dépendance système sans mettre à jour les guides d’installation.
- Ne pas committer `target`, les paquets `.part` ou les rapports locaux.
- Conserver les animations du site derrière `prefers-reduced-motion`.
- Ne pas ajouter de commentaire de code sauf convention explicitement demandée par le mainteneur.

## Pull request

Utiliser une branche dédiée, limiter le diff à la fonctionnalité et remplir le template de pull request avec les commandes de vérification réellement exécutées.
