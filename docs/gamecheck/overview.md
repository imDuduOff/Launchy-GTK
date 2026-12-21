# Launchy GameCheck™

GameCheck lance un exécutable avec `std::process::Command`, échantillonne son état et produit un `MonitorEvent` sérialisable.

Le moniteur ne connaît que le processus enfant qu’il a créé. Il ne balaie pas les processus du système.
