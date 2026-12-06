//! Espace compte (standard des serveurs Rusty Suite) : adresse e-mail, image de profil,
//! double authentification (secret TOTP) et réglages des notifications par type.
//!
//! Profil par défaut minimal : rien n'est obligatoire, toutes les notifications sont
//! actives. Enregistré dans `<données>/server/profiles.toml` ; images dans
//! `<données>/server/avatars/<compte>.<ext>`. Le mot de passe reste géré par le programme
//! (ses comptes) : ce module ne le touche pas.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Taille maximale d'une image de profil.
pub const AVATAR_MAX: usize = 512 * 1024;

/// Script de la zone de l'image de profil (servi par le programme, par exemple
/// `/static/avatar.js`) : glisser-déposer, bouton, envoi immédiat, image remplacée sur la page.
pub const AVATAR_JS: &str = include_str!("avatar.js");
/// Styles de la zone (à inclure dans la feuille du programme).
pub const AVATAR_CSS: &str = include_str!("avatar.css");

/// Textes de la zone de l'image, déjà traduits par le programme.
pub struct AvatarTexts<'a> {
    pub pick: &'a str,
    pub hint: &'a str,
    pub ok: &'a str,
    pub err_type: &'a str,
    pub err_size: &'a str,
}

/// Zone de l'image de profil : image actuelle (`image_url`, vide : aucune), bouton de la charte
/// et dépôt d'un fichier ; envoi en `multipart` vers `upload_url` (champs `csrf` et `image`).
pub fn avatar_drop_html(upload_url: &str, image_url: &str, has_image: bool, csrf: &str, t: &AvatarTexts) -> String {
    use crate::web::esc;
    format!(
        "<div class=\"rs-avatar-drop\" data-upload=\"{up}\" data-image=\"{img}\" data-csrf=\"{csrf}\" data-ok=\"{ok}\" data-err-type=\"{et}\" data-err-size=\"{es}\">\
         <img class=\"rs-avatar-img\" src=\"{src}\" alt=\"\"{hidden}>\
         <div class=\"rs-avatar-side\"><button type=\"button\" class=\"rs-avatar-pick\">{pick}</button><span class=\"rs-avatar-hint\">{hint}</span><span class=\"rs-avatar-msg\" role=\"status\"></span></div>\
         <input type=\"file\" accept=\"image/png,image/jpeg,image/webp\"></div>",
        up = esc(upload_url),
        img = esc(image_url),
        src = if has_image { esc(image_url) } else { String::new() },
        hidden = if has_image { "" } else { " hidden" },
        csrf = esc(csrf),
        ok = esc(t.ok),
        et = esc(t.err_type),
        es = esc(t.err_size),
        pick = esc(t.pick),
        hint = esc(t.hint),
    )
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub email: String,
    /// Secret TOTP (base32) : double authentification active si présent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub totp: Option<String>,
    /// Dernier pas TOTP accepté (un code ne sert qu'une fois).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub totp_last: Option<u64>,
    /// Types de notifications coupés (absent : actif).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub muted: BTreeMap<String, bool>,
}

impl Profile {
    /// Notifications de ce type reçues ?
    pub fn wants(&self, kind: &str) -> bool {
        !self.muted.get(kind).copied().unwrap_or(false)
    }

    pub fn set_wanted(&mut self, kind: &str, on: bool) {
        if on {
            self.muted.remove(kind);
        } else {
            self.muted.insert(kind.to_string(), true);
        }
    }
}

/// Adresse e-mail plausible (vide permis : facultative).
pub fn valid_email(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() {
        return true;
    }
    let Some((local, domain)) = s.split_once('@') else { return false };
    s.len() <= 254 && !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.') && !s.chars().any(|c| c.is_whitespace() || c == '<' || c == '>' || c == '"')
}

