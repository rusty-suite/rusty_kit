//! Valeurs de la charte Rusty Suite, générées depuis `docs/charte/tokens.json`.
//! NE PAS MODIFIER À LA MAIN : lancer `python tools/gen_tokens.py`.
#![allow(dead_code)]

use egui::Color32;

// ── Couleurs ─────────────────────────────────────────────────────────────
/// Fond de la fenêtre et des zones de contenu.
pub const BG_WINDOW: Color32 = Color32::from_rgb(11, 17, 32);
/// Panneaux, cartes, en-tête, menu latéral, barre d'état. Couleur du fond du logo.
pub const BG_PANEL: Color32 = Color32::from_rgb(17, 24, 39);
/// Boutons secondaires, survol, élément actif du menu, notifications.
pub const BG_RAISED: Color32 = Color32::from_rgb(26, 35, 51);
/// Fond des champs de saisie, listes déroulantes, journaux.
pub const BG_INPUT: Color32 = Color32::from_rgb(15, 23, 42);
/// Bordure par défaut des panneaux, champs et séparateurs.
pub const BORDER: Color32 = Color32::from_rgb(38, 48, 66);
/// Bordure des boutons secondaires, des notifications et des contrôles mis en avant.
pub const BORDER_STRONG: Color32 = Color32::from_rgb(59, 74, 99);
/// Fond d'un slider en position inactive.
pub const SLIDER_OFF: Color32 = Color32::from_rgb(74, 90, 117);
/// Titres, valeurs, texte principal sur bg-window, bg-panel et bg-raised.
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
/// Libellés, descriptions, icônes au repos.
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(163, 174, 191);
/// Textes d'aide, métadonnées, éléments désactivés. Minimum 12 px.
pub const TEXT_MUTED: Color32 = Color32::from_rgb(127, 139, 160);
/// Action principale, slider actif, élément actif du menu, logo. Texte posé dessus : on-accent.
pub const ACCENT_RUST: Color32 = Color32::from_rgb(249, 115, 22);
/// Survol de l'action principale.
pub const ACCENT_RUST_HOVER: Color32 = Color32::from_rgb(251, 138, 60);
/// Action principale pressée.
pub const ACCENT_RUST_ACTIVE: Color32 = Color32::from_rgb(234, 88, 12);
/// Fond teinté orange : badge « Ma copie », zone de dépôt survolée.
pub const ACCENT_RUST_BG: Color32 = Color32::from_rgb(42, 26, 14);
/// Bordure teintée orange (badge « Ma copie »).
pub const ACCENT_RUST_BORDER: Color32 = Color32::from_rgb(124, 61, 18);
/// Texte orange clair posé sur accent-rust-bg.
pub const ACCENT_RUST_TEXT: Color32 = Color32::from_rgb(253, 186, 116);
/// Anneau de focus clavier (2 px, décalage 2 px), info.
pub const ACCENT_TEAL: Color32 = Color32::from_rgb(20, 184, 166);
/// Liens, hash, chemins détectés, boutons discrets.
pub const ACCENT_TEAL_TEXT: Color32 = Color32::from_rgb(45, 212, 191);
/// Texte et icônes posés sur accent-rust, warning, success et danger.
pub const ON_ACCENT: Color32 = Color32::from_rgb(17, 24, 39);
/// Point du logo au repos, pastille des sliders.
pub const STATUS_IDLE: Color32 = Color32::from_rgb(248, 250, 252);
/// Traitement en cours : bouton d'action, point du logo, avertissements.
pub const WARNING: Color32 = Color32::from_rgb(234, 179, 8);
/// Réussite : bouton d'action, point du logo, bannière, réseau en ligne.
pub const SUCCESS: Color32 = Color32::from_rgb(34, 197, 94);
/// Erreur : bouton d'action, point du logo, bannière, bouton de confirmation destructive.
pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);
/// Barre de progression et indicateurs en cours sans statut.
pub const PROGRESS: Color32 = Color32::from_rgb(56, 189, 248);
/// Fond de la bannière de réussite.
pub const SUCCESS_BG: Color32 = Color32::from_rgb(15, 42, 28);
/// Bordure de la bannière de réussite.
pub const SUCCESS_BORDER: Color32 = Color32::from_rgb(31, 107, 62);
/// Texte vert clair posé sur success-bg (badges).
pub const SUCCESS_TEXT: Color32 = Color32::from_rgb(134, 239, 172);
/// Fond de la bannière d'erreur et du bouton destructif.
pub const DANGER_BG: Color32 = Color32::from_rgb(42, 20, 22);
/// Bordure de la bannière d'erreur.
pub const DANGER_BORDER: Color32 = Color32::from_rgb(127, 42, 45);
/// Texte du bouton destructif et des messages d'erreur de champ.
pub const DANGER_TEXT: Color32 = Color32::from_rgb(252, 165, 165);
/// Fond de la bannière d'avertissement.
pub const WARNING_BG: Color32 = Color32::from_rgb(42, 36, 16);
/// Bordure de la bannière d'avertissement.
pub const WARNING_BORDER: Color32 = Color32::from_rgb(107, 90, 22);
/// Texte jaune clair posé sur warning-bg (badges).
pub const WARNING_TEXT: Color32 = Color32::from_rgb(253, 224, 71);
/// Fond de la bannière d'information.
pub const INFO_BG: Color32 = Color32::from_rgb(14, 38, 36);
/// Bordure de la bannière d'information.
pub const INFO_BORDER: Color32 = Color32::from_rgb(28, 95, 88);
/// Feuille de papier d'un éditeur de pages (rendu d'impression, même en thème sombre).
pub const PAPER: Color32 = Color32::from_rgb(255, 255, 255);
/// Texte imprimé sur paper.
pub const INK: Color32 = Color32::from_rgb(29, 35, 48);
/// Texte secondaire imprimé sur paper (notes, numéros de page, lignes terminées).
pub const INK_MUTED: Color32 = Color32::from_rgb(107, 114, 128);
/// Filets et soulignés sur paper.
pub const PAPER_RULE: Color32 = Color32::from_rgb(217, 221, 228);
/// Survol d'une ligne sur paper (mode édition).
pub const PAPER_HOVER: Color32 = Color32::from_rgb(241, 245, 249);
/// Fond de la ligne en cours de modification sur paper.
pub const PAPER_EDIT: Color32 = Color32::from_rgb(240, 253, 250);
/// Poignée de déplacement d'une ligne dans la marge de paper.
pub const PAPER_HANDLE: Color32 = Color32::from_rgb(196, 201, 210);
/// Schéma clavier uniquement : zone 1 Menu.
pub const ZONE_MENU: Color32 = Color32::from_rgb(56, 189, 248);
/// Schéma clavier uniquement : zone 2 Barre d'outils.
pub const ZONE_TOOLBAR: Color32 = Color32::from_rgb(249, 115, 22);
/// Schéma clavier uniquement : zone 3 Contenu.
pub const ZONE_CONTENT: Color32 = Color32::from_rgb(34, 197, 94);
/// Schéma clavier uniquement : zone 4 Barre d'état.
pub const ZONE_STATUS: Color32 = Color32::from_rgb(167, 139, 250);
/// Schéma clavier uniquement : zone 5 Notifications.
pub const ZONE_NOTIFY: Color32 = Color32::from_rgb(244, 114, 182);

