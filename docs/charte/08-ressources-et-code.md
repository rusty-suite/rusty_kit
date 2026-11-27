# 08 Ressources et code

## Éléments du logo séparés

Groupe d'assets **Logo - éléments** : chaque partie du logo en SVG sur fond transparent, pour être appelée seule.

| Fichier | Contenu |
|---|---|
| `part-background.svg` | Fond, carré arrondi |
| `part-r.svg` | R seul |
| `part-eye.svg` | Partie blanche du R (œil) seule |
| `part-r-with-eye.svg` | R et œil sans fond ni point |
| `part-pupil.svg` | Pupille seule |
| `dot-idle.svg`, `dot-working.svg`, `dot-success.svg`, `dot-error.svg` | Point de statut seul, une couleur par statut |

Repères (unités du carré de 96) : point au centre (73 ; 23) rayon 7 ; orbite centre (48 ; 48) rayon 39, point de rayon 6 ; œil centré en (44,5 ; 47), pupille de rayon 3,2.

## Crate `rusty_logo`

Code Rust commun des animations du logo, fourni dans le kit (`crates/rusty_logo`). Toute application l'utilise au lieu de redessiner le logo.

- `Logo::new(LogoAnim::Scan)` : choisit l'animation de l'usage (A à G, E1, E2).
- `ui::logo(ui, &mut logo, 64.0)` : affiche et anime le logo dans egui.
- `logo.start(now)`, `logo.finish(ok, now)`, `logo.acknowledge(now)` : statuts En cours, Réussi ou Erreur, Repos.
- `logo.play_launch(now)` : animation B au démarrage.

Le calcul des images est séparé du rendu et couvert par des tests. Un exemple génère des planches PNG image par image pour vérifier que le rendu correspond à la charte. Testé avec egui / eframe 0.31.
