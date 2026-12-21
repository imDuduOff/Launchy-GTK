# Threads et processes

Le téléchargement GTK s'exécute dans un thread de travail. Un canal standard remonte le résultat vers le thread principal GLib.

Le lancement conserve le `Child` Rust. Un thread d’attente met à jour le statut du jeu dans le dépôt. GameCheck possède son propre processus enfant et ne signale aucun processus système.
