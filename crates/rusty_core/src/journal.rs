//! Journal de l'application avec rotation (charte, 06), branché sur la façade `log`.
//!
//! Fichier `<app>.log` dans le dossier de données, renommé en `<app>.1.log` … quand il
//! dépasse 1 Mo (3 fichiers conservés). Un plantage écrit un rapport avant l'arrêt (le
//! profil `release` utilise `panic = "abort"` : le crochet de panique est le seul moment
//! où l'on peut encore écrire). Le journal ne contient jamais de mot de passe ni de donnée
//! personnelle : c'est à l'application de ne pas en transmettre.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Taille maximale d'un fichier avant rotation.
pub const MAX_LOG_BYTES: u64 = 1024 * 1024;
/// Nombre d'anciens fichiers conservés.
pub const KEEP_FILES: usize = 3;

struct FileLogger {
    path: PathBuf,
    file: Mutex<Option<File>>,
}

impl FileLogger {
    fn rotate_if_needed(&self, slot: &mut Option<File>) {
        let too_big = std::fs::metadata(&self.path).map(|m| m.len() > MAX_LOG_BYTES).unwrap_or(false);
        if !too_big {
            return;
        }
        *slot = None;
        for i in (1..KEEP_FILES).rev() {
            let _ = std::fs::rename(numbered(&self.path, i), numbered(&self.path, i + 1));
        }
        let _ = std::fs::rename(&self.path, numbered(&self.path, 1));
    }
}

/// `app.log` → `app.<n>.log`.
fn numbered(path: &Path, n: usize) -> PathBuf {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("app");
    path.with_file_name(format!("{stem}.{n}.log"))
}

impl log::Log for FileLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Info || cfg!(debug_assertions)
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let line = format!(
            "{} [{:<5}] [{}] {}\n",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
            record.level(),
            record.target(),
            record.args()
        );
        let Ok(mut slot) = self.file.lock() else { return };
        self.rotate_if_needed(&mut slot);
        if slot.is_none() {
            *slot = OpenOptions::new().create(true).append(true).open(&self.path).ok();
        }
        if let Some(f) = slot.as_mut() {
            let _ = f.write_all(line.as_bytes());
        }
    }

    fn flush(&self) {
        if let Ok(mut slot) = self.file.lock() {
            if let Some(f) = slot.as_mut() {
                let _ = f.flush();
            }
        }
    }
}

/// Installe le journal et le crochet de plantage. Renvoie le chemin du fichier journal
/// (pour le bouton « Journal » des notifications).
pub fn init(app: &str, version: &str, data_dir: &Path) -> PathBuf {
    let path = data_dir.join(format!("{app}.log"));
    let logger = FileLogger { path: path.clone(), file: Mutex::new(None) };
    if log::set_boxed_logger(Box::new(logger)).is_ok() {
        log::set_max_level(if cfg!(debug_assertions) { log::LevelFilter::Debug } else { log::LevelFilter::Info });
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("Plantage : {info}");
        log::logger().flush();
        previous(info);
    }));
    log::info!("{app} {version} démarré");
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbered_names() {
        assert_eq!(numbered(Path::new("/d/app.log"), 2), PathBuf::from("/d/app.2.log"));
    }
}
