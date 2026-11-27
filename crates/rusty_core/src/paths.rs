//! Dossier de données de l'application.
//!
//! Tous les programmes de la suite sont **portables** : leurs données (langues, réglages,
//! journal, sauvegarde de mise à jour) vivent dans `<dossier de l'exécutable>/<app>-data/`.
//! Si ce dossier n'est pas inscriptible (ex. programme copié dans un dossier système), le
//! dossier de configuration de l'utilisateur sert de repli.

use std::path::{Path, PathBuf};

/// Dossier de données de `app` (créé s'il n'existe pas).
pub fn data_dir(app: &str) -> PathBuf {
    if let Some(dir) = exe_dir().map(|d| d.join(format!("{app}-data"))) {
        if writable(&dir) {
            return dir;
        }
    }
    let fallback = dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("rusty-suite")
        .join(app);
    let _ = std::fs::create_dir_all(&fallback);
    fallback
}

/// Dossier contenant l'exécutable en cours.
pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

/// Crée `dir` si besoin et vérifie qu'on peut y écrire.
fn writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".write-test");
    let ok = std::fs::write(&probe, b"ok").is_ok();
    let _ = std::fs::remove_file(probe);
    ok
}
