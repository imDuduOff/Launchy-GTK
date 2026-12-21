# Vue d’ensemble

Launchy est organisé en trois crates dans un workspace Cargo.

| Crate | Responsabilité |
| --- | --- |
| `launchy-core` | Modèles, configuration, catalogue, exécutables et client HTTP |
| `launchy` | Fenêtre GTK, pages, widgets, services et ressources |
| `launchy-gamecheck` | Tail JSON Lines, classification, processus et rapports |

La crate centrale ne dépend pas de GTK. L’interface consomme ses modèles via `AppState`. GameCheck est lancé comme processus fils par le service de lancement et communique uniquement par fichiers.

## Persistance

Les chemins sont fournis par `AppPaths`. La configuration est enregistrée dans `config.toml`, le catalogue dans `catalog.json` et les rapports GameCheck dans `gamecheck/`. Les écritures passent par un fichier temporaire puis un renommage.

## Interface

`main_window` assemble les pages dans un `Stack`. `LibraryPage`, `DownloadsPage`, `OnboardingPage` et `SettingsPage` partagent le même état. Les widgets génériques se trouvent dans `ui/widgets`.

## Site

Le dossier `website` contient quatre pages statiques. Les styles sont séparés en base, composants, layouts, animations et responsive. Les scripts ES modules sont regroupés dans `core` et `motion`.
