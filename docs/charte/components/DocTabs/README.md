# DocTabs

Onglets des documents ouverts d'un éditeur.

- Rangée `tabs-row` (42), onglets de 30 de haut, rayon `radius-lg`, écart 6.
- Actif : `bg-raised` + contour `accent-rust`, texte `text-primary`. Inactif : `bg-window` + `border`, `text-secondary`.
- Icône de la nature (couleur de la nature), titre coupé à 220, **point orange de 6** après le titre pour les modifications non enregistrées, × de 20.
- Clic : afficher ; × ou clic du milieu : fermer ; clic droit : menu de l'application ; + : nouveau.
- Code : `doc_tabs(ui, &onglets, actif, &TabTexts { close, add }, |ui, i| menu)`.
