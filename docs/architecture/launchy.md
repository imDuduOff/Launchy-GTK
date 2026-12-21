# Architecture de Launchy

## Crates

`launchy-core` ne dépend ni de GTK ni du moniteur. Il contient les modèles persistants, la validation des chemins, le catalogue et le client de téléchargement. Cette séparation permet de tester la logique sans serveur graphique.

`launchy` contient uniquement l’adaptation GTK et libadwaita. Les pages consomment les services de la crate centrale et ne dupliquent pas les règles de modèle.

`launchy-gamecheck` expose une bibliothèque et un binaire. Le moniteur lit un flux de diagnostics JSON Lines, interroge le processus cible et produit un rapport JSON Lines. Les actions système sont isolées dans le module `process`.

## Données

La configuration TOML est écrite par remplacement atomique. Le catalogue JSON est rechargé depuis un fichier unique. Les téléchargements utilisent un fichier `.part`, puis sont renommés uniquement après validation de la taille et du SHA-256.

## GameCheck

Chaque diagnostic possède une sévérité `minor`, `moderate` ou `critical`. Une erreur déclenche la demande d’arrêt propre du processus selon la configuration. Une erreur critique ajoute le blocage des lancements du jeu et conserve un rapport local. GameCheck ne supprime pas de fichiers système, ne modifie pas les permissions et ne désactive aucun service.

## Interface

Les pages sont construites avec des widgets libadwaita et GTK. Les icônes SVG sont incluses dans le binaire. Les animations du site respectent `prefers-reduced-motion` et n’utilisent ni police, ni script, ni image distante.
