# 12 – Explorateur et éditeur de pages

Modèle d'interface pour toute application de la suite qui **trouve des documents** (sur ce poste ou sur un serveur) puis **les montre et les modifie sous forme de feuilles** : Rusty Checklist, Rusty PDF, et les futurs éditeurs (rapports, formulaires, étiquettes…).

Le style ne change pas (jetons, polices, composants de la charte) : cette section fixe la **disposition**, l'**enchaînement des écrans** et la **logique** commune. Les composants sont dans `rusty_ui::explorer`, `rusty_ui::page_editor`, `rusty_ui::marks` et `rusty_ui::panes` (kit ≥ v0.17.0). Exemple complet : Rusty Checklist v0.19 (maquettes dans `ajouts/editeur_de_pages/` du kit de style).

## 1. Sections du menu

Page type « plusieurs outils » (01). Quatre sections au plus pour ce type d'application :

| Section | Rôle |
|---|---|
| **Fichiers** | Explorateur unique, local ou serveur : trouver, créer, importer |
| **Document** (nom propre à l'application : « Checklist », « PDF »…) | Les documents ouverts en onglets, l'éditeur |
| **Serveurs** | Connexion, empreinte, comptes mémorisés, notifications (seulement si l'application a un serveur) |
| **Administration** | Seulement pour un compte administrateur |

- Pas de section séparée pour « Récents » ou « Modèles » : ce sont des **emplacements de l'arbre** de Fichiers.
- Ouvrir un document depuis Fichiers bascule sur la section Document.
- Menu **réduit par défaut dans la section Document** (place aux feuilles), ouvert dans Fichiers ; l'état réduit / ouvert est **mémorisé par section**.
- Marques du menu (`sidebar_entries`) : nombre de documents ouverts sur Document (`count`), notifications non lues sur Serveurs (`alert`).

## 2. Fichiers : un explorateur, deux sources

```
┌ Barre d'outils : Fichiers ........................ [Importer] [Nouveau] │ ⚙ ┐
├ explorer-bar 48 : source_switch │ breadcrumb ........ recherche │ server_chip ┤
├ arbre tree-width ┬ tableau (souple)                  ┬ aperçu preview-width ┤
└ Barre d'état : … · serveur · dernier enregistrement                           ┘
```

- **Même écran en local et en serveur.** Seule la source change, avec `source_switch` (slider 2 positions encadré de « Local » et « Serveur »). Sans serveur : bloqué sur Local, cadenas, et un bouton « Se connecter… » à la place de la puce serveur.
- **Fil d'Ariane** (`breadcrumb`) : liens teal, dernier segment en gras ; chemins locaux en mono.
- **Puce serveur** (`server_chip`) : adresse en mono, compte, cloche des notifications. Clic : section Serveurs.
- **Arbre** (`tree_group`, `tree_row`) : groupe « Accès rapide » (mes documents, récents, partagés, modèles d'exemple ; en local : récents, modèles, Bureau, Documents, favoris), puis les dossiers. Un dossier sans droit de lecture n'apparaît pas ; en lecture seule : cadenas. « Nouveau dossier » en bas, seulement avec le droit de créer.
- **Tableau** (`file_table`) : colonnes Nom · Nature · Progression · Modifié. Clic : sélectionne et remplit l'aperçu. Double-clic ou `Entrée` : ouvre. Clic droit : actions permises. Sous le tableau, `drop_strip` : déposer des fichiers (serveur : import dans le dossier ; local : ouvrir).
- **Aperçu** : miniature de la première feuille, nom, badge, détails (`detail_row`), puis **une seule action orange** selon la nature de l'élément choisi.

## 3. Nature des documents : badges

Chaque document a une nature, montrée par un badge (`badge`, `BadgeKind`) **toujours avec le mot** :

| Badge | Teinte | Sens |
|---|---|---|
| MODÈLE | `Info` (teal) | Original dont on fait des copies |
| MA COPIE | `Accent` (orange) | Copie personnelle en cours |
| PARTAGÉE | `Success` (vert) | Remplie à plusieurs, en direct |
| BROUILLON | `Warning` (jaune) | Pas encore enregistré à sa place définitive |
| LOCAL | `Neutral` | Fichier de ce poste |

Règles de la logique « modèle / copie » :

- **Utiliser** un modèle (action principale) crée une copie ; l'original ne change jamais.
- **Éditer** un modèle se demande explicitement (action secondaire) ; pendant l'édition, un **bandeau d'avertissement** permanent le rappelle, avec « Utiliser plutôt ».
- Ouvrir un modèle par double-clic propose les deux, dans une fenêtre à deux vignettes (`choice_tiles_with` : la vignette « Éditer » est grisée, avec la raison, sans le droit).

## 4. Document : l'éditeur de pages

```
┌ Barre d'outils : titre + badge (toolbar_titled) ... [Enregistrer] [Exporter ▾] 🖶 ⧉ │ ✕ ⚙ ┐
├ tabs-row 42 : doc_tabs ........................................................... + ┤
├ (bandeau du document : banner Warning / Info, si besoin) ┤
├ tools-row 46 : ↶ ↷ │ Mode (labeled_slider3) │ Vue │ zoom_controls │ format │ recherche ┤
├ Plan / Pages outline-width ┬ feuilles (fond bg-panel) ┬ panneau contextuel props-width ┤
```

- **Barre d'outils** : un seul « Exporter ▾ » (menu des formats), jamais un bouton par format. « Enregistrer » est orange seulement s'il y a des modifications.
- **Onglets** (`doc_tabs`) : icône de la nature, point orange après le nom pour les modifications non enregistrées, × ou clic du milieu pour fermer, clic droit pour les actions (nouvelle fenêtre…).
- **Rangée d'outils** (`panes::top_strip` + `group_separator`) : annuler / rétablir, **mode** (3 positions : par exemple Remplir · Éditer · Texte), **vue** (Écran · Continue · Pages), **zoom** (`Zoom`, `zoom_controls` : −, %, +, ajuster à la largeur ; `Ctrl` + molette, `Ctrl+0`), format du papier (`select`), recherche (`Ctrl+F`).
- **Colonne gauche** (`side_column` réglable 160–280) : `side_tabs` « Plan » et « Pages ». Plan : une `outline_entry` par section, avec sa barre segmentée (`paint_segments`) ; clic : aller à la section ; en édition, poignée pour déplacer la section entière. Pages : miniatures, page courante entourée d'orange.
- **Feuilles** (centre, fond `bg-panel`) : `paper_sheet` (couleur `paper`, ombre), écart `page-gap`, texte en `ink` / `ink-muted` / `paper-rule`. L'élément choisi est entouré par `paper_selection` (teal). En édition : poignée `paper_handle` dans la marge, `insert_bar` entre deux lignes, fond `paper-hover` au survol et `paper-edit` pour la ligne en cours.
- **Panneau droit contextuel** (`props-width`) : son contenu dépend du mode, jamais une répétition des commandes sur chaque ligne :
  - remplir : progression (`segmented_bar`, `filter_chip`), élément choisi (`state_button`, note) ;
  - éditer : propriétés de l'élément choisi (`setting_row` + `select` / `slider2`), `item_actions` (monter, descendre, dupliquer, supprimer), `insert_palette` ;
  - texte : volets source + aperçu au centre, `insert_palette` des extraits et aide-mémoire à droite.
- En bas de chaque colonne : `keys_hint` rappelle les raccourcis de la zone.

## 5. Fenêtres

Toutes avec `dialog` (01), action principale en dernier, `Échap` ferme.

- **Enregistrer** : `source_switch` + fil d'Ariane, mini-explorateur (arbre + tableau où les documents existants sont `dimmed`), nom, nature (« Enregistré comme : MODÈLE »), droit du dossier en légende, « Enregistrer ici ».
- **Importer** : assistant en 3 étapes (`steps_indicator`) : fichiers (sélecteur du système), destination (mini-explorateur côté serveur), vérification (conflits : renommer, remplacer, ignorer).
- **Ouvrir un modèle** : `choice_tiles_with` Utiliser / Éditer, nom de la copie, emplacement ; réglage « Ne plus demander ».

## 6. Clavier

| Zone | Fichiers | Document |
|---|---|---|
| `Alt+1` Menu | menu latéral | menu latéral |
| `Alt+2` Barre d'outils | barre d'outils + barre de l'explorateur | barre d'outils + onglets + outils |
| `Alt+3` Contenu | arbre → tableau → aperçu (`Tab`) | plan → feuilles → panneau (`Tab`) |
| `Alt+4` Barre d'état | barre d'état | barre d'état |

Raccourcis réservés à ce modèle : `Ctrl+1` `Ctrl+2` `Ctrl+3` (modes), `Ctrl+F` (chercher), `Ctrl` + molette / `Ctrl+0` (zoom), `Ctrl+Maj+L` (basculer Local ⇄ Serveur), `Ctrl+I` (importer). Dans l'arbre : `↑` `↓` `→` `←` `Entrée`.

## 7. Jetons propres à ce modèle

| Jeton | Usage |
|---|---|
| `accent-rust-bg`, `accent-rust-border`, `accent-rust-text` | Badge orange, zone de dépôt survolée |
| `success-text`, `warning-text` | Texte des badges vert et jaune |
| `paper`, `ink`, `ink-muted`, `paper-rule`, `paper-hover`, `paper-edit`, `paper-handle` | Feuilles (rendu d'impression, même en thème sombre) |
| `badge-height`, `tree-row`, `table-row`, `explorer-bar`, `tree-width`, `preview-width` | Explorateur |
| `tabs-row`, `tools-row`, `outline-width`, `props-width`, `page-gap` | Éditeur |