// ── Typographie (taille, interligne en points ; graisse CSS) ─────────────
/// Titre de page, nom de l'app dans l'en-tête (18 px).
pub const FONT_TITLE_SIZE: f32 = 22.0;
pub const FONT_TITLE_LINE: f32 = 28.0;
pub const FONT_TITLE_WEIGHT: u16 = 700;
/// Titre de section, titre de fenêtre.
pub const FONT_HEADING_SIZE: f32 = 16.0;
pub const FONT_HEADING_LINE: f32 = 22.0;
pub const FONT_HEADING_WEIGHT: u16 = 600;
/// Texte courant, libellés de réglages.
pub const FONT_BODY_SIZE: f32 = 14.0;
pub const FONT_BODY_LINE: f32 = 20.0;
pub const FONT_BODY_WEIGHT: u16 = 400;
/// Boutons, notifications, menu.
pub const FONT_LABEL_SIZE: f32 = 13.0;
pub const FONT_LABEL_LINE: f32 = 18.0;
pub const FONT_LABEL_WEIGHT: u16 = 500;
/// Aides, métadonnées, barre d'état. Jamais plus petit.
pub const FONT_CAPTION_SIZE: f32 = 12.0;
pub const FONT_CAPTION_LINE: f32 = 16.0;
pub const FONT_CAPTION_WEIGHT: u16 = 400;
/// Titres de groupes en majuscules.
pub const FONT_OVERLINE_SIZE: f32 = 12.0;
pub const FONT_OVERLINE_LINE: f32 = 16.0;
pub const FONT_OVERLINE_WEIGHT: u16 = 600;
/// Chemins, hash, adresses IP, versions.
pub const FONT_MONO_SIZE: f32 = 13.0;
pub const FONT_MONO_LINE: f32 = 18.0;
pub const FONT_MONO_WEIGHT: u16 = 400;
/// Journal détaillé, puces de version.
pub const FONT_MONO_SMALL_SIZE: f32 = 11.0;
pub const FONT_MONO_SMALL_LINE: f32 = 16.0;
pub const FONT_MONO_SMALL_WEIGHT: u16 = 400;

