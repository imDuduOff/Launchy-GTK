# Actions GameCheck

Sur Unix, l’arrêt commence par `SIGTERM`, attend le délai de grâce configuré puis utilise `kill` si le processus est encore présent.

Le moniteur agit uniquement sur le handle `Child` du processus qu’il a lancé. Les providers Windows et macOS conservent la surveillance du cycle de vie ; le sampling détaillé des ressources est fourni sous Linux.
