# Zoom

Zoom d'une vue de pages (repris de Rusty PDF).

- `Zoom::FitWidth` (ajusté à la largeur) ou `Zoom::Scale(échelle)`, bornes `MIN` 0,25 et `MAX` 4, pas × 1,25.
- `zoom_controls` : `MAGNIFYING_GLASS_MINUS`, pourcentage 48 de large `text-secondary`, `MAGNIFYING_GLASS_PLUS`, bascule `ARROWS_OUT_LINE_HORIZONTAL`.
- `Ctrl` + molette au-dessus des feuilles, `Ctrl+0` : `Zoom::from_input`.
- `actual` : échelle qui correspond à 100 % (propre à l'application).
