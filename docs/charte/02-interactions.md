# 02 Interactions

Règles de comportement souris valables dans toute la suite. Chaque action souris a son équivalent clavier (voir 03 Clavier).

## Copier et éditer

| Élément | Double-clic | Appui long (0,5 s) | Clavier |
|---|---|---|---|
| Chemin de fichier ou dossier | Copie le chemin | Passe en édition | `Ctrl+C` copie, `F2` édite |
| Hash, adresse IP, valeur calculée | Copie la valeur | (non éditable) | `Ctrl+C` |
| Tout élément copiable | Copie | Édition seulement si la valeur est modifiable | `Ctrl+C`, `F2` |

- Retour visuel de la copie : bordure `success` et texte d'aide « copié » pendant 1,6 s, ou notification de réussite.
- En édition : bordure `accent-teal`, `Entrée` valide, `Échap` annule et rétablit la valeur d'origine, perte du focus valide.

## Champ mot de passe

- Repos : œil ouvert, texte masqué.
- Appui sur l'œil : l'œil cligne (140 ms), le texte devient visible.
- Maintenu : l'œil regarde à droite (couleur `accent-rust`), le texte reste visible tant que le bouton est tenu, bordure du champ orange.
- Relâchement ou sortie du pointeur : retour au masquage immédiat.
- Clavier : `Espace` maintenu sur le bouton œil.

## Boutons d'action avec état

1. Repos : `accent-rust`.
2. Clic : passe en `warning` (jaune) avec l'animation A et le libellé « en cours » (ex. « Vérification... »). Le bouton n'est plus cliquable.
3. Fin : `success` (vert) avec coche, ou `danger` (rouge) avec croix, libellé du résultat.
4. Retour au repos après 2,5 s.

Le texte reste `on-accent` dans les quatre états. Le point du logo suit les mêmes couleurs.

## Barres de progression

- Un clic sur la barre (ou `Entrée`) déroule le détail des actions exactes, horodatées : étapes terminées en `text-secondary`, action en cours en `progress`, étapes à venir en `text-muted` sans heure.
- Le détail vient de la même source que le journal : chaque action écrite au journal s'affiche aussi sous la barre.
- Durée connue : barre avec pourcentage. Durée inconnue : animation de l'usage (04 Animations).

## Notifications

- Position : en bas à droite, 16 px du bord, au-dessus de la barre d'état. 3 visibles au maximum, la plus récente en bas.
- Durée : réussite et info 4 s, avertissement 8 s, erreur et mise à jour restent jusqu'à fermeture. Survol ou focus : minuteur en pause.
- Fermeture : petit rond × dans le coin haut droit, fond `border`, survol `border-strong`, **rouge `danger` au clic**.
- Message long : réduit à une ligne avec « Afficher plus », qui déroule le texte et les actions (Réessayer, Journal...). « Réduire » le replie.
- Chaque notification est aussi écrite au journal.

## Sliders

Remplacent cases à cocher, boutons radio et segments pour tout choix à 2 ou 3 positions.

- Inactif : fond `slider-off`. Actif : `accent-rust`. Pastille `status-idle`.
- 3 positions : gauche tout gris, centre pastille orange arrondie autour du curseur (bords gris), droite tout orange.
- La valeur traduite s'affiche à côté du slider, sa largeur suit la langue.
- 2 positions : un clic n'importe où inverse. 3 positions : clic sur le tiers voulu. Clavier : `←` `→`, `Espace` bascule.
- 4 choix ou plus : liste déroulante.

## Défilement

- Chaque zone défile seule : menu, contenu, listes, journaux ne défilent que si la souris est dessus ou si la zone a le focus.
- La molette ne fait jamais défiler une autre zone que celle sous le pointeur. Une zone arrivée au bout ne transmet pas le défilement à la page.

## Curseur

Le curseur reste celui du système. Pendant un traitement global, curseur système « progression » ; l'animation A s'affiche dans l'élément qui charge, jamais à la place du curseur.
