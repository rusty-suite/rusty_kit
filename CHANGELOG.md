# Changelog

Toutes les modifications notables de ce projet sont documentées ici.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/)
et le projet respecte le [Versionnage sémantique](https://semver.org/lang/fr/) :
`MAJEUR.MINEUR.CORRECTIF`, tags Git `vX.Y.Z` identiques à la version du workspace.

## [Non publié]

## [0.31.0] - 2026-12-31

### Corrigé
- `rusty_server::tls` : le certificat HTTPS n'est plus recréé quand une adresse IP de la machine change (DHCP, VPN, carte réseau) ; seul un changement de noms le recrée, avec la même clé. Avant, chaque changement d'adresse donnait une nouvelle empreinte, refusée par les programmes qui l'avaient mémorisée.

## [0.30.0] - 2026-12-22

### Ajouté
- `rusty_core::shell::DocumentType` : fichiers propres à un programme avec leur icône de document, distincte de celle de l'exe. Windows : un ProgID par extension, icône tirée des ressources de l'exe (`exe,-N`), extension revendiquée seulement si personne d'autre ne l'a (et rendue au retrait). Linux : type MIME déclaré dans `~/.local/share/mime` et icône dans le thème `hicolor` de l'utilisateur.
- `rusty_core::mcp` : connecteur IA local (serveur MCP, réponses JSON) pour qu'un agent utilise les outils d'une application sous les yeux de l'utilisateur. Écoute sur 127.0.0.1 seulement, jeton aléatoire de 256 bits comparé en temps constant, en-têtes `Host` et `Origin` vérifiés (rebinding DNS), requêtes limitées à 1 Mo, JSON-RPC strict ; seuls les outils fournis par l'application sont exposés.
- `tools/icon_render --document <pictogramme.svg> <LIBELLÉ> <dossier> <nom>` : icônes de document de la charte (feuille sombre à coin plié, pictogramme du type, libellé de l'extension dès 32 px), PNG 16 à 256 px et ICO.

## [0.29.0] - 2026-12-21

### Ajouté
- `range_slider` : sélecteur de plage à deux poignées (début, fin) avec curseur de lecture facultatif ; glisser une poignée, glisser la plage entière, ou placer le curseur ; valeurs arrondies au pas donné. Sert à choisir un passage d'une vidéo (boucle, découpe) ou n'importe quel intervalle.
- `zoomable_image` et `ZoomState` : vue d'image zoomable à la molette autour du pointeur, déplacement en glissant, double-clic pour ajuster ; rend le rectangle de l'image pour y dessiner des repères.

## [0.28.0] - 2026-12-19

### Ajouté
- `rusty_server::service` : actions `Stop` et `Start` (et `Service::stop` / `Service::start`). Le serveur en service s'arrête et redémarre depuis la fenêtre du programme sans retirer le service ; « Démarrer avec l'ordinateur » reste actif. Droits d'administration demandés comme pour les autres actions.

### Modifié
- `copy_value` : la valeur complète est annoncée aux lecteurs d'écran (le texte affiché peut être raccourci).

## [0.27.0] - 2026-12-18

### Ajouté
- `rusty_ui::theme::FONT_REGULAR` et `FONT_BOLD` : polices Inter de l'interface, pour dessiner du texte dans une image.
- `rusty_core::ocr` : reconnaissance de texte (OCR intégré à Windows, sans programme lancé ; indisponible ailleurs pour l'instant), sur des octets RGBA bruts ; partagée par rusty_pdf et rusty_photo.
- `rusty_core::injection` : détection des injections de prompt (formules en anglais, français, allemand, italien, balises de conversation, caractères invisibles, texte caché), partagée par rusty_pdf et rusty_photo.

## [0.26.2] - 2026-12-18

### Corrigé
- Bandeaux (`banner`) : dans une carte élargie par un long contenu ou une zone défilante, le bandeau dépassait du cadre et son texte était coupé. Sa largeur est maintenant bornée à la partie visible de la page et le texte passe à la ligne.

## [0.26.1] - 2026-12-17

### Corrigé
- Champs de saisie (`TextField` et champs du kit) : dans une zone défilante, le champ prenait toute la hauteur disponible et devenait un très grand rectangle (fenêtre « Nouveau profil » de rusty_netprofile). Il garde maintenant sa hauteur normale.

## [0.26.0] - 2026-12-14

### Ajouté
- `rusty_core::process` : `pids`, `is_running` et `request_close` savent si un programme tourne et lui demandent poliment de se fermer (comme la croix de sa fenêtre), sans lancer `tasklist` ni `taskkill`. Windows passe par un instantané Toolhelp32 et `WM_CLOSE`, Linux par `/proc` et `SIGTERM`.
- `rusty_core::signature::read_file` : état Authenticode, signataire (nom, empreinte, certificat DER) et certificat d'horodatage d'un fichier, lus par WinTrust sans décider de la confiance. `check_file` s'appuie dessus.

## [0.25.1] - 2026-12-14

### Modifié
- `rusty_ui::open_path` ouvre fichiers et dossiers par `ShellExecuteW` (comme un double-clic) au lieu de lancer `explorer.exe` en ligne de commande. Plus aucun programme système n'est lancé par le kit sous Windows.

## [0.25.0] - 2026-12-14

### Ajouté
- `rusty_core::elevate` : droits d'administration sans programme intermédiaire. `is_elevated` lit le jeton du processus, `relaunch_elevated` relance le programme en administrateur (`ShellExecuteExW` sous Windows, `pkexec` sous Linux), et `run_elevated_and_wait` attend le résultat d'une action ponctuelle. Ce module remplace les copies de `privilege.rs`, qui passaient par PowerShell et `net session`.

### Modifié
- `rusty_server::service` (Windows) : installer, retirer et redémarrer le mode service ne lancent plus PowerShell ni `schtasks`, qui faisaient réagir les antivirus. Le programme se relance lui-même en administrateur (`ShellExecuteExW`, fenêtre UAC), et cette instance (`ADMIN_ARG`, prise en charge par `serve_args`) crée, lance, arrête ou retire la tâche par l'API du Planificateur de tâches. « Installé ? » est lu par la même API. La raison d'un échec est renvoyée à l'interface.


## [0.24.1] - 2026-12-14

### Modifié
- `rusty_core::signature::check_file` vérifie la signature Authenticode par l'API Windows (WinVerifyTrust et CryptoAPI : empreinte du certificat, titulaire, horodatage), sans lancer aucun programme. L'ancien passage par PowerShell `-EncodedCommand` (au démarrage, pour « À propos », et avant chaque mise à jour) déclenchait des alertes des antivirus. La vérification est plus rapide et ne dépend pas du réseau (pas de contrôle de révocation en ligne).


## [0.24.0] - 2026-12-10

### Ajouté
- `rusty_core::print` : **impression d'un PDF sur une imprimante du poste**, papier et orientation lus dans le PDF et transmis à l'imprimante (Windows : rendu par `Windows.Data.Pdf` puis GDI avec un `DEVMODE` ; Linux : CUPS `lp`). `printers()` liste les imprimantes (celle par défaut en premier), `print_pdf()` imprime ; sert aux programmes comme aux serveurs (imprimantes partagées).

## [0.23.0] - 2026-12-10

### Ajouté
- **Standard de compatibilité programme ⇄ serveur** (charte, section 14) : `rusty_core::compat` (`ApiInfo`, `ApiError`, `check`, `check_feature`, `Verdict`, en-tête `X-Rusty-Protocol`) et `rusty_server::compat` (`info_response`, `unknown_api`, `guard`) : seul un vrai conflit de protocole ou une capacité manquante produit un message, qui dit qui mettre à jour ; textes `compat_*` dans les 7 langues.

## [0.22.0] - 2026-12-09

### Ajouté
- `rusty_core::update::spawn_service_updates` : **mises à jour d'un serveur en service** (sans fenêtre) : vérification une minute après le démarrage puis toutes les 6 heures, installation vérifiée (empreinte et signature), puis sortie avec `UPDATED_EXIT_CODE` pour être relancé par le système sur la nouvelle version.

## [0.21.0] - 2026-12-09

### Ajouté
- `rusty_server::service::Controller` : `installed()` (le service démarre-t-il avec l'ordinateur ?) et `offer_default()` (réglage « Démarrer avec l'ordinateur » activé par défaut : installé une fois au premier lancement d'un programme installé, demande de droits affichée, jamais redemandé, jamais en développement).

## [0.20.0] - 2026-12-09

### Ajouté
- `rusty_ui::calendar` : **bouton calendrier** à placer à côté d'un champ (`calendar_button`) : mois en grille, mois précédent / suivant, « Aujourd'hui », date écrite en `jj.mm.aaaa` ; `Date` (lecture des formats courants, jour de la semaine, date du jour) ; textes du kit `calendar`, `previous_month`, `next_month`, `today`, `months`, `weekdays` dans les 7 langues ; fiche Calendar.

## [0.19.0] - 2026-12-07

### Ajouté
- `page_editor::help_badge` : **pastille d'aide « ? »** discrète à côté d'un réglage (texte au survol, bulle qui reste ouverte au clic) ; fiche HelpBadge.

## [0.18.0] - 2026-12-07

### Ajouté
- `rusty_ui::canvas` : **édition directe sur la feuille** (charte, section 13, § 8) : grille de placement visible pendant un geste (`snap_grid`, `snap`), poignées de redimensionnement aux quatre coins (`resize_handles`, `Corner`), bulle de mesure (`measure_tip`), cible de dépôt de fichier et position du pointeur pendant un glisser depuis le système (`drop_target`, `files_hovered`, `file_drag_pointer`), menu d'apparence du clic droit (`appearance_menu` : couleur, opacité ; `swatch`).

## [0.17.0] - 2026-12-06

### Ajouté
- Jetons : badges (`accent-rust-bg`, `-border`, `-text`, `success-text`, `warning-text`), papier (`paper`, `ink`, `ink-muted`, `paper-rule`, `paper-hover`, `paper-edit`, `paper-handle`) et mesures de l'explorateur et de l'éditeur ; section 12 de la charte et fiches des composants.
- Menu latéral avec nombres et alertes (`sidebar_entries`), barre d'outils avec badge (`toolbar_titled`), éléments propres à l'application dans la barre d'état (`status_bar_with`), vignettes indisponibles avec leur raison (`choice_tiles_with`), `switch`, `button_menu`, `button_wide`.
- **Explorateur et éditeur de pages** (charte, section 12) : `rusty_ui::explorer` (sélecteur de source Local ⇄ Serveur, fil d'Ariane replié au-delà de 4 segments, puce du serveur, arbre, tableau d'un dossier qui masque ses dernières colonnes quand la place manque, bandeau de dépôt, aperçu), `rusty_ui::page_editor` (onglets de documents, sliders légendés, zoom, onglets Plan / Pages, entrées du plan, palette d'insertion, actions de l'élément choisi, feuilles, poignées, barre d'insertion), `rusty_ui::marks` (badges de nature, barres de progression, puces de filtre, boutons d'état, étapes d'un assistant) et `rusty_ui::panes` (bandes et colonnes de la zone de travail).

## [0.16.0] - 2026-12-06

### Ajouté
- `rusty_ui::notify` : **cloche de notifications** (`bell_button` : pastille rouge du nombre de non lues, « 99+ », oscillation pendant `RING_SECS` = 5 s) et **bouton de dépôt de fichier** (`drop_button` : bouton de la charte qui s'allume en pointillés `accent-teal` dès qu'un fichier est glissé sur la fenêtre, passe en orange au-dessus de lui avec « Relâcher pour charger », et renvoie les fichiers lâchés dessus). Mêmes concepts que la cloche et la zone d'image de la vue web (`rusty_server`).

## [0.15.1] - 2026-12-06

### Ajouté
- `rusty_server::profile` : zone de l'image de profil (`avatar_drop_html`, `AVATAR_JS`, `AVATAR_CSS`) — image actuelle, bouton de la charte, glisser-déposer (la zone change d'aspect quand un fichier est glissé sur la page, puis au-dessus d'elle), envoi immédiat et image remplacée sur la page sans la recharger.

### Corrigé
- Cloche de notifications : le panneau et le menu « Tout marquer comme lu » s'affichaient en permanence l'un sur l'autre (leur `display` l'emportait sur `hidden`).

## [0.15.0] - 2026-12-05

### Ajouté
- `rusty_server::profile` : espace compte des serveurs (e-mail, image de profil PNG / JPEG / WebP reconnue par son contenu, 512 Ko au plus, secret de double authentification, réglages des notifications par type ; profil par défaut minimal, suit le renommage et la suppression des comptes).
- `rusty_server::totp` : double authentification par code temporaire (RFC 6238, 6 chiffres / 30 s, fenêtre ±1 pas, un code ne sert qu'une fois), secret base32 et adresse `otpauth://` pour les applications d'authentification.
- `rusty_server::notify` : notifications par compte (100 au plus, non lues, tout marquer lu, types coupables) et cloche de la vue web : bouton d'en-tête (`bell_html`), script (`BELL_JS` : pastille rouge, animation de 5 s à l'arrivée, liste, clic droit) et styles (`BELL_CSS`).

## [0.14.0] - 2026-12-04

### Ajouté
- `rusty_core::secret` : secrets enregistrés chiffrés pour le compte de l'utilisateur sur ce poste (`protect` / `unprotect`) — Windows : DPAPI ; autres systèmes : AES-256-GCM, clé aléatoire hors du dossier de données (`~/.config/rusty-suite/secret.key`, droits 600). Pour mémoriser une connexion sans garder le mot de passe en clair.

## [0.13.0] - 2026-12-04

### Modifié
- Mise à jour sous Linux : le fichier publié est le **paquet .deb** (`<programme>_<version>_amd64.deb`, le binaire brut n'est plus publié). Programme installé par le paquet : la nouvelle version s'installe avec `pkexec apt-get install` (droits demandés par le système) ; programme lancé hors paquet : le binaire est extrait du paquet et remplace l'actuel. `asset_name` devient `asset_name_for(base, version)` ; `Release` porte le nom du programme (`base`).

### Corrigé
- `tools/privacy_check.sh` : des routes web voisines (« /api/home/api/… ») ne sont plus prises pour un dossier personnel.

## [0.12.1] - 2026-12-04

### Ajouté
- `rusty_server::service::Controller` : côté interface, lecture de l'état du service en arrière-plan et actions (installer, redémarrer, retirer) sans bloquer la fenêtre.

## [0.12.0] - 2026-12-04

### Ajouté
- `rusty_server::service` : **mode service** des serveurs de la suite : tâche planifiée au démarrage (compte système, relance en cas d'échec, définie en XML) sous Windows, service systemd sous Linux ; lancement sans fenêtre (`--serve --data <dossier>`), fichier d'état écrit par le serveur et lu par l'interface ; installer / retirer / redémarrer avec les droits d'administration demandés au système (UAC, `pkexec`).
- `rusty_ui::service_panel` : panneau commun « Mode service » (état, Installer, Redémarrer, Retirer).

## [0.11.0] - 2026-12-04

### Ajouté
- `rusty_server::splash` : **animation d'ouverture des vues web** (logo du programme qui apparaît, nom, fondu), une fois par navigateur, respectant `prefers-reduced-motion` ; halo à la teinte du programme. Charte : section « Animation d'ouverture des vues web ».

## [0.10.1] - 2026-12-03

### Corrigé
- `dialog` : le corps défile et se limite à la hauteur de l'écran ; sur un petit écran ou avec une mise à l'échelle élevée, le titre, la croix et les boutons restent visibles (fenêtre Paramètres coupée).

## [0.10.0] - 2026-12-03

### Ajouté
- Nouveau crate `rusty_server`, socle serveur commun : mots de passe Argon2id, jetons, sessions web avec jeton anti-CSRF et blocage après trop d'échecs (`auth`), certificat HTTPS auto-signé avec noms de domaine supplémentaires (`tls`), annonce et découverte mDNS (`mdns`), cartes réseau et noms DNS (`net`), en-têtes de sécurité, échappement HTML et cookies de session (`web`).

## [0.9.0] - 2026-12-02

### Ajouté
- `rusty_ui::signature_section` : bloc « signature du programme » et bouton « Exporter le journal » pour les pages À propos propres à une application.

## [0.8.0] - 2026-12-02

### Ajouté
- `rusty_core::signature` : vérification de la signature Authenticode (Windows) par l'empreinte du certificat de Rusty Suite ; `check_self` pour l'exécutable en cours.
- Mise à jour : une nouvelle version non signée par Rusty Suite est refusée sous Windows (`UpdateError::Unsigned`), même avec une somme SHA-256 correcte.
- `rusty_core::journal::export` : export du journal (anciens fichiers compris) avec le dossier personnel et le nom du compte masqués.
- `rusty_ui::about_window_with` : signature du programme avec le sceau officiel de la suite, et bouton « Exporter le journal » (`AboutAction::ExportLog`). `about_window` reste disponible.
- `rusty_ui::KeyHelp`, `shortcut_hint`, `help_window` : touche F1 (appui court : fenêtre d'aide ; maintenue : raccourci de l'élément survolé).
- `rusty_ui::choice_tiles` : vignettes de choix (2 à 4 options exclusives avec icône et légende).
- Textes de langue correspondants dans les 7 langues.

## [0.7.3] - 2026-12-01

### Corrigé
- Mise à jour : une relance rapide de la nouvelle version (fermeture puis réouverture, ou relance en administrateur dans les 20 premières secondes) ne fait plus restaurer l'ancienne version ; la restauration n'a lieu qu'après 3 démarrages sans fonctionnement normal.
- `lang::check_packs` signale un fichier de langue illisible (TOML invalide) : il était ignoré en silence au chargement et l'application affichait ses clés à la place des textes.

## [0.7.2] - 2026-11-30

### Corrigé
- `shell::FileType::request_default` (Windows) : la page « Applications par défaut » est
  ouverte par `ShellExecuteW` (repli sur la page générale) ; `explorer.exe <adresse>`
  ouvrait un dossier quand l'adresse n'était pas reconnue.

## [0.7.1] - 2026-11-30

### Corrigé
- `shell::FileType::is_default` : le programme par défaut est lu dans `UserChoiceLatest`
  (Windows 11 récent, l'ancienne clé `UserChoice` pouvant être périmée) et une
  application choisie par « Ouvrir avec » (`Applications\<app>.exe`) est reconnue.

## [0.7.0] - 2026-11-30

### Ajouté
- `shell` : intégration à l'explorateur de fichiers. `Verb` (entrée du clic droit, sur
  tous les fichiers ou par extension, visible au-delà de 15 fichiers), `FileType` (« Ouvrir
  avec », candidate au programme par défaut, `request_default` ouvre la page des
  Paramètres sous Windows ou associe directement sous Linux). Windows : registre de
  l'utilisateur, sans droits administrateur ; Linux : `.desktop`, `xdg-mime`, menus de
  service Dolphin et scripts Nautilus.

### Modifié
- `update::check_throttled` : vérification à chaque démarrage (au plus une fois par
  15 min au lieu de 24 h) ; une version publiée est vue au lancement suivant.

## [0.6.0] - 2026-11-30

### Ajouté
- `feedback::busy_bar` (barre de travail animée, durée inconnue) et `feedback::working`
  (indicateur + libellé + barre).
- Clés de langue `kit.update_working` et `kit.update_working_help` (7 langues).

### Modifié
- `update_window` : pendant l'installation, animation de travail et message « ne fermez pas » ;
  le bouton « Plus tard » est masqué et la fenêtre reste ouverte.

## [0.5.1] - 2026-11-30

### Corrigé
- `settings::load` : un `settings.toml` illisible est copié en `settings.toml.bak-<horodatage>`
  avant d'être remplacé par les valeurs par défaut (les réglages n'étaient pas récupérables).

## [0.5.0] - 2026-11-29

### Ajouté
- `update::check_throttled`, `update::check_now`, `UpdateStatus` (dont `RateLimited`),
  `update::latest_tag` (avec cache de processus) et `update::asset_url` : résolution de la
  dernière release par la redirection web de github.com, sans api.github.com (limité à
  60 requêtes/h). Une vérification automatique par 24 h au maximum, pause de 6 h après un
  HTTP 403/429. Clés de langue `kit.update_rate_limited`, `kit.update_check_now`, `kit.update_up_to_date`.
- `Logo::showing` et `FINAL_HOLD_SECS` (1 s) : un chargement temporaire reste visible avec
  son statut final (point vert ou rouge) avant de disparaître (charte, 04).

### Modifié
- `update::check` n'appelle plus l'API GitHub (repli unique par lancement seulement) ; la sonde
  réseau de `net` vise github.com.

## [0.4.0] - 2026-11-29

### Ajouté
- `rusty_ui::update_toggle_row` : réglage « Rechercher les mises à jour » prêt à poser dans
  la fenêtre Paramètres, avec ses textes dans les 7 langues du kit.
- `tools/icon_render` : rendu des icônes d'application (PNG 16 à 512 px, ICO, planche
  d'aperçu), voir la charte section 10.
- Tests hors ligne de la mise à jour : choix de la release, noms des fichiers, `SHA256SUMS`.

### Corrigé
- Après une mise à jour, la nouvelle version relancée se prenait pour une deuxième
  instance et se fermait : elle attend maintenant la fermeture de l'ancienne (5 s au plus).

## [0.3.4] - 2026-11-29

### Corrigé
- `path_field` : en mode édition, le focus n'est plus redemandé à chaque image ; il est
  de nouveau possible de cliquer dans un autre champ (ex. « Nom dans l'adresse »).

## [0.3.3] - 2026-11-28

### Corrigé
- `privacy_check.sh` : les profils système de Windows (`Default`, `Public`) ne sont plus
  signalés ; le résultat est donné pour chaque fichier ; le nom du compte n'est cherché
  que dans un chemin (un nom court donnait de faux positifs).

## [0.3.2] - 2026-11-28

### Ajouté
- `tools/release_build.sh` : compilation de publication sans chemin personnel dans les
  binaires (`--remap-path-prefix`).
- `tools/privacy_check.sh` : contrôle bloquant avant publication (binaires et commits).

### Corrigé
- Exemple de chemin de la fiche PathField : nom neutre.

## [0.3.1] - 2026-11-28

### Corrigé
- `setting_row` : un texte d'aide long passe à la ligne au lieu de glisser sous le
  contrôle (largeur réservée : `SETTING_CONTROL_WIDTH`).

## [0.3.0] - 2026-11-28

### Ajouté
- `rusty_ui::icons::with_text` : libellé « icône + texte » (police des icônes et police
  Inter dans un seul libellé, couleur du widget conservée). Évite qu'une icône écrite dans
  un texte ordinaire s'affiche comme un mauvais caractère.
- `rusty_ui::icons::phosphor` : jeu Phosphor complet pour les symboles pas encore au catalogue.

## [0.2.0] - 2026-11-28

### Ajouté
- `rusty_logo` : exemple `render_icons` qui génère les icônes PNG du logo officiel (point
  teal) et du logo d'application (point blanc), de 16 à 1024 px, dans `docs/ressources/logo/png`.
- `rusty_ui` : les composants communs déclarent leur zone clavier ; le contour et le badge
  de la zone s'affichent avec Alt+1 à Alt+5 et F6 sans code dans les applications.

## [0.1.1] - 2026-11-28

### Corrigé
- Langues : les packs locaux sont remplacés par ceux du programme quand sa version change
  (`install_local` reçoit la version) ; un ancien fichier local ne masque plus les textes récents.
- Langues : un pack distant plus ancien que le programme (clés manquantes) est ignoré
  (`refresh_remote` reçoit les packs intégrés).
- Langues : le pack anglais historique `EN_en.default.toml` est accepté depuis les dépôts.

## [0.1.0] - 2026-11-28

Première version.

### Ajouté
- `rusty_logo` : logo animé de la charte (8 animations, 4 statuts), repris du kit de charte.
- `rusty_ui` : thème egui 0.31 généré depuis `tokens.json`, polices embarquées (Inter,
  JetBrains Mono, icônes Phosphor), composants de la charte (en-tête, menu latéral, barre
  d'outils, barre d'état, boutons, bouton d'action avec état, sliders 2 et 3 positions,
  liste, champs texte / mot de passe / chemin, valeur copiable, zone de dépôt, carte de
  fichier, bannières, notifications, barre de progression, dialogues), navigation clavier
  par zones (Alt+1 à Alt+5, F6, F1), fenêtres Langue, À propos et Mise à jour, galerie.
- `rusty_core` : dossier de données portable, langues par couches (7 langues, packs
  communs du kit, mise à jour depuis GitHub), vérification du réseau, réglages, journal
  avec rotation et rapport de plantage, instance unique, mise à jour avec contrôle SHA-256
  et retour arrière automatique.
- Charte de la suite dans `docs/charte`.

[Non publié]: https://github.com/rusty-suite/rusty_kit/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/rusty-suite/rusty_kit/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/rusty-suite/rusty_kit/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/rusty-suite/rusty_kit/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/rusty-suite/rusty_kit/releases/tag/v0.1.0
