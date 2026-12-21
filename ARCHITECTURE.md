# Architecture Launchy

Launchy utilise un workspace Rust à quatre crates : core, GTK, CLI et GameCheck. Les modèles sont indépendants de GTK, les dépôts sont interchangeables et les controllers GTK restent dans la couche de présentation.

Le site statique est autonome et utilise uniquement des assets SVG, CSS et JavaScript locaux.
