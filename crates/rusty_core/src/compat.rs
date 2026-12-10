//! Standard Rusty Suite : **compatibilité entre un programme et son serveur**.
//!
//! Le programme et le serveur sont mis à jour séparément : un écart de version n'est un
//! problème que s'il change le protocole. On compare donc un **numéro de protocole**, pas les
//! versions des programmes :
//!
//! - le serveur publie [`ApiInfo`] sur [`INFO_PATH`] : son programme, sa version, son
//!   protocole, le protocole minimal des programmes qu'il accepte, et ses **capacités**
//!   (fonctions ajoutées au fil des versions, par exemple `copies`, `finish`) ;
//! - le programme envoie son protocole dans l'en-tête [`PROTOCOL_HEADER`] de chaque requête ;
//! - le serveur répond par une [`ApiError`] standard : `unknown_api` (404, fonction qu'il ne
//!   connaît pas) ou `client_too_old` (426, programme trop ancien) ;
//! - le programme juge avec [`check`] (à la connexion) et [`check_feature`] (avant d'utiliser
//!   une fonction) : il affiche seulement un message qui dit **qui mettre à jour**.
//!
//! Règles d'évolution : une fonction ajoutée = une capacité nouvelle (le protocole ne change
//! pas) ; une rupture (requête existante modifiée ou retirée) = protocole + 1, et le serveur
//! remonte `min_client_protocol` seulement quand il ne sait plus servir les anciens
//! programmes. Un serveur ou un programme plus ancien que ce standard (sans [`ApiInfo`] ni
//! en-tête) continue de marcher : il est traité comme protocole 0 sans capacités.

use serde::{Deserialize, Serialize};

/// En-tête envoyé par le programme : son numéro de protocole.
pub const PROTOCOL_HEADER: &str = "X-Rusty-Protocol";
/// Adresse où le serveur publie son [`ApiInfo`] (sans connexion : aucune donnée privée).
pub const INFO_PATH: &str = "/api/info";
/// Erreur standard : fonction inconnue du serveur.
pub const UNKNOWN_API: &str = "unknown_api";
/// Erreur standard : programme trop ancien pour ce serveur.
pub const CLIENT_TOO_OLD: &str = "client_too_old";

/// Ce que le serveur dit de lui-même.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiInfo {
    /// Programme serveur (`rusty_checklist_server`).
    pub app: String,
    /// Sa version (`0.14.0`).
    pub version: String,
    /// Protocole qu'il parle.
    pub protocol: u32,
    /// Protocole minimal des programmes qu'il accepte.
    #[serde(default)]
    pub min_client_protocol: u32,
    /// Fonctions qu'il connaît (noms courts, stables).
    #[serde(default)]
    pub features: Vec<String>,
}

impl ApiInfo {
    pub fn has(&self, feature: &str) -> bool {
        self.features.iter().any(|f| f == feature)
    }
}

/// Réponse d'erreur standard du serveur (corps JSON).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    /// [`UNKNOWN_API`] ou [`CLIENT_TOO_OLD`].
    pub error: String,
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub protocol: u32,
    #[serde(default)]
    pub min_client_protocol: u32,
}

impl ApiError {
    pub fn new(kind: &str, info: &ApiInfo) -> Self {
        Self { error: kind.to_string(), app: info.app.clone(), version: info.version.clone(), protocol: info.protocol, min_client_protocol: info.min_client_protocol }
    }

    /// Lit une réponse d'erreur ; `None` si ce n'est pas une erreur standard (serveur ancien).
    pub fn parse(body: &str) -> Option<Self> {
        serde_json::from_str::<Self>(body).ok().filter(|e| e.error == UNKNOWN_API || e.error == CLIENT_TOO_OLD)
    }

    /// Verdict correspondant (qui mettre à jour).
    pub fn verdict(&self) -> Verdict {
        if self.error == CLIENT_TOO_OLD {
            Verdict::ClientTooOld { server_version: self.version.clone() }
        } else {
            Verdict::ServerTooOld { server_version: self.version.clone() }
        }
    }
}

