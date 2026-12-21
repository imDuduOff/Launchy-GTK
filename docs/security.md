# Sécurité

Les identifiants distants et les noms de fichiers sont validés avant la construction des chemins. Les téléchargements utilisent un fichier `.part` et un renommage atomique.

GameCheck ne cible que le processus enfant lancé par le moniteur. Aucun signal système large n’est envoyé.
