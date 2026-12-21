# Sévérités

- **Minimal** : activité nominale, action `Observe`.
- **Modéré** : seuil CPU ou mémoire modéré, action `Notify` par défaut.
- **Critique** : erreur de lecture, processus absent ou seuil critique, action `StopGameAndAlert` par défaut.

Les seuils sont configurables. `stop_on_moderate` est désactivé par défaut pour éviter les arrêts systématiques.