/// Jugement de compatibilité : seul un vrai conflit produit un message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Compatible,
    /// Le serveur ne connaît pas ce dont le programme a besoin : mettre à jour le serveur.
    /// `server_version` est vide pour un serveur antérieur à ce standard.
    ServerTooOld { server_version: String },
    /// Le serveur n'accepte plus ce programme : mettre à jour le programme.
    ClientTooOld { server_version: String },
}

impl Verdict {
    pub fn is_conflict(&self) -> bool {
        !matches!(self, Verdict::Compatible)
    }

    /// Clé du message dans la section `[kit]` des packs de langue (`{version}` à remplacer),
    /// `None` si compatible.
    pub fn message_key(&self) -> Option<(&'static str, &str)> {
        match self {
            Verdict::Compatible => None,
            Verdict::ServerTooOld { server_version } if server_version.is_empty() => Some(("kit.compat_server_unknown", "")),
            Verdict::ServerTooOld { server_version } => Some(("kit.compat_server_old", server_version.as_str())),
            Verdict::ClientTooOld { server_version } => Some(("kit.compat_client_old", server_version.as_str())),
        }
    }
}

/// À la connexion : `info` lue sur [`INFO_PATH`] (`None` : serveur antérieur au standard),
/// `client_protocol` le protocole du programme, `min_server_protocol` le protocole minimal
/// dont il a besoin.
pub fn check(info: Option<&ApiInfo>, client_protocol: u32, min_server_protocol: u32) -> Verdict {
    let (protocol, min_client, version) = info.map(|i| (i.protocol, i.min_client_protocol, i.version.clone())).unwrap_or((0, 0, String::new()));
    if client_protocol < min_client {
        Verdict::ClientTooOld { server_version: version }
    } else if protocol < min_server_protocol {
        Verdict::ServerTooOld { server_version: version }
    } else {
        Verdict::Compatible
    }
}

/// Avant d'utiliser une fonction : le serveur la connaît-il ?
pub fn check_feature(info: Option<&ApiInfo>, feature: &str) -> Verdict {
    match info {
        Some(i) if i.has(feature) => Verdict::Compatible,
        Some(i) => Verdict::ServerTooOld { server_version: i.version.clone() },
        None => Verdict::ServerTooOld { server_version: String::new() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(protocol: u32, min_client: u32) -> ApiInfo {
        ApiInfo { app: "srv".into(), version: "0.14.0".into(), protocol, min_client_protocol: min_client, features: vec!["copies".into()] }
    }

    #[test]
    fn only_real_conflicts_are_reported() {
        // Mises à jour séparées sans rupture : compatible.
        assert_eq!(check(Some(&info(2, 1)), 2, 1), Verdict::Compatible);
        assert_eq!(check(Some(&info(3, 1)), 1, 1), Verdict::Compatible, "serveur plus récent, programme encore accepté");
        // Programme trop ancien pour ce serveur.
        assert_eq!(check(Some(&info(3, 2)), 1, 1), Verdict::ClientTooOld { server_version: "0.14.0".into() });
        // Serveur trop ancien pour ce programme (ou antérieur au standard).
        assert_eq!(check(Some(&info(1, 0)), 2, 2), Verdict::ServerTooOld { server_version: "0.14.0".into() });
        assert_eq!(check(None, 1, 1), Verdict::ServerTooOld { server_version: String::new() });
        assert_eq!(check(None, 1, 0), Verdict::Compatible, "aucun besoin : un ancien serveur suffit");
    }

    #[test]
    fn features_and_standard_errors() {
        let i = info(1, 0);
        assert_eq!(check_feature(Some(&i), "copies"), Verdict::Compatible);
        assert!(check_feature(Some(&i), "finish").is_conflict());
        assert_eq!(check_feature(None, "copies").message_key(), Some(("kit.compat_server_unknown", "")));
        let body = serde_json::to_string(&ApiError::new(CLIENT_TOO_OLD, &i)).unwrap();
        let e = ApiError::parse(&body).unwrap();
        assert_eq!(e.verdict().message_key(), Some(("kit.compat_client_old", "0.14.0")));
        assert!(ApiError::parse("{\"error\":\"autre\"}").is_none() && ApiError::parse("pas du json").is_none());
    }
}
