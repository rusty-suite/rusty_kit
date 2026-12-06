# Tree

Arbre des emplacements d'un explorateur.

- Groupes : `tree_group` (surtitre en majuscules, `text-muted`).
- Rangée `tree_row` : `tree-row` (28) de haut, retrait 20 par niveau, flèche `CARET_RIGHT` / `CARET_DOWN`, icône 16 (dossier `accent-rust`, `FOLDER_OPEN` déplié), libellé 13, nombre en mono à droite, cadenas pour la lecture seule.
- Active : `bg-raised` + trait intérieur gauche 3 `accent-rust` + gras (même rendu que le menu latéral). Survol : `bg-raised`.
- Clic sur la flèche ou `→` / `←` : déplier / replier ; clic ou `Entrée` : aller à l'emplacement.
- Code : `TreeRow::leaf(icône, libellé)`, `TreeRow::folder(niveau, libellé, déplié)`, puis `tree_row(ui, &rangée)`.
