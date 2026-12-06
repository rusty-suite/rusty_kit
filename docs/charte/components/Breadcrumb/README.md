# Breadcrumb

Fil d'Ariane de l'emplacement affiché.

- Segments en liens `accent-teal-text` soulignés, séparateur `CARET_RIGHT` `text-muted`, dernier segment en `text-primary` gras.
- Chemin local : segments en JetBrains Mono (charte : chemins en mono). `F2` : saisie directe du chemin (`path_field`).
- Renvoie l'indice du segment cliqué.
- Code : `rusty_ui::explorer::breadcrumb(ui, &segments, mono)`.