// ── spacing ─────────────────────────────────────────────────────────
/// Écart icône-texte serré, padding de puce.
pub const SPACE_1: f32 = 4.0;
/// Écart entre boutons, entre libellé et champ.
pub const SPACE_2: f32 = 8.0;
/// Padding horizontal des boutons, écart dans les cartes.
pub const SPACE_3: f32 = 12.0;
/// Padding des cartes et panneaux, écart entre sections.
pub const SPACE_4: f32 = 16.0;
/// Marge du contenu principal.
pub const SPACE_6: f32 = 24.0;
/// Marge des fenêtres et planches.
pub const SPACE_8: f32 = 32.0;

// ── radius ─────────────────────────────────────────────────────────
/// Puces, petits boutons de la barre d'état.
pub const RADIUS_SM: f32 = 4.0;
/// Boutons, champs, éléments du menu.
pub const RADIUS_MD: f32 = 6.0;
/// Cartes, panneaux, bannières, sliders.
pub const RADIUS_LG: f32 = 10.0;
/// Fenêtres de dialogue.
pub const RADIUS_XL: f32 = 14.0;
/// Puces de version, badges.
pub const RADIUS_PILL: f32 = 999.0;

// ── size ─────────────────────────────────────────────────────────
/// Hauteur des boutons.
pub const CONTROL_HEIGHT: f32 = 30.0;
/// Hauteur des champs et listes.
pub const FIELD_HEIGHT: f32 = 32.0;
/// Bouton icône seule.
pub const ICON_BUTTON: f32 = 28.0;
/// Largeur minimale d'un bouton, la largeur réelle suit le texte.
pub const BUTTON_MIN_WIDTH: f32 = 64.0;
/// En-tête et barre d'outils.
pub const HEADER_HEIGHT: f32 = 56.0;
/// Barre d'état.
pub const STATUSBAR_HEIGHT: f32 = 28.0;
/// Menu latéral ouvert.
pub const SIDEBAR_WIDTH: f32 = 208.0;
/// Menu latéral réduit aux icônes.
pub const SIDEBAR_COLLAPSED: f32 = 56.0;
/// Largeur max du contenu d'une page une tâche.
pub const CONTENT_MAX: f32 = 720.0;
/// Hauteur d'un badge de nature (pilule).
pub const BADGE_HEIGHT: f32 = 20.0;
/// Hauteur d'une rangée de l'arbre d'un explorateur.
pub const TREE_ROW: f32 = 28.0;
/// Hauteur d'une rangée du tableau d'un explorateur.
pub const TABLE_ROW: f32 = 38.0;
/// Hauteur de la barre d'un explorateur (source, fil d'Ariane, recherche).
pub const EXPLORER_BAR: f32 = 48.0;
/// Largeur de la colonne arbre d'un explorateur.
pub const TREE_WIDTH: f32 = 232.0;
/// Largeur de la colonne aperçu d'un explorateur.
pub const PREVIEW_WIDTH: f32 = 300.0;
/// Hauteur de la rangée d'onglets d'un éditeur de pages.
pub const TABS_ROW: f32 = 42.0;
/// Hauteur de la rangée d'outils d'un éditeur de pages.
pub const TOOLS_ROW: f32 = 46.0;
/// Largeur par défaut de la colonne Plan / Pages (réglable 160 à 280).
pub const OUTLINE_WIDTH: f32 = 200.0;
/// Largeur du panneau contextuel droit d'un éditeur de pages.
pub const PROPS_WIDTH: f32 = 280.0;
/// Écart entre deux feuilles dans la zone des pages.
pub const PAGE_GAP: f32 = 18.0;

// ── Ombres (décalage y, flou, opacité du noir) ───────────────────────────
/// Notifications.
pub const SHADOW_TOAST_Y: f32 = 8.0;
pub const SHADOW_TOAST_BLUR: f32 = 24.0;
pub const SHADOW_TOAST_ALPHA: f32 = 0.4;
/// Fenêtres de dialogue.
pub const SHADOW_DIALOG_Y: f32 = 20.0;
pub const SHADOW_DIALOG_BLUR: f32 = 50.0;
pub const SHADOW_DIALOG_ALPHA: f32 = 0.5;
