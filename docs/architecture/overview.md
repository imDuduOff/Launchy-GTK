# Architecture Launchy

Launchy est un workspace Cargo avec quatre crates.

- `launchy-core` contient le domaine, les dépôts et les services.
- `launchy-gtk` contient l'application GTK4, les controllers et les styles.
- `launchy-cli` expose les mêmes services en ligne de commande.
- `launchy-gamecheck` lance et observe un processus de jeu.

Les dépendances vont des vues vers les services puis vers le domaine. Les assets et le site statique ne dépendent d'aucun service distant.
