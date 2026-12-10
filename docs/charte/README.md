# Rusty Suite - Charte d'interface

Charte commune à toutes les applications de la suite Rusty Suite (github.com/rusty-suite). Elle fixe l'apparence, les composants, les interactions et les fonctions obligatoires, pour que chaque nouvelle application reste cohérente avec les autres. Elle s'adresse à la personne qui conçoit et à l'agent qui code une nouvelle application.

**Statut :** version 0.1, en cours de validation. Les points encore ouverts sont signalés par « À valider ».

## Ordre de lecture pour un agent

1. Ce document (principes, fondations, règles générales).
2. `tokens.json` : toutes les valeurs (couleurs, typographie, espacements, rayons, tailles). Aucune valeur ne doit être écrite en dur ailleurs que dans le module de thème.
3. Les sections, dans l'ordre :
   - **01 Mise en page** : les deux pages types et les zones communes.
   - **02 Interactions** : souris, copie, édition, défilement, retours visuels.
   - **03 Clavier** : zones, raccourcis, touches réservées.
   - **04 Animations** : une animation par usage et les statuts du point du logo.
   - **05 Langues et textes** : multilingue, longueur des textes, packs de langue.
   - **06 Fonctionnalités obligatoires** : ce que chaque application doit embarquer.
   - **07 Implémentation egui** : correspondance entre la charte et le code Rust.
   - **08 Ressources et code** : éléments du logo séparés et crate `rusty_logo`.
   - **12 Explorateur et éditeur de pages** : applications qui trouvent des documents (local ou serveur) et les modifient sous forme de feuilles.
   - **13 Retouche d'image, aperçu de rendu et installation** : applications qui produisent un contenu pour un autre logiciel (mode Image non destructif, rendu simulé par cible et vérifications, destinations d'installation) ; exemple : Rusty Signature.
   - **14 Compatibilité entre un programme et son serveur** : numéro de protocole et capacités (`/api/info`, en-tête `X-Rusty-Protocol`), erreurs standard `unknown_api` / `client_too_old`, message qui dit qui mettre à jour ; règles d'évolution d'une API. Code commun : `rusty_core::compat`, `rusty_server::compat`.
4. La fiche de chaque composant (onglet Composants) avant de l'utiliser.

## Principes

- **Cohérence avant originalité.** Une application de la suite se reconnaît à son en-tête, sa barre d'état, ses notifications et ses fenêtres communes. Seul le contenu central change d'une application à l'autre.
- **Une action principale par vue.** Elle est en orange (`accent-rust`) et c'est la seule.
- **Tout texte est une variable.** Aucun texte affiché n'est écrit dans le code : il vient du pack de langue actif. Les composants s'adaptent à la longueur du texte, jamais l'inverse.
- **Le statut se voit sans lire.** Le point du logo et le bouton d'action changent de couleur selon l'état (repos, en cours, réussi, erreur).
- **Utilisable au clavier seul.** Chaque zone est atteignable par un raccourci et chaque action souris a son équivalent clavier.
- **Sobriété.** Thème sombre, trait fin, pas de dégradés décoratifs, pas d'emoji décoratifs.

## Couleurs

Thème unique sombre, dérivé du logo. Les valeurs exactes sont dans `tokens.json`.

| Rôle | Token | Usage |
|---|---|---|
| Fond fenêtre | `bg-window` | Fond général et zones de contenu |
| Panneaux | `bg-panel` | Cartes, en-tête, menu, barre d'état |
| Surélevé | `bg-raised` | Boutons secondaires, survol, élément actif, notifications |
| Saisie | `bg-input` | Champs, listes, journaux |
| Bordures | `border`, `border-strong` | Séparateurs, contours de contrôles |
| Texte | `text-primary`, `text-secondary`, `text-muted` | Valeurs, libellés, aides |
| Action principale | `accent-rust` (+ `-hover`, `-active`) | Bouton principal, slider actif, menu actif |
| Focus et liens | `accent-teal`, `accent-teal-text` | Anneau de focus, liens, hash, chemins |
| Statuts | `status-idle`, `warning`, `success`, `danger` | Repos, en cours, réussi, erreur |
| Progression | `progress` | Barres de progression |

Règles :

