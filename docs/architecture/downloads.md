# Téléchargements

Le client construit l’URL :

```text
https://games.launchy.vynora.fr/game/:id
```

L’identifiant accepte uniquement des caractères alphanumériques ASCII, `-` et `_`. L’URL du manifeste et l’URL du paquet doivent utiliser HTTPS.

Le manifeste contient `id`, `title`, `version`, `url`, `sha256` et `size_bytes`. Le client écrit les données dans un fichier `.download.part`, vérifie la taille exacte et l’empreinte SHA-256, puis renomme le fichier. En cas d’erreur, le fichier temporaire est supprimé.

Le CDN de distribution reste séparé de cette implémentation. L’application ne suppose pas que le manifeste contient un exécutable déjà installé.

## Tests

Les tests couvrent la construction d’URL, le rejet des chemins de traversal, les manifests non HTTPS et la persistance de la configuration. Les appels réseau ne sont pas exécutés pendant les tests unitaires.
