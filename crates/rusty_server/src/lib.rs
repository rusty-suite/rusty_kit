//! Socle serveur de la suite Rusty Suite, commun aux programmes qui offrent une vue web
//! (rusty_share, rusty_checklist…) :
//!
//! - [`auth`] : mots de passe (Argon2id), jetons aléatoires, sessions web, limitation des
//!   essais de connexion par adresse ;
//! - [`tls`] : certificat HTTPS auto-signé créé au premier démarrage, avec son empreinte ;
//! - [`mdns`] : annonce du serveur sur le réseau local (`<machine>.local`, services DNS-SD) ;
//! - [`net`] : cartes réseau et adresses de l'ordinateur, nom de machine valide pour le DNS ;
//! - [`web`] : en-têtes de sécurité des pages, échappement HTML et des adresses ;
//! - [`splash`] : animation d'ouverture des vues web (logo du programme), une fois par navigateur ;
//! - [`service`] : mode service (démarrage avec l'ordinateur, relance, état lu par l'interface) ;
//! - [`profile`] : espace compte (e-mail, image de profil, double authentification, réglages
//!   des notifications) ;
//! - [`totp`] : codes temporaires de la double authentification (RFC 6238) ;
//! - [`notify`] : notifications par compte et cloche de la vue web (script, styles, bouton).
//!
//! Le serveur HTTP lui-même (routes) reste dans chaque programme : ce crate ne fournit que
//! ce qui doit être identique partout, pour que la sécurité soit la même dans toute la suite.

pub mod auth;
pub mod compat;
pub mod mdns;
pub mod net;
pub mod notify;
pub mod profile;
pub mod service;
#[cfg(windows)]
mod service_win;
pub mod splash;
pub mod tls;
pub mod totp;
pub mod web;
