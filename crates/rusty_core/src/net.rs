//! Vérification du réseau (charte, 06) : au démarrage et avant chaque téléchargement.
//! Aucune fonction locale ne dépend du résultat.

use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

/// Adresse sondée : l'API GitHub, d'où viennent les langues et les mises à jour.
const PROBE_URL: &str = "https://api.github.com";

/// `true` si GitHub répond (requête HEAD, 5 s au plus). Bloquant.
pub fn is_online(user_agent: &str) -> bool {
    match ureq::head(PROBE_URL).set("User-Agent", user_agent).timeout(Duration::from_secs(5)).call() {
        Ok(_) => true,
        // Une réponse HTTP d'erreur prouve quand même que le réseau fonctionne.
        Err(ureq::Error::Status(_, _)) => true,
        Err(_) => false,
    }
}

/// Lance la vérification dans un fil séparé ; le résultat arrive sur le récepteur.
pub fn check_in_background(user_agent: String) -> Receiver<bool> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(is_online(&user_agent));
    });
    rx
}
