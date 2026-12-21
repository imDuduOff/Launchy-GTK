# Guide GameCheck

GameCheck est activé par défaut dans les réglages. Il surveille le PID du jeu et le fichier d’événements associé dans le dossier de rapports.

## Sévérités

| Sévérité | Exemples | Action |
| --- | --- | --- |
| Mineur | shader, texture, audio | Rapport et arrêt propre si configuré |
| Modéré | mémoire, crash, erreur inconnue | Arrêt propre et rapport |
| Critique | noyau, filesystem, sécurité | Arrêt propre et blocage des lancements |

## Fichier d’événements

Ajoutez une ligne JSON complète par diagnostic :

```json
{"game_id":"mon-jeu","code":"audio","message":"audio device unavailable"}
```

Les lignes incomplètes sont conservées jusqu’à leur terminateur. Si le fichier est tronqué, le tailer repart de son début.

## Rapports

Les rapports sont des JSON Lines horodatés dans `gamecheck/`. Ils permettent de distinguer le démarrage, les diagnostics, l’arrêt et la fin naturelle du processus.

En cas d’erreur critique, ne relancez pas le jeu avant d’avoir examiné le rapport. Le marqueur `<game-id>.blocked` empêche le lancement suivant. Après correction, supprimez ce marqueur depuis le dossier `gamecheck/` pour autoriser à nouveau le jeu. GameCheck ne répare pas le système à votre place.
