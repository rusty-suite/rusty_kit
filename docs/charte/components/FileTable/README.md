# FileTable

Contenu d'un dossier, dans une carte.

- Colonnes : icône (28), nom (souple, coupé avec « … », seconde ligne facultative en mono), puis colonnes fixes (`Column`) : par exemple Nature 96 · Progression 110 · Modifié 76. Écart 8, marges 12.
- En-tête 30 de haut en légende `text-muted`. Rangées de `table-row` (38) séparées par `border`.
- Cellules : `Cell::Text`, `Cell::Mono` (dates), `Cell::Badge`, `Cell::Progress` (mini-barre 52 × 6 `success` + `fait/total`).
- Sélection : `bg-raised` + contour 1 `accent-teal`. Rangée `dimmed` : estompée, non cliquable (pour se repérer).
- Clic : sélectionner ; double-clic ou `Entrée` : ouvrir ; clic droit : menu des actions permises.
- Code : `file_table(ui, id, "Nom", &colonnes, &rangées, sélection, |ui, i| menu)`.