/// Type d'image reconnu par ses premiers octets (jamais par le nom du fichier).
pub fn image_kind(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some("png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

/// Type MIME d'une extension d'image enregistrée.
pub fn image_mime(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" => "image/jpeg",
        _ => "image/webp",
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Profiles {
    #[serde(default)]
    pub profiles: BTreeMap<String, Profile>,
}

fn key(account: &str) -> String {
    account.to_lowercase()
}

impl Profiles {
    fn file(data_dir: &Path) -> PathBuf {
        data_dir.join("server").join("profiles.toml")
    }

    fn avatar_dir(data_dir: &Path) -> PathBuf {
        data_dir.join("server").join("avatars")
    }

    pub fn load(data_dir: &Path) -> Self {
        std::fs::read_to_string(Self::file(data_dir)).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        let path = Self::file(data_dir);
        std::fs::create_dir_all(path.parent().unwrap_or(data_dir)).map_err(|e| e.to_string())?;
        let text = toml::to_string(self).map_err(|e| e.to_string())?;
        // Écriture dans un fichier voisin puis remplacement : jamais de fichier à moitié écrit.
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }

    /// Profil d'un compte (par défaut s'il n'existe pas encore).
    pub fn get(&self, account: &str) -> Profile {
        self.profiles.get(&key(account)).cloned().unwrap_or_default()
    }

    pub fn update(&mut self, account: &str, f: impl FnOnce(&mut Profile)) {
        let p = self.profiles.entry(key(account)).or_default();
        f(p);
        if *p == Profile::default() {
            self.profiles.remove(&key(account));
        }
    }

    /// Compte renommé : profil et image suivent.
    pub fn rename(&mut self, data_dir: &Path, old: &str, new: &str) {
        if let Some(p) = self.profiles.remove(&key(old)) {
            self.profiles.insert(key(new), p);
        }
        if let Some((path, ext)) = Self::avatar(data_dir, old) {
            let _ = std::fs::rename(path, Self::avatar_dir(data_dir).join(format!("{}.{ext}", key(new))));
        }
    }

    /// Compte supprimé : profil et image retirés.
    pub fn remove(&mut self, data_dir: &Path, account: &str) {
        self.profiles.remove(&key(account));
        Self::clear_avatar(data_dir, account);
    }

    /// Image de profil enregistrée : (fichier, extension).
    pub fn avatar(data_dir: &Path, account: &str) -> Option<(PathBuf, &'static str)> {
        ["png", "jpg", "webp"].into_iter().map(|e| (Self::avatar_dir(data_dir).join(format!("{}.{e}", key(account))), e)).find(|(p, _)| p.is_file())
    }

    /// Enregistre une image (PNG, JPEG ou WebP, 512 Ko au plus) ; remplace l'ancienne.
    pub fn set_avatar(data_dir: &Path, account: &str, bytes: &[u8]) -> Result<(), &'static str> {
        if bytes.len() > AVATAR_MAX {
            return Err("too_large");
        }
        let ext = image_kind(bytes).ok_or("not_image")?;
        let dir = Self::avatar_dir(data_dir);
        std::fs::create_dir_all(&dir).map_err(|_| "io")?;
        Self::clear_avatar(data_dir, account);
        std::fs::write(dir.join(format!("{}.{ext}", key(account))), bytes).map_err(|_| "io")
    }

    pub fn clear_avatar(data_dir: &Path, account: &str) {
        while let Some((p, _)) = Self::avatar(data_dir, account) {
            if std::fs::remove_file(p).is_err() {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_settings_avatar_rename() {
        let dir = std::env::temp_dir().join(format!("rks-profile-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut p = Profiles::default();
        assert!(p.get("Anne").wants("share"), "tout est actif par défaut");
        p.update("Anne", |x| {
            x.email = "anne@example.ch".into();
            x.set_wanted("share", false);
        });
        p.save(&dir).unwrap();
        let p2 = Profiles::load(&dir);
        assert_eq!(p2.get("anne").email, "anne@example.ch");
        assert!(!p2.get("ANNE").wants("share") && p2.get("anne").wants("admin"));
        // Profil remis par défaut : retiré du fichier.
        let mut p3 = p2.clone();
        p3.update("anne", |x| *x = Profile::default());
        assert!(p3.profiles.is_empty());

        let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0];
        assert_eq!(Profiles::set_avatar(&dir, "anne", b"<svg>"), Err("not_image"));
        assert_eq!(Profiles::set_avatar(&dir, "anne", &vec![0xffu8; AVATAR_MAX + 1]), Err("too_large"));
        Profiles::set_avatar(&dir, "anne", &png).unwrap();
        assert_eq!(Profiles::avatar(&dir, "Anne").map(|a| a.1), Some("png"));
        let mut p4 = p2.clone();
        p4.rename(&dir, "anne", "anne.m");
        assert_eq!(p4.get("anne.m").email, "anne@example.ch");
        assert!(Profiles::avatar(&dir, "anne").is_none() && Profiles::avatar(&dir, "anne.m").is_some());
        p4.remove(&dir, "anne.m");
        assert!(Profiles::avatar(&dir, "anne.m").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn avatar_zone_escapes_and_hides_missing_image() {
        let t = AvatarTexts { pick: "Choisir", hint: "ou glisser <ici>", ok: "ok", err_type: "type", err_size: "taille" };
        let h = avatar_drop_html("/account/avatar", "/account/avatar/anne", false, "jeton", &t);
        assert!(h.contains("rs-avatar-drop") && h.contains(" hidden>") && h.contains("&lt;ici&gt;") && h.contains("data-csrf=\"jeton\""));
        assert!(avatar_drop_html("/u", "/i", true, "c", &t).contains("src=\"/i\""));
    }

    #[test]
    fn emails() {
        assert!(valid_email("") && valid_email("a.b@exemple.ch"));
        assert!(!valid_email("pas une adresse") && !valid_email("a@b") && !valid_email("a@.ch") && !valid_email("<a@b.ch>"));
    }
}
