# Button

Bouton standard : principal (une seule action principale par vue) ou secondaire.

## Variantes
- **Principal** : fond `accent-rust`, texte `on-accent`, graisse 600. Survol `accent-rust-hover`, pressé `accent-rust-active`.
- **Secondaire** : fond `bg-raised`, bordure `border-strong`, texte `text-primary`.
- **Discret** : sans fond, texte `accent-teal-text` (lien) ou `text-secondary` (Plus tard).
- **Destructif** : fond `danger-bg`, bordure `danger-border`, texte `danger-text`, toujours suivi d'une confirmation en `danger`.
- **Désactivé** : couleurs atténuées, curseur interdit.

## Dimensions
Hauteur `control-height` (30 px), padding 12 px, largeur minimale `button-min-width` (64 px). **Largeur jamais fixe** : elle suit le texte de la langue active. Icône optionnelle 14 px à gauche, écart 6 px.

## Focus
Anneau `accent-teal` 2 px, décalé de 2 px.

## L'application fournit
La clé de texte du libellé et l'action.
