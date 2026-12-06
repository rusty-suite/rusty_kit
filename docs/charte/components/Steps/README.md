# Steps

Étapes d'un assistant (import en 3 étapes…).

- Cercles de 22 reliés par un trait de 1 : réussie `success` + coche `on-accent` ; en cours `accent-rust` + numéro `on-accent` gras ; à venir contour 1,5 `border-strong` + numéro `text-muted`.
- Trait `border-strong` si franchi, sinon `border`. Libellé de l'étape en cours en gras.
- Code : `steps_indicator(ui, &["Fichiers", "Destination", "Vérifier"], étape)`.
