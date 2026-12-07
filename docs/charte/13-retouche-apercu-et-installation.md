# 13 – Retouche d'image, aperçu de rendu et installation

Compléments au modèle « éditeur de pages » (section 12) pour les applications qui **produisent
un contenu destiné à un autre logiciel** : signature e-mail, modèle de message, étiquette,
page web simple, gabarit de document… Ces applications ont besoin de trois choses que la
section 12 ne couvre pas :

1. un **mode Image** dans l'éditeur, pour retoucher les images du document sans quitter
   l'application ;
2. une section **Aperçu** qui simule le rendu dans les logiciels cibles et liste ce qui
   posera problème ;
3. une section **Installer** qui met le résultat à sa place (copie, fichier, dossier du
   logiciel cible) en guidant l'utilisateur.

Le style ne change pas (jetons, polices, composants). Exemple complet : **Rusty Signature**
(maquettes et fiches dans `ajouts/rusty_signature/` du kit de style, dépôt `rusty-suite/rusty_signature`).

## 1. Sections du menu

Quatre sections au plus (section 12, §1), adaptées :

| Section | Rôle | Remplace |
|---|---|---|
| **Bibliothèque** | Éléments réutilisables (blocs, variables, modèles d'équipe) | « Fichiers » de la section 12 |
| **Document** (nom propre : « Signature »…) | L'éditeur, documents en onglets, modes en `labeled_slider3` | — |
| **Aperçu** | Rendu simulé par logiciel cible, clair ou sombre, vérifications | — |
| **Installer** | Destinations : copier, installer, exporter | — |

Les modes de l'éditeur (par exemple **Blocs · Texte · Image**) agissent sur l'élément choisi
dans le document ouvert : ce ne sont **pas** des sections. Raccourcis `Ctrl+1` `Ctrl+2`
`Ctrl+3`.

## 2. Mode Image de l'éditeur

```
├ tools-row 46 : ↶ ↷ │ [Blocs | Texte | Image] │ zoom ┤
├ outils 56 ┬ options de l'outil 46 (top_strip)          ┬ réglages props-width ┤
│ icônes 40 ├ zone de travail (center_area, image à la    │ sliders              │
│           │ taille d'export, ombre)                     │ actions rapides teal │
│           ├ bas 48 : fond Damier · Clair · Sombre,      │ HISTORIQUE           │
│           │ taille, densité 2×, format, poids (mono)    │ « original conservé »│
```

- **Boîte à outils** : colonne d'`icon_button` 40 px, infobulle traduite obligatoire. Outil
  actif : fond `bg-raised`, icône `accent-rust`. Au-delà de 10 outils, un bouton `···`.
- **Options de l'outil** : la rangée change avec l'outil (1 à 3 options + aide en `caption`
  à droite). Jamais de fenêtre d'options séparée.
- **Fond d'aperçu** (`labeled_slider3`) : `Damier` montre la transparence ; `Clair` et
  `Sombre` montrent le rendu réel. En sombre, si le contraste est insuffisant (< 3:1), le
  programme propose une **variante claire** de l'image.
- **Non destructif** : l'original n'est jamais modifié. Chaque opération est une entrée
  d'une **pile de commandes** (paramètres seulement) ; le rendu est recalculé depuis
  l'original. Clic dans l'`HISTORIQUE` : revenir à cet état.
- **Export** : taille affichée fixée par le document, fichier en **2×** ; poids affiché en
  mono, avertissement au-delà du seuil du logiciel cible.
- **Transparence** : couleur rendue transparente (tolérance), baguette magique (diffusion
  4-voisins), gomme (taille, dureté), **bords adoucis** et **défrangeage** (retirer la
  couleur du fond des pixels semi-transparents, sinon liseré blanc en mode sombre).
- **Traitements locaux** : aucun envoi réseau, même pour le détourage automatique.

## 3. Aperçu : rendu simulé et vérifications

```
├ CIBLE 200 (liste 30 px) ┬ centre : switch Clair/Sombre, document dans  ┬ Vérifications 280 ┤
│ logiciel 1              │ son contexte (faux message, fausse page…),   │ icône + titre +   │
│ logiciel 2 …            │ légende « simulation approximative »         │ détail (caption)  │
```

- La simulation **dit qu'elle est approximative** (légende sous le rendu). Un bouton
  « Ouvrir dans le navigateur » (ou le logiciel réel) donne le seul rendu exact.
- Chaque cible applique ses règles connues (coins carrés, largeur, polices de repli,
  images bloquées…), décrites dans la fiche de l'application.
- **Vérifications** : une ligne par règle, icône `CHECK` (`success`), `WARNING`
  (`warning`) ou `X_CIRCLE` (`danger`) **avec un titre** : jamais la couleur seule. Clic :
  retour à l'éditeur, élément concerné choisi.
- Le vérificateur tourne en arrière-plan à chaque modification ; ses messages sont des
  **clés de texte + paramètres** (section 05). Un compteur discret sous la feuille de
  l'éditeur renvoie à l'Aperçu (lien teal).

## 4. Installer : destinations

Page « une tâche » à droite d'une liste de destinations :

```
├ DESTINATION 208 (bg-panel, trait orange 3 px) ┬ contenu (content-max 720)                  ┤
│ Copier                                         │ titre (title) + une phrase                 │
│ Logiciel A                                     │ carte : étapes numérotées (puce mono)      │
│ Logiciel B …                                   │ carte : réglages (setting_row + select)     │
│ Fichier                                        │ [Voir le guide]  [Action principale orange] │
```

- **Une destination = une action** : copier (presse-papiers HTML + texte brut), écrire dans
  le dossier du logiciel (vérifier qu'il est fermé), enregistrer un fichier, exporter un
  dossier.
- Les destinations impossibles sur le système sont **masquées** (ex. Outlook classique sous
  Linux), pas grisées.
- Si le vérificateur signale une erreur **bloquante pour cette destination** : bannière
  d'avertissement au-dessus des étapes, lien teal vers l'Aperçu.
- Après l'action : `toast` de réussite et point du logo vert (section 04) ; en cas
  d'échec : bannière d'erreur avec la cause et la marche à suivre.
- Les guides pas à pas sont des pages d'aide traduites dans les 7 langues.

## 5. Contenu produit : règles générales

- Le contenu produit est **séparé de l'interface** : ses couleurs et polices appartiennent
  au document de l'utilisateur (stockées dans le projet), jamais à `rusty_ui::theme`.
- Le générateur est **une fonction pure** (document → texte), testée sans interface, avec
  une sortie **déterministe** (mêmes entrées, même octets).
- Toute valeur saisie est **échappée** à la sortie (HTML, RTF, CSV…) ; les adresses sont
  limitées aux schémas autorisés (`https:`, `mailto:`, `tel:`…).
- Une version **texte brut** accompagne toujours la version riche.

## 6. Fichier projet

- Un **dossier lisible** (TOML + images d'origine), diffable avec git, que l'application
  peut aussi enregistrer en **archive d'un seul fichier** pour l'envoi.
- Les rendus (images 2×, HTML) sont **recalculés**, jamais stockés comme source.
- Éléments réutilisables : un fichier par élément (bloc, modèle), partageable par un simple
  dossier commun ; les droits sont ceux du système de fichiers (cadenas en lecture seule).

## 7. Clavier

En plus de la section 12 : `Ctrl+1` `Ctrl+2` `Ctrl+3` (modes), `↑` `↓` (élément précédent /
suivant), `Alt+↑` `Alt+↓` (déplacer), `Ctrl+D` (dupliquer), `Suppr` (supprimer). En mode
Image : `Entrée` valide l'outil, `Échap` l'annule, `Alt` pendant la gomme restaure
l'original.

## 8. Édition directe sur la feuille

Gestes à la souris sur les éléments du document (composants `rusty_ui::canvas`, kit ≥ v0.18.0) :

- **Déplacer** : glisser un élément le place librement ; une **grille** (pas de 8 px, trait marqué toutes les 5 cases) apparaît pendant le geste et la position s'y cale. La position est affichée près du pointeur (« x 16 · y 48 »). Si le contenu produit ne permet pas le positionnement absolu (e-mail), l'application traduit les positions en lignes et colonnes de tableau et le vérificateur signale les éléments superposés.
- **Redimensionner** : l'élément choisi porte **quatre poignées** aux coins ; tirer un coin change la taille (calée sur la grille), les coins gauche et haut gardent le bord opposé en place. Selon l'élément : largeur seule (image aux proportions gardées), carré (photo, code QR) ou largeur et hauteur.
- **Déposer un fichier** : l'objet sous le pointeur est mis en évidence (fond et contour teal) ; une image déposée sur un objet qui en prend une le remplit, redimensionnée à son cadre ; ailleurs, un nouvel élément est créé.
- **Clic droit** : menu de l'élément : **apparence** (couleur, retour à la couleur du thème, opacité), dupliquer, supprimer. Les mêmes réglages sont dans le panneau des propriétés.
- Une aide d'une ligne sous la feuille rappelle ces gestes.
