# GameCheck

GameCheck est à la fois une bibliothèque et un binaire. Le binaire accepte :

```text
--game-id ID --pid PID --events FILE --report FILE
[--poll-ms MS] [--grace-ms MS]
[--no-stop-minor] [--no-stop-moderate] [--no-stop-critical]
```

## Flux

1. Le moniteur vérifie que le PID est actif.
2. Il lit uniquement les nouvelles lignes complètes du fichier d’événements.
3. Chaque ligne JSON est convertie en `DiagnosticEvent`.
4. Les règles classent le message en `minor`, `moderate` ou `critical`.
5. Le rapport JSON Lines est écrit avant l’action d’arrêt.
6. La configuration décide si le processus doit être arrêté.
7. Une sévérité critique active `launch_blocked`, écrit un marqueur `<game-id>.blocked` et empêche les lancements suivants jusqu’à suppression manuelle de ce marqueur après lecture du rapport.

## Exemple d’événement

```json
{"game_id":"alpine","code":"memory","message":"out of memory"}
```

Un champ `severity` explicite peut être fourni. Sans celui-ci, les expressions connues sont analysées et un message inconnu devient modéré.

## Processus

Sur UNIX, GameCheck utilise `SIGTERM`, attend le délai de grâce puis utilise `SIGKILL` si nécessaire. Sur Windows, il utilise `taskkill` avec l’arborescence du processus. Les actions sont isolées derrière le trait `ProcessControl`, ce qui permet des tests avec un faux processus.

GameCheck ne modifie pas les fichiers système, les permissions ou les services. Le blocage critique est une décision locale persistée, pas une modification du système d’exploitation.
