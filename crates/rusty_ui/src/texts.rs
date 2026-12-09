//! Textes utilisés par les composants communs (copie, notifications, fenêtres communes…).
//!
//! Aucun texte n'est écrit dans les composants (charte, 05) : l'application fournit ces
//! libellés depuis son pack de langue (`rusty_core::lang` remplit cette structure depuis
//! la section `[kit]`). Les valeurs par défaut, en anglais, ne servent qu'en repli.

use egui::{Context, Id};
use std::sync::Arc;

/// Libellés des composants communs dans la langue active.
#[derive(Clone, Debug)]
pub struct KitTexts {
    pub copied: String,
    pub path_copied: String,
    pub copy: String,
    pub browse: String,
    pub show_more: String,
    pub show_less: String,
    pub close: String,
    pub drop_here: String,
    pub drop_release: String,
    pub remove: String,
    pub language: String,
    pub settings: String,
    pub about: String,
    pub online: String,
    pub offline: String,
    pub update_available: String,
    pub collapse_menu: String,
    pub expand_menu: String,
    pub show_password: String,
    pub keyboard_help: String,
    /// Calendrier (`calendar::calendar_button`) : bulle du bouton, mois précédent / suivant,
    /// « Aujourd'hui », noms des 12 mois et abréviations des 7 jours (lundi en premier).
    pub calendar: String,
    pub previous_month: String,
    pub next_month: String,
    pub today: String,
    pub months: Vec<String>,
    pub weekdays: Vec<String>,
    /// Noms des zones clavier 1 à 5 (charte, 03).
    pub zones: [String; 5],
    /// Lignes de l'aide F1 : (touches, description).
    pub key_help: Vec<(String, String)>,
}

impl Default for KitTexts {
    fn default() -> Self {
        let s = |v: &str| v.to_owned();
        Self {
            copied: s("Copied"),
            path_copied: s("Path copied"),
            copy: s("Copy"),
            browse: s("Browse..."),
            show_more: s("Show more"),
            show_less: s("Show less"),
            close: s("Close"),
            drop_here: s("Drop a file here or click to browse"),
            drop_release: s("Release to load"),
            remove: s("Remove"),
            language: s("Language"),
            settings: s("Settings"),
            about: s("About"),
            online: s("Online"),
            offline: s("Offline - local languages used"),
            update_available: s("Update {version} available"),
            collapse_menu: s("Collapse menu"),
            expand_menu: s("Expand menu"),
            show_password: s("Hold to show the password"),
            keyboard_help: s("Keyboard shortcuts"),
            calendar: s("Choose a date"),
            previous_month: s("Previous month"),
            next_month: s("Next month"),
            today: s("Today"),
            months: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"].map(s).to_vec(),
            weekdays: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].map(s).to_vec(),
            zones: [s("Menu"), s("Toolbar"), s("Content"), s("Status bar"), s("Notifications")],
            key_help: [
                ("F6 / Shift+F6", "Next / previous zone"),
                ("Tab / Shift+Tab", "Next / previous element"),
                ("Esc", "Leave the element or close the window"),
                ("Enter", "Activate"),
                ("Space", "Toggle a slider, hold on the eye to show a password"),
                ("Ctrl+Enter", "Main action of the page"),
                ("Ctrl+,", "Settings"),
                ("Ctrl+C", "Copy the selected element"),
                ("F2", "Edit the selected path"),
                ("F5", "Refresh"),
                ("F1", "Show this help"),
            ]
            .iter()
            .map(|(k, d)| (s(k), s(d)))
            .collect(),
        }
    }
}

impl KitTexts {
    /// Construit les libellés depuis un pack de langue (`lookup("kit.copied")` …), par
    /// exemple `KitTexts::from_lookup(|k| lang.t(k))` avec `rusty_core::Lang`.
    pub fn from_lookup(lookup: impl Fn(&str) -> String) -> Self {
        let k = |key: &str| lookup(&format!("kit.{key}"));
        let help = ["zones", "tab", "escape", "enter", "space", "main", "settings", "copy", "edit", "refresh", "help"];
        Self {
            copied: k("copied"),
            path_copied: k("path_copied"),
            copy: k("copy"),
            browse: k("browse"),
            show_more: k("show_more"),
            show_less: k("show_less"),
            close: k("close"),
            drop_here: k("drop_here"),
            drop_release: k("drop_release"),
            remove: k("remove"),
            language: k("language"),
            settings: k("settings"),
            about: k("about"),
            online: k("online"),
            offline: k("offline"),
            update_available: k("update_available"),
            collapse_menu: k("collapse_menu"),
            expand_menu: k("expand_menu"),
            show_password: k("show_password"),
            keyboard_help: k("keyboard_help"),
            calendar: k("calendar"),
            previous_month: k("previous_month"),
            next_month: k("next_month"),
            today: k("today"),
            // Listes séparées par des virgules ; nombre inattendu (clé absente) : anglais.
            months: list(&k("months"), 12).unwrap_or_else(|| Self::default().months),
            weekdays: list(&k("weekdays"), 7).unwrap_or_else(|| Self::default().weekdays),
            zones: [k("zone_menu"), k("zone_toolbar"), k("zone_content"), k("zone_status"), k("zone_notify")],
            key_help: help.iter().map(|h| (k(&format!("help.{h}_keys")), k(&format!("help.{h}")))).collect(),
        }
    }
}

/// `a, b, c` → `["a", "b", "c"]` s'il y a exactement `n` éléments non vides.
fn list(text: &str, n: usize) -> Option<Vec<String>> {
    let v: Vec<String> = text.split(',').map(|x| x.trim().to_owned()).filter(|x| !x.is_empty()).collect();
    (v.len() == n).then_some(v)
}

fn key() -> Id {
    Id::new("rusty_ui::kit_texts")
}

/// Enregistre les libellés de la langue active (à rappeler après un changement de langue).
pub fn set_texts(ctx: &Context, texts: KitTexts) {
    ctx.data_mut(|d| d.insert_temp(key(), Arc::new(texts)));
}

/// Libellés courants (valeurs anglaises par défaut si l'application n'en a pas fourni).
pub fn texts(ctx: &Context) -> Arc<KitTexts> {
    ctx.data_mut(|d| d.get_temp_mut_or_insert_with(key(), || Arc::new(KitTexts::default())).clone())
}
