//! Réglages persistants (charte, 06 : langue, état du menu, préférences de mise à jour…).
//!
//! Chaque application définit sa propre structure de réglages (`Serialize + Deserialize +
//! Default`) ; ce module la lit et l'écrit en TOML dans le dossier de données. Un fichier
//! illisible ou absent donne les valeurs par défaut, sans bloquer le démarrage.

use serde::{de::DeserializeOwned, Serialize};
use std::path::{Path, PathBuf};

/// Réglages communs à toutes les applications, à inclure dans ceux de l'application
/// (`#[serde(default)] common: CommonSettings`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CommonSettings {
    /// Langue choisie (stem, ex. « CH_fr ») ; vide = langue du système.
    pub language: String,
    /// Menu latéral réduit (page « plusieurs outils »).
    pub sidebar_collapsed: bool,
    /// Vérifier les mises à jour au démarrage.
    pub check_updates: bool,
}

impl Default for CommonSettings {
    fn default() -> Self {
        Self { language: String::new(), sidebar_collapsed: false, check_updates: true }
    }
}

/// Chemin du fichier de réglages dans le dossier de données.
pub fn settings_path(data_dir: &Path) -> PathBuf {
    data_dir.join("settings.toml")
}

/// Lit les réglages ; valeurs par défaut si le fichier manque ou est invalide.
pub fn load<T: DeserializeOwned + Default>(data_dir: &Path) -> T {
    std::fs::read_to_string(settings_path(data_dir))
        .ok()
        .and_then(|text| toml::from_str(&text).ok())
        .unwrap_or_default()
}

/// Écrit les réglages (écriture dans un fichier temporaire puis renommage, pour ne jamais
/// laisser un fichier tronqué en cas de coupure).
pub fn save<T: Serialize>(data_dir: &Path, settings: &T) -> std::io::Result<()> {
    let text = toml::to_string_pretty(settings).map_err(std::io::Error::other)?;
    let path = settings_path(data_dir);
    let tmp = path.with_extension("toml.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_defaults() {
        let dir = std::env::temp_dir().join(format!("rusty_core_settings_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let empty: CommonSettings = load(&dir);
        assert_eq!(empty, CommonSettings::default());
        let s = CommonSettings { language: "CH_de".into(), sidebar_collapsed: true, check_updates: false };
        save(&dir, &s).unwrap();
        assert_eq!(load::<CommonSettings>(&dir), s);
        let _ = std::fs::remove_dir_all(dir);
    }
}
