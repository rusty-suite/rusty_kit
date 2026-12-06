# InsertPalette

Palette d'insertion d'un éditeur.

- Grille de 2 colonnes, écart 6, boutons secondaires pleine largeur de colonne (icône + libellé, alignés à gauche), hauteur `control-height`.
- Renvoie l'élément cliqué : l'application insère sous l'élément choisi (mode édition) ou au curseur (mode texte).
- Code : `insert_palette(ui, &[(icône, libellé), …])`. Rangée d'actions de l'élément choisi : `item_actions`.
