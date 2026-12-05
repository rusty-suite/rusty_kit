//! Notifications par compte (standard des serveurs Rusty Suite) : la cloche de la vue web
//! montre les nouvelles (pastille rouge, petite animation de 5 s à l'arrivée), on peut tout
//! marquer comme lu, et chaque type peut être coupé dans l'espace compte (voir `profile`).
//!
//! Le programme choisit ses types (`share`, `admin`, `history`…) et pousse les messages ;
//! les textes sont déjà traduits par lui. Enregistré dans `<données>/server/notifications.json`,
//! 100 notifications au plus par compte (les plus anciennes lues partent d'abord).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Notifications gardées par compte.
pub const KEEP: usize = 100;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    /// Type (réglable dans l'espace compte).
    pub kind: String,
    pub text: String,
    /// Page à ouvrir au clic (chemin de la vue web), facultative.
    #[serde(default)]
    pub link: String,
    /// Heure Unix (secondes).
    pub at: u64,
    #[serde(default)]
    pub read: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Notifications {
    #[serde(default)]
    next: u64,
    #[serde(default)]
    by_account: BTreeMap<String, Vec<Note>>,
}

/// Ce que la cloche reçoit (`GET /api/notifications` des programmes).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Feed {
    pub unread: usize,
    pub items: Vec<Note>,
}

fn key(account: &str) -> String {
    account.to_lowercase()
}

impl Notifications {
    fn file(data_dir: &Path) -> PathBuf {
        data_dir.join("server").join("notifications.json")
    }

    pub fn load(data_dir: &Path) -> Self {
        std::fs::read_to_string(Self::file(data_dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        let path = Self::file(data_dir);
        std::fs::create_dir_all(path.parent().unwrap_or(data_dir)).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string(self).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }

    /// Ajoute une notification si le compte veut ce type (`wanted`, voir `Profile::wants`).
    /// Renvoie son identifiant.
    pub fn push(&mut self, account: &str, kind: &str, text: &str, link: &str, at: u64, wanted: bool) -> Option<u64> {
        if !wanted {
            return None;
        }
        self.next += 1;
        let id = self.next;
        let list = self.by_account.entry(key(account)).or_default();
        list.push(Note { id, kind: kind.into(), text: text.into(), link: link.into(), at, read: false });
        while list.len() > KEEP {
            // Les plus anciennes lues d'abord, sinon la plus ancienne.
            let i = list.iter().position(|n| n.read).unwrap_or(0);
            list.remove(i);
        }
        Some(id)
    }

    /// Les plus récentes d'abord.
    pub fn feed(&self, account: &str) -> Feed {
        let list = self.by_account.get(&key(account)).cloned().unwrap_or_default();
        Feed { unread: list.iter().filter(|n| !n.read).count(), items: list.into_iter().rev().collect() }
    }

    /// Marque une notification (`Some(id)`) ou toutes (`None`) comme lues.
    pub fn mark_read(&mut self, account: &str, id: Option<u64>) {
        if let Some(list) = self.by_account.get_mut(&key(account)) {
            for n in list.iter_mut().filter(|n| id.is_none_or(|i| n.id == i)) {
                n.read = true;
            }
        }
    }

    /// Efface tout (bouton « Tout effacer »).
    pub fn clear(&mut self, account: &str) {
        self.by_account.remove(&key(account));
    }

    /// Compte renommé ou supprimé.
    pub fn rename(&mut self, old: &str, new: &str) {
        if let Some(list) = self.by_account.remove(&key(old)) {
            self.by_account.insert(key(new), list);
        }
    }
}

/// Script de la cloche (servi par le programme, par exemple `/static/bell.js`). Il lit
/// `/api/notifications`, envoie `POST /api/notifications/read` (`id` ou `all`, jeton
/// anti-CSRF de la balise `<meta name="csrf">`), et relit toutes les 20 s.
pub const BELL_JS: &str = include_str!("bell.js");
/// Styles de la cloche (à inclure dans la feuille du programme).
pub const BELL_CSS: &str = include_str!("bell.css");

/// Bouton de la cloche pour l'en-tête des pages. `labels` : (titre, tout marquer lu,
/// réglages, aucune notification), déjà traduits ; `settings_url` : page de l'espace compte.
pub fn bell_html(labels: (&str, &str, &str, &str), settings_url: &str) -> String {
    use crate::web::esc;
    let (title, mark_all, settings, empty) = labels;
    format!(
        "<div class=\"rs-bell\" data-settings=\"{url}\"><button type=\"button\" class=\"rs-bell-btn\" aria-label=\"{t}\" title=\"{t}\">\
         <svg viewBox=\"0 0 24 24\" width=\"20\" height=\"20\" aria-hidden=\"true\"><path fill=\"currentColor\" d=\"M12 22a2.5 2.5 0 0 0 2.45-2h-4.9A2.5 2.5 0 0 0 12 22Zm7-6V11a7 7 0 0 0-5.5-6.84V3.5a1.5 1.5 0 0 0-3 0v.66A7 7 0 0 0 5 11v5l-2 2v1h18v-1l-2-2Z\"/></svg>\
         <span class=\"rs-bell-badge\" hidden></span></button>\
         <div class=\"rs-bell-panel\" hidden><div class=\"rs-bell-head\"><strong>{t}</strong>\
         <button type=\"button\" class=\"rs-bell-all\">{m}</button><a class=\"rs-bell-gear\" href=\"{url}\" title=\"{s}\" aria-label=\"{s}\">⚙</a></div>\
         <ul class=\"rs-bell-list\"></ul><p class=\"rs-bell-empty\">{e}</p></div>\
         <div class=\"rs-bell-menu\" hidden><button type=\"button\" class=\"rs-bell-all\">{m}</button><a href=\"{url}\">{s}</a></div></div>",
        url = esc(settings_url),
        t = esc(title),
        m = esc(mark_all),
        s = esc(settings),
        e = esc(empty),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_feed_read_keep() {
        let mut n = Notifications::default();
        assert!(n.push("Anne", "share", "x", "", 1, false).is_none(), "type coupé");
        let a = n.push("Anne", "share", "Liste partagée", "/l/a.md", 1, true).unwrap();
        let b = n.push("anne", "admin", "Droits changés", "", 2, true).unwrap();
        let f = n.feed("ANNE");
        assert_eq!((f.unread, f.items[0].id), (2, b), "plus récente d'abord");
        n.mark_read("anne", Some(a));
        assert_eq!(n.feed("anne").unread, 1);
        n.mark_read("anne", None);
        assert_eq!(n.feed("anne").unread, 0);
        for i in 0..(KEEP + 10) {
            n.push("anne", "share", &format!("{i}"), "", 10 + i as u64, true);
        }
        assert_eq!(n.feed("anne").items.len(), KEEP);
        n.rename("anne", "anne.m");
        assert_eq!(n.feed("anne.m").items.len(), KEEP);
        let dir = std::env::temp_dir().join(format!("rks-notify-{}", std::process::id()));
        n.save(&dir).unwrap();
        assert_eq!(Notifications::load(&dir).feed("anne.m").items.len(), KEEP);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(bell_html(("Notifications", "Tout lu", "Réglages", "Rien"), "/account#notifications").contains("rs-bell-badge"));
    }
}