- Le texte posé sur `accent-rust`, `warning`, `success` ou `danger` utilise toujours `on-accent` (foncé), pour un contraste suffisant sur les quatre couleurs.
- Les états d'une bannière utilisent un fond teinté (`*-bg`), une bordure (`*-border`) et une icône à la couleur d'état. Le texte reste en couleurs neutres.
- `text-muted` n'est jamais utilisé en dessous de 12 px.
- Les couleurs `zone-*` servent uniquement au schéma de navigation clavier (aide F1), jamais dans l'interface normale.

## Typographie

- **Inter** pour toute l'interface, **JetBrains Mono** pour les chemins, hash, adresses IP, versions et journaux.
- Échelle : `title` 22, `heading` 16, `body` 14, `label` 13, `caption` 12, `mono` 13, `mono-small` 11 (px).
- Aucun texte sous 11 px. Les titres de groupes utilisent `overline` (majuscules, interlettrage 0,08 em).
- Dans l'application, les deux polices sont embarquées dans le binaire (voir 07 Implémentation egui).

## Espacements, rayons, tailles

- Espacements sur une grille de 4 px : `space-1` (4) à `space-8` (32).
- Rayons : 4 (puces), 6 (contrôles), 10 (cartes, panneaux, sliders), 14 (fenêtres), pilule (badges).
- Tailles fixes : bouton 30 px de haut, champ 32 px, bouton icône 28 px, en-tête 56 px, barre d'état 28 px, menu latéral 208 px (56 px réduit), contenu d'une page une tâche 720 px maximum.
- **Largeur des boutons : jamais fixe.** Padding de 12 px de chaque côté, largeur minimale 64 px, la largeur réelle suit le texte de la langue active.

## Iconographie

- Trait fin monochrome, style Phosphor Regular, à la couleur du texte. L'accent n'est utilisé que pour signaler un état (vert valide, rouge erreur, jaune attention, teal info, orange œil maintenu).
- **Interdit :** les emoji décoratifs. Un symbole n'est autorisé que s'il représente une chose précise (fichier, dossier, paramètres, langue...).
- Taille : 16 px dans les boutons et menus, 18 à 20 px dans les en-têtes, 26 px dans les planches de référence.
- Bouton icône seule : 28 px, infobulle traduite obligatoire.
- Catalogue des symboles autorisés (nom de clé, nom Phosphor proposé, à vérifier dans le catalogue Phosphor) :

| Groupe | Clés |
|---|---|
| Général | FILE, FOLDER, GEAR, GLOBE, REFRESH, DOWNLOAD, UPDATE, ROLLBACK, CHECK, ERROR, WARNING, INFO, COPY, TRASH, SEARCH, CLOSE, SHIELD, LOG |
| Mot de passe | EYE (repos, masqué), EYE_CLOSED (clignement), EYE_RIGHT (maintenu, visible) |
| Réseau | NETWORK, OFFLINE, ETHERNET, SERVER, ROUTER, TOPOLOGY, CLOUD, LINK, SIGNAL, VPN, FIREWALL, PULSE, TRANSFER, IP, ANTENNA, DNS |
| Systèmes | WINDOWS_LOGO, APPLE_LOGO, LINUX_LOGO (glyphes officiels de la police Phosphor, jamais redessinés) |

## Logo

- Fichiers dans le groupe d'assets **Logos** :
  - `rusty-suite-logo.svg` : logo officiel, point teal (site, GitHub, documents) ;
  - `rusty-suite-logo-app.svg` : logo d'application au repos, point blanc.
- Dans une application, le point du logo indique le statut global : blanc au repos, jaune en cours, vert réussi, rouge erreur (voir 04 Animations).
- Le logo n'est jamais déformé, recoloré (hors point de statut) ni posé sur un fond clair.

## Accessibilité

- Contraste du texte : 4,5:1 minimum (3:1 au-dessus de 24 px), y compris pour les aides grises.
- Focus clavier toujours visible : anneau `accent-teal` de 2 px, décalé de 2 px.
- Cibles cliquables : 28 px minimum.
- Les couleurs qui doivent être distinguées diffèrent aussi en luminosité, pas seulement en teinte. Un statut n'est jamais indiqué par la couleur seule : icône ou texte en plus.

## Ce que l'application fournit

La charte définit l'apparence et le comportement. Chaque application fournit : son nom, sa description courte, son numéro de version, ses clés de texte dans les packs de langue, son contenu central et son action principale.
