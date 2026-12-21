# Configuration

Le fichier `config.toml` contient :

```toml
version = 1
library_dir = "/home/utilisateur/Games"
downloads_dir = "/home/utilisateur/Games/Downloads"
wallpaper = "/home/utilisateur/Images/launchy.svg"
download_base_url = "https://games.launchy.vynora.fr/game"

[gamecheck]
enabled = true
stop_on_minor = true
stop_on_moderate = true
stop_on_critical = true
grace_period_ms = 5000
poll_interval_ms = 250
```

La configuration est validée au chargement et avant chaque sauvegarde. L’endpoint de téléchargement doit utiliser HTTPS et l’intervalle de surveillance doit être positif.

Le catalogue JSON contient les jeux, leurs favoris, leur état d’installation, leur temps de jeu et leur dernier lancement. Les chemins de wallpaper ne sont pas copiés dans le dépôt : l’utilisateur choisit un fichier local.

Aucune police n’est embarquée. La pile CSS utilise les polices système et ne demande aucune installation supplémentaire.
