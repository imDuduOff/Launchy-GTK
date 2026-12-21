# Site Launchy

Site statique en HTML, CSS et JavaScript ES modules. Aucune police, icône, image ou bibliothèque JavaScript distante n’est requise.

```bash
python3 -m http.server 8080 --bind 127.0.0.1 --directory website
node --test website/tests/site.test.mjs
```

Les animations sont désactivées lorsque `prefers-reduced-motion` est actif. Les pages sont `index.html`, `gamecheck.html`, `downloads.html` et `docs.html`.
