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
    let path = settings_path(data_dir);
    let Ok(text) = std::fs::read_to_string(&path) else { return T::default() };
    match toml::from_str(&text) {
        Ok(settings) => settings,
        Err(e) => {
            // Fichier illisible : on garde une copie avant que la prochaine sauvegarde
            // n'écrase les réglages de l'utilisateur par les valeurs par défaut.
            let backup = backup_path(&path);
            match std::fs::copy(&path, &backup) {
                Ok(_) => log::warn!("Réglages illisibles ({e}) : copie conservée dans {}", backup.display()),
                Err(err) => log::warn!("Réglages illisibles ({e}), copie impossible : {err}"),
            }
            T::default()
        }
    }
}

/// `settings.toml` → `settings.toml.bak-<horodatage>` (une copie par incident, jamais écrasée).
fn backup_path(path: &Path) -> std::path::PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".bak-{stamp}"));
    path.with_file_name(name)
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

    #[test]
    fn unreadable_settings_are_backed_up() {
        let dir = std::env::temp_dir().join(format!("rusty_core_settings_bak_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(settings_path(&dir), "language = [pas du toml").unwrap();
        let s: CommonSettings = load(&dir);
        assert_eq!(s, CommonSettings::default());
        let backups = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".bak-")).count();
        assert_eq!(backups, 1, "le fichier illisible doit être copié avant tout écrasement");
        let _ = std::fs::remove_dir_all(dir);
    }
}
