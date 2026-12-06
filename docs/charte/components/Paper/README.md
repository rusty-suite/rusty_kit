# Paper

Feuilles d'un éditeur de pages (rendu d'impression, même en thème sombre).

- `paper_sheet(painter, rect)` : fond `paper`, ombre ; feuilles centrées sur `bg-panel`, écart `page-gap`.
- Texte `ink`, secondaire `ink-muted`, filets `paper-rule`.
- Sélection : `paper_selection` (2, `accent-teal`). Édition : `paper_handle` (⋮⋮ `paper-handle`) dans la marge, `insert_bar` (trait teal + rond « + ») entre deux lignes, fond `paper-hover` au survol, `paper-edit` pour la ligne en cours.
