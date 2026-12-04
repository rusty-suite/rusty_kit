//! Animation d'ouverture des vues web (charte Rusty Suite) : le logo du programme apparaît
//! en grandissant avec un léger quart de tour, son nom monte en dessous, puis le tout
//! s'efface (un peu plus d'une seconde et demie).
//!
//! Montrée **une fois par navigateur** (cookie `<programme>_splash`), jamais pendant le
//! travail, et jamais si le système demande moins d'animations (`prefers-reduced-motion`).
//! Elle ne bloque rien : la page est déjà là dessous et reste utilisable (`pointer-events`).
//!
//! Utilisation dans un programme :
//! 1. ajouter [`CSS`] à sa feuille de style (ou la servir telle quelle) ;
//! 2. si [`first_visit`] est vrai, placer [`html`] juste après `<body>` et ajouter l'en-tête
//!    `Set-Cookie` de [`seen_cookie`] à la réponse.
//!
//! La couleur du halo suit la teinte du logo : [`html_with_glow`] (sinon celle de la charte).

use crate::web::{cookie_value, esc};

/// Feuille de style de l'animation. Variables : `--splash-bg` (fond, sinon `--bg`) et
/// `--splash-glow` (halo du logo).
pub const CSS: &str = "\
.rs-splash { position: fixed; inset: 0; z-index: 100; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 18px;\n\
  background: radial-gradient(circle at 50% 45%, #1a2232 0%, var(--splash-bg, var(--bg, #0f141c)) 70%); pointer-events: none;\n\
  animation: rs-splash-out .5s ease-in 1.1s forwards; }\n\
.rs-splash img { width: 160px; height: 160px; animation: rs-splash-in .9s cubic-bezier(.2, .9, .3, 1.2) both;\n\
  filter: drop-shadow(0 10px 40px var(--splash-glow, rgba(232, 121, 249, .35))); }\n\
.rs-splash span { font-size: 1.6em; font-weight: 700; color: var(--text, #e8edf5); letter-spacing: .02em; animation: rs-splash-text .9s ease-out .25s both; }\n\
@keyframes rs-splash-in { from { opacity: 0; transform: scale(.55) rotate(-8deg); } to { opacity: 1; transform: scale(1) rotate(0); } }\n\
@keyframes rs-splash-text { from { opacity: 0; transform: translateY(12px); } to { opacity: 1; transform: none; } }\n\
@keyframes rs-splash-out { to { opacity: 0; visibility: hidden; } }\n\
@media (prefers-reduced-motion: reduce) { .rs-splash { display: none; } }\n";

/// Bloc HTML de l'animation : logo (`logo_url`, servi par le programme) et nom du programme.
pub fn html(logo_url: &str, name: &str) -> String {
    format!("<div class=\"rs-splash\" aria-hidden=\"true\"><img src=\"{}\" alt=\"\"><span>{}</span></div>", esc(logo_url), esc(name))
}

/// Comme [`html`], avec la couleur du halo du logo (couleur CSS, par ex. `rgba(56,189,248,.35)`).
/// Une valeur qui n'est pas une simple couleur est ignorée (rien n'est injecté dans la page).
pub fn html_with_glow(logo_url: &str, name: &str, glow: &str) -> String {
    let safe = glow.chars().all(|c| c.is_ascii_alphanumeric() || " #(),.%".contains(c));
    if !safe || glow.is_empty() {
        return html(logo_url, name);
    }
    format!(
        "<div class=\"rs-splash\" style=\"--splash-glow: {}\" aria-hidden=\"true\"><img src=\"{}\" alt=\"\"><span>{}</span></div>",
        glow,
        esc(logo_url),
        esc(name)
    )
}

/// Nom du cookie qui retient que l'animation a été vue (`<programme>_splash`).
pub fn cookie_name(program: &str) -> String {
    format!("{}_splash", program.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>())
}

/// Première visite de ce navigateur (en-tête `Cookie` reçu, ou aucun) ?
pub fn first_visit(cookie_header: Option<&str>, cookie: &str) -> bool {
    !cookie_header.is_some_and(|c| cookie_value(c, cookie).is_some())
}

/// Valeur de l'en-tête `Set-Cookie` à joindre quand l'animation est montrée (un an).
pub fn seen_cookie(cookie: &str, https: bool) -> String {
    let secure = if https { "; Secure" } else { "" };
    format!("{cookie}=1; Path=/; Max-Age=31536000; HttpOnly; SameSite=Strict{secure}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shown_once_per_browser() {
        let name = cookie_name("rusty share");
        assert_eq!(name, "rustyshare_splash");
        assert!(first_visit(None, &name));
        assert!(first_visit(Some("other=1"), &name));
        let set = seen_cookie(&name, true);
        assert!(set.starts_with("rustyshare_splash=1;") && set.contains("Secure") && set.contains("HttpOnly"));
        // Le navigateur renvoie le cookie : plus d'animation.
        let back = set.split(';').next().unwrap();
        assert!(!first_visit(Some(&format!("a=b; {back}")), &name));
    }

    #[test]
    fn markup_is_escaped_and_glow_is_safe() {
        let h = html("/static/logo.svg", "Rusty <Share>");
        assert!(h.contains("class=\"rs-splash\"") && h.contains("Rusty &lt;Share&gt;") && h.contains("aria-hidden=\"true\""));
        assert!(html_with_glow("/l.svg", "X", "rgba(56, 189, 248, .35)").contains("--splash-glow: rgba(56, 189, 248, .35)"));
        // Tentative d'injection : couleur ignorée.
        let bad = html_with_glow("/l.svg", "X", "red\" onload=\"alert(1)");
        assert!(!bad.contains("onload") && !bad.contains("--splash-glow"));
    }

    #[test]
    fn style_respects_reduced_motion() {
        assert!(CSS.contains("prefers-reduced-motion") && CSS.contains(".rs-splash") && CSS.contains("pointer-events: none"));
    }
}
