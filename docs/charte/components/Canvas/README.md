# Canvas (édition directe sur la feuille)

Gestes directs sur les éléments d'une feuille (charte, section 13, § 8). Module `rusty_ui::canvas` (kit ≥ v0.18.0). Exemple : Rusty Signature v0.2.

- **Grille** : `snap_grid(painter, rect, origin, step, major)` : traits fins `paper-rule` tous les `step`, traits teal discrets toutes les `major` cases. Seulement pendant un geste ; `snap(v, step)` cale une valeur.
- **Poignées** : `resize_handles(ui, id, rect)` : carrés de 8 aux quatre coins (fond `paper`, contour `accent-teal`, curseur diagonal) ; renvoie `Resize { corner, delta, released }`. `Corner::sign()` donne le sens d'agrandissement, `moves_origin()` dit si l'élément doit se déplacer (coins gauche / haut).
- **Mesure** : `measure_tip(painter, pointeur, "120 × 60")` près du pointeur pendant un geste.
- **Dépôt de fichier** : `files_hovered(ctx)`, `drop_target(painter, rect)` (fond et contour teal sur l'objet visé), `file_drag_pointer(ctx)` (position du pointeur pendant un glisser depuis le système ; Windows ne transmet pas les mouvements de la souris pendant ce geste).
- **Apparence** : `appearance_menu(ui, &mut couleur, défaut, &mut opacité, &AppearanceTexts)` dans le menu du clic droit et dans le panneau : couleur (retour au thème), opacité 10 à 100 %. `swatch` : pastille de couleur.

Règles : le geste se termine au relâchement ; la grille et la mesure disparaissent alors. Toute action à la souris a son équivalent au panneau ou au clavier.
