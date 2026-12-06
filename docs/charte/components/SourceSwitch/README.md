# SourceSwitch

Sélecteur de la source d'un explorateur : Local ⇄ Serveur.

- `switch` (piste du slider 2 positions, 34 × 20) entre deux libellés 13 px avec icônes `DESKTOP` et `CLOUD`, écart 10. La valeur active est en `text-primary` gras, l'autre en `text-muted`.
- Clic sur un libellé ou sur la piste, `←` `→`, `Espace` : bascule.
- Sans serveur : bloqué sur Local, grisé, cadenas `LOCK` à la place du nuage ; l'application place « Se connecter… » à droite de la barre.
- Code : `rusty_ui::explorer::source_switch(ui, &mut serveur, disponible, "Local", "Serveur")`.
