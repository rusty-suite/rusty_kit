//! Sécurité des pages web : en-têtes, échappement HTML, encodage des adresses.
//!
//! Politique commune à la suite : rien n'est chargé hors du serveur, aucun script en ligne
//! (seuls les fichiers `/static/*.js` du programme), aucune page encadrable par un autre site.

use axum::http::HeaderValue;
use axum::response::Response;

/// Politique de sécurité du contenu des pages.
pub const PAGE_CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
connect-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'";

/// Ajoute les en-têtes de sécurité (à brancher avec `axum::middleware::map_response`).
/// Une route peut imposer les siens : ils ne sont pas écrasés.
pub async fn security_headers(mut res: Response) -> Response {
    let h = res.headers_mut();
    h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    h.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    h.entry("x-frame-options").or_insert(HeaderValue::from_static("DENY"));
    h.entry("content-security-policy").or_insert(HeaderValue::from_static(PAGE_CSP));
    res
}

/// Échappe un texte pour HTML (contenu et attributs).
pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// Encode un segment d'adresse (noms avec espaces, accents…).
pub fn enc(s: &str) -> String {
    percent_encoding::utf8_percent_encode(s, percent_encoding::NON_ALPHANUMERIC).to_string()
}

/// Cookie de session : HttpOnly, SameSite=Strict, Secure en HTTPS.
pub fn session_cookie(name: &str, token: &str, https: bool) -> String {
    format!("{name}={token}; Path=/; HttpOnly; SameSite=Strict{}", if https { "; Secure" } else { "" })
}

/// Lit la valeur d'un cookie dans l'en-tête `Cookie`.
pub fn cookie_value<'a>(header: &'a str, name: &str) -> Option<&'a str> {
    header.split(';').map(str::trim).find_map(|c| c.strip_prefix(name)?.strip_prefix('='))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_is_escaped() {
        assert_eq!(esc("<a href=\"x\">'&'</a>"), "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;");
        assert_eq!(enc("Mon dossier/é"), "Mon%20dossier%2F%C3%A9");
    }

    #[test]
    fn cookies() {
        let c = session_cookie("rcl", "abc", true);
        assert!(c.contains("HttpOnly") && c.contains("SameSite=Strict") && c.contains("Secure"));
        assert_eq!(cookie_value("a=1; rcl=xyz; b=2", "rcl"), Some("xyz"));
        assert_eq!(cookie_value("rclx=1", "rcl"), None);
    }
}
