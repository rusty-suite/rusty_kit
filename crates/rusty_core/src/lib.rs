//! # rusty_core
//!
//! Fonctions obligatoires de la charte (section 06), communes à toutes les applications :
//! dossier de données portable, langues, réseau, réglages, journal, instance unique,
//! intégration à l'explorateur, secrets chiffrés pour ce compte et mise à jour avec retour
//! arrière. Aucune dépendance graphique.

pub mod compat;
pub mod elevate;
pub mod injection;
pub mod instance;
pub mod journal;
pub mod lang;
pub mod mcp;
pub mod net;
pub mod ocr;
pub mod paths;
pub mod print;
pub mod process;
pub mod secret;
pub mod settings;
pub mod shell;
pub mod signature;
pub mod update;

pub use lang::Lang;
