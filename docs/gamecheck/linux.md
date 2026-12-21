# GameCheck sous Linux

Le sampler Linux lit `/proc/<pid>/stat`. Il calcule le CPU à partir de deux échantillons et la mémoire à partir des pages résidentes.

Exemple :

```bash
cargo run -p launchy-gamecheck -- /chemin/vers/jeu
```

Le rapport final est affiché en JSON et, pour une alerte critique, en console.
