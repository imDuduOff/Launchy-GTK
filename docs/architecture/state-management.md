# Gestion de l’état

Les jeux, les téléchargements, les paramètres et les événements sont des structures sérialisables. Les controllers GTK appellent les services sans modifier directement les widgets du domaine.

L’état de la bibliothèque est persisté dans `library.json`. Les paramètres sont persistés dans `settings.json`. Les écritures passent par un fichier temporaire puis un renommage atomique.
