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

## Icônes de document (fichiers propres à un programme)

Un fichier créé par un programme (`.rmock`, `.rphoto`, `.rsvc`…) porte une icône **qui
ressemble au programme sans se confondre avec l'exe** : feuille sombre à coin plié
(fond `#111827`, bord `#263042`), pictogramme du type au centre dans la couleur du
programme, extension écrite en bas à partir de 32 px (pas de libellé en 16 et 24 px).

1. **Pictogramme** : `assets/doc/<ext>.svg`, 48 × 48, même style que le logo (le logo
   lui-même convient s'il n'y a qu'un type de fichier).
2. **Rendu** : `tools/icon_render --document assets/doc/<ext>.svg <EXT> assets/doc <ext>`
   produit `doc-<ext>-{16..256}.png` et `doc-<ext>.ico`. Vérifier le rendu à l'œil.
3. **Ressource Windows** (`build.rs`) : `.set_icon_with_id("assets/doc/doc-<ext>.ico", "2")`
   (3, 4… pour les types suivants) et `cargo:rerun-if-changed` sur le `.ico`.
4. **Déclaration** : `rusty_core::shell::FileType` avec `documents: vec![DocumentType { extension,
   mime_type: "application/x-rusty-…", description (texte traduit), icon_resource: 2,
   icon_png: include_bytes!("../assets/doc/doc-<ext>-256.png") }]`. Le kit écrit un ProgID
   par extension (`DefaultIcon` = `exe,-N`) sous Windows, un type MIME et une icône hicolor
   sous Linux. Une extension déjà réclamée par un autre programme n'est **jamais** prise.
5. **Ouverture** : le chemin arrive en argument (premier lancement) ou par l'instance
   unique (fenêtre déjà ouverte) ; les deux cas doivent ouvrir le fichier.
6. **Réglage** pour inscrire/retirer, inscription réécrite au démarrage (`refresh`) pour
   suivre l'emplacement de l'exe (programme portable).
7. **Test** : `documents` non vide, bon numéro de ressource, PNG embarqué valide.

Un « fichier » qui est en réalité un dossier (ex. `.rssig`) ne peut pas recevoir d'icône
de document.
