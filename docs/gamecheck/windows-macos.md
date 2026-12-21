# GameCheck sous Windows et macOS

Les modules de plateforme sont séparés des règles de sévérité. Sous macOS, le provider vérifie l’existence du processus avec `kill(pid, 0)`. Sous Windows, le cycle de vie est suivi par le handle `Child` Rust.

Le sampling détaillé CPU et mémoire est actuellement implémenté sous Linux. Les autres providers conservent une surveillance de cycle de vie sans produire de fausses alertes de ressources.

La compilation des binaires est documentée dans `docs/development/build-windows.md` et `docs/development/build-macos.md`.
