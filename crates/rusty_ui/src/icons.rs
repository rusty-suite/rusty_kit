//! Catalogue des symboles autorisés par la charte (README, Iconographie), en police Phosphor.
//!
//! Les applications n'utilisent que ces constantes : un symbole représente une chose
//! précise (fichier, dossier, paramètres…), jamais une décoration. Pour un nouveau
//! symbole, l'ajouter ici et dans la charte.

use egui_phosphor::regular as ph;

/// Famille de police réservée aux icônes : Phosphor seule, car Inter possède aussi des
/// glyphes dans la zone privée d'Unicode et masquerait les icônes en repli.
pub const ICON_FAMILY: &str = "rusty-icons";

/// Police d'icône de la taille donnée (16 px boutons/menus, 18-20 px en-têtes).
pub fn font(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(ICON_FAMILY.into()))
}

/// Icône en texte enrichi (ex. dans un `ui.label`).
pub fn rich(icon: &str, size: f32) -> egui::RichText {
    egui::RichText::new(icon).font(font(size))
}

// Général
pub const FILE: &str = ph::FILE;
pub const FOLDER: &str = ph::FOLDER;
pub const GEAR: &str = ph::GEAR;
pub const GLOBE: &str = ph::GLOBE;
pub const REFRESH: &str = ph::ARROWS_CLOCKWISE;
pub const DOWNLOAD: &str = ph::DOWNLOAD_SIMPLE;
pub const UPDATE: &str = ph::ARROW_CIRCLE_UP;
pub const ROLLBACK: &str = ph::ARROW_COUNTER_CLOCKWISE;
pub const CHECK: &str = ph::CHECK;
pub const ERROR: &str = ph::X_CIRCLE;
pub const WARNING: &str = ph::WARNING;
pub const INFO: &str = ph::INFO;
pub const COPY: &str = ph::COPY;
pub const TRASH: &str = ph::TRASH;
pub const SEARCH: &str = ph::MAGNIFYING_GLASS;
pub const CLOSE: &str = ph::X;
pub const SHIELD: &str = ph::SHIELD_CHECK;
pub const LOG: &str = ph::SCROLL;

// Mot de passe (états de l'œil du champ mot de passe)
pub const EYE: &str = ph::EYE;
pub const EYE_CLOSED: &str = ph::EYE_CLOSED;
/// Œil maintenu (texte visible) : Phosphor n'a pas d'œil « regard à droite »,
/// la charte le distingue par la couleur accent-rust.
pub const EYE_RIGHT: &str = ph::EYE;

// Réseau
pub const NETWORK: &str = ph::NETWORK;
pub const OFFLINE: &str = ph::WIFI_SLASH;
pub const ETHERNET: &str = ph::PLUGS_CONNECTED;
pub const SERVER: &str = ph::HARD_DRIVES;
/// Phosphor 0.9 n'a pas de glyphe « routeur » : borne Wi-Fi.
pub const ROUTER: &str = ph::WIFI_HIGH;
pub const TOPOLOGY: &str = ph::TREE_STRUCTURE;
pub const CLOUD: &str = ph::CLOUD;
pub const LINK: &str = ph::LINK;
pub const SIGNAL: &str = ph::CELL_SIGNAL_FULL;
pub const VPN: &str = ph::LOCK_KEY;
pub const FIREWALL: &str = ph::WALL;
pub const PULSE: &str = ph::PULSE;
pub const TRANSFER: &str = ph::ARROWS_LEFT_RIGHT;
pub const IP: &str = ph::HASH;
pub const ANTENNA: &str = ph::BROADCAST;
pub const DNS: &str = ph::ADDRESS_BOOK;

// Systèmes (glyphes officiels de la police, jamais redessinés)
pub const WINDOWS_LOGO: &str = ph::WINDOWS_LOGO;
pub const APPLE_LOGO: &str = ph::APPLE_LOGO;
pub const LINUX_LOGO: &str = ph::LINUX_LOGO;

// Navigation des composants communs
pub const CARET_LEFT: &str = ph::CARET_LEFT;
pub const CARET_RIGHT: &str = ph::CARET_RIGHT;
pub const CARET_DOWN: &str = ph::CARET_DOWN;
pub const KEYBOARD: &str = ph::KEYBOARD;
