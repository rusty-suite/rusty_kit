# rusty_logo

Logo animé de la suite Rusty Suite pour egui : les 8 animations par usage et les 4 statuts du point, conformes à la charte (section 04 Animations).

## Intégration

```toml
[dependencies]
rusty_logo = { path = "../rusty_logo", features = ["egui"] }
```

```rust
use rusty_logo::{ui, Logo, LogoAnim};

struct App { logo: Logo }

impl App {
    fn new() -> Self { Self { logo: Logo::new(LogoAnim::Scan) } }   // animation jouée pendant les traitements
}

// dans update() :
ui::logo(ui, &mut self.logo, 64.0);           // dessine et anime (redemande l'affichage tout seul)

let now = ctx.input(|i| i.time);
self.logo.start(now);                         // début du traitement : point jaune, animation
self.logo.finish(true, now);                  // réussi : vert, retour au blanc après 2,5 s
self.logo.finish(false, now);                 // erreur : le logo tremble, point rouge
self.logo.acknowledge(now);                   // l'utilisateur a lu l'erreur : retour au repos
self.logo.play_launch(now);                   // B, au démarrage du logiciel
self.logo.set_anim(LogoAnim::UpdatePending, now); // C, mise à jour en attente
```

## Animations

| `LogoAnim` | Lettre | Usage | Tourne quand |
|---|---|---|---|
| `Static` | - | Logo fixe | jamais |
| `Orbit` | A | Chargement dans un élément | statut En cours |
| `Launch` | B | Ouverture du logiciel | une fois après `play_launch` |
| `UpdatePending` | C | Mise à jour en attente | toujours (3 respirations puis pause) |
| `OpenFile` | D | Ouverture de fichier | statut En cours |
| `Encrypt` | E1 | Chiffrement (œil fermé, s'ouvre à la fin) | statut En cours |
| `Decrypt` | E2 | Déchiffrement (œil qui regarde) | statut En cours |
| `Loading` | F | Chargement avec statut visuel | statut En cours |
| `Scan` | G | Scan réseau, recherche | statut En cours |

Statuts du point (`Status`) : `Idle` blanc, `Working` jaune avec halo, `Success` vert avec petit rebond, `Error` rouge avec tremblement.

Les animations D, E1 et E2 réservent de la place au-dessus (saut) et en dessous (ombre) du logo.

## Organisation

- `src/geometry.rs` : tracés du logo (généré par `tools/gen_geometry.py` depuis les SVG officiels).
- `src/anim.rs` : calcul des images, sans dépendance graphique (testé).
- `src/ui.rs` : rendu egui (fonctionnalité `egui`).
- `assets/` : éléments SVG séparés (fond, R, œil, pupille, points de statut sur fond transparent).

## Vérifier

```
cargo test --features egui                      # tests du calcul et du widget
cargo run --example demo --features egui        # fenêtre de démonstration
cargo run --example render_sheet -- planches    # planches PNG image par image
```

Testé avec egui / eframe 0.31 (version utilisée par Hash Checker).
