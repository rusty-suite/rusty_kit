# DropStrip

Bandeau de dépôt sous le tableau d'un explorateur.

- Bordure pointillée `border-strong`, texte avec `UPLOAD_SIMPLE`. Fichier glissé sur la fenêtre : bordure teal ; au-dessus du bandeau : fond `accent-rust-bg`, bordure `accent-rust`.
- Renvoie seulement les fichiers lâchés sur lui : l'application ne les traite pas une seconde fois.
- Code : `drop_strip(ui, texte, 64.0)`.
