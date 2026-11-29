//! Mise à jour automatique avec retour arrière (charte, 06).
//!
//! 1. [`check`] lit la dernière release GitHub (`rusty-suite/<dépôt>`) et compare les versions.
//! 2. [`install`] télécharge le binaire de la plateforme et `SHA256SUMS`, vérifie le SHA-256,
//!    garde l'ancienne version en sauvegarde, remplace l'exécutable et écrit le marqueur
//!    « mise à jour en attente ».
//! 3. Au lancement suivant, [`startup`] compte les démarrages de la nouvelle version ; si
//!    elle n'a pas été déclarée saine ([`mark_healthy`], après un temps de fonctionnement
//!    minimal ou une fermeture propre), l'ancienne version est restaurée et relancée, puis
//!    affiche « Version précédente restaurée ».
//!
//! Signature des binaires : la vérification Authenticode sera branchée quand les releases
//! seront signées (validé : certificat de signature de la suite) ; d'ici là, seul le SHA-256 est contrôlé.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Nom des fichiers publiés (convention de la suite) : `<base>.exe`, `<base>-linux-x86_64`.
pub fn asset_name(base: &str) -> String {
    if cfg!(windows) { format!("{base}.exe") } else { format!("{base}-linux-x86_64") }
}

/// Release disponible, plus récente que la version en cours.
#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub asset_url: String,
    pub asset_name: String,
    pub sums_url: String,
}

/// Erreur de mise à jour, traduite par l'application (clés `kit.update_*`).
#[derive(Debug)]
pub enum UpdateError {
    Network(String),
    NoAsset,
    Checksum,
    Io(String),
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UpdateError::Network(e) => write!(f, "network: {e}"),
            UpdateError::NoAsset => write!(f, "no binary for this platform"),
            UpdateError::Checksum => write!(f, "SHA-256 mismatch"),
            UpdateError::Io(e) => write!(f, "io: {e}"),
        }
    }
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

/// « v1.2.3 » ou « 1.2.3 » → (1, 2, 3) ; `None` pour un tag non SemVer (ex. ancien tag).
pub fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let mut it = v.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u64>().ok());
    Some((it.next()??, it.next()??, it.next().flatten().unwrap_or(0)))
}

fn agent(user_agent: &str, url: &str) -> ureq::Request {
    ureq::get(url).set("User-Agent", user_agent).timeout(Duration::from_secs(30))
}

/// Cherche une version plus récente que `current` pour le dépôt `repo`.
pub fn check(repo: &str, asset_base: &str, current: &str, user_agent: &str) -> Result<Option<Release>, UpdateError> {
    // ureq suit les redirections : un dépôt renommé répond 301 vers /repositories/<id>.
    let url = format!("https://api.github.com/repos/rusty-suite/{repo}/releases/latest");
    let rel: GhRelease = agent(user_agent, &url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| UpdateError::Network(e.to_string()))?
        .into_json()
        .map_err(|e| UpdateError::Network(e.to_string()))?;
    Ok(select_release(rel, asset_base, current))
}

/// Choisit la release à proposer (séparé de [`check`] pour être testable hors ligne).
/// `None` : brouillon, pré-release, tag non SemVer, version pas plus récente, ou binaire
/// de la plateforme / `SHA256SUMS` absent (on ne propose jamais une mise à jour inutilisable).
fn select_release(rel: GhRelease, asset_base: &str, current: &str) -> Option<Release> {
    if rel.draft || rel.prerelease {
        return None;
    }
    let (latest, cur) = (parse_version(&rel.tag_name)?, parse_version(current)?);
    if latest <= cur {
        return None;
    }
    let name = asset_name(asset_base);
    let asset = rel.assets.iter().find(|a| a.name == name && a.size > 0)?;
    let sums = rel.assets.iter().find(|a| a.name == "SHA256SUMS")?;
    Some(Release {
        version: rel.tag_name.trim_start_matches('v').to_owned(),
        asset_url: asset.browser_download_url.clone(),
        asset_name: name,
        sums_url: sums.browser_download_url.clone(),
    })
}

fn download(url: &str, user_agent: &str) -> Result<Vec<u8>, UpdateError> {
    let resp = agent(user_agent, url).timeout(Duration::from_secs(300)).call().map_err(|e| UpdateError::Network(e.to_string()))?;
    let mut buf = Vec::new();
    std::io::Read::read_to_end(&mut resp.into_reader(), &mut buf).map_err(|e| UpdateError::Network(e.to_string()))?;
    Ok(buf)
}

/// Vérifie `bytes` contre la ligne de `name` dans un fichier `SHA256SUMS`.
pub fn verify_sha256(bytes: &[u8], sums: &str, name: &str) -> bool {
    let actual = hex(&Sha256::digest(bytes));
    sums.lines().any(|line| {
        let mut parts = line.split_whitespace();
        matches!((parts.next(), parts.next()), (Some(h), Some(n)) if n.trim_start_matches('*') == name && h.eq_ignore_ascii_case(&actual))
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Marqueur « mise à jour en attente ».
#[derive(Serialize, Deserialize, Debug)]
struct Pending {
    from_version: String,
    to_version: String,
    backup: PathBuf,
    /// Démarrages de la nouvelle version sans déclaration « saine ».
    launches: u32,
}

fn update_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("update")
}

fn pending_path(data_dir: &Path) -> PathBuf {
    update_dir(data_dir).join("pending.toml")
}

fn restored_path(data_dir: &Path) -> PathBuf {
    update_dir(data_dir).join("restored.toml")
}

fn io(e: std::io::Error) -> UpdateError {
    UpdateError::Io(e.to_string())
}

/// Télécharge, vérifie et installe `release`. L'application doit ensuite redémarrer.
pub fn install(release: &Release, current: &str, data_dir: &Path, user_agent: &str) -> Result<(), UpdateError> {
    let bytes = download(&release.asset_url, user_agent)?;
    let sums = String::from_utf8_lossy(&download(&release.sums_url, user_agent)?).into_owned();
    if !verify_sha256(&bytes, &sums, &release.asset_name) {
        return Err(UpdateError::Checksum);
    }
    let exe = std::env::current_exe().map_err(io)?;
    let dir = update_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(io)?;
    let backup = dir.join(format!("backup-{current}.bin"));
    std::fs::copy(&exe, &backup).map_err(io)?;

    let new = exe.with_extension("new");
    std::fs::write(&new, &bytes).map_err(io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)).map_err(io)?;
    }
    // Windows autorise à renommer l'exécutable en cours, pas à l'écraser.
    let old = exe.with_extension("old");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old).map_err(io)?;
    if let Err(e) = std::fs::rename(&new, &exe) {
        let _ = std::fs::rename(&old, &exe); // remise en place immédiate
        return Err(io(e));
    }
    let marker = Pending { from_version: current.to_owned(), to_version: release.version.clone(), backup, launches: 0 };
    std::fs::write(pending_path(data_dir), toml::to_string(&marker).unwrap_or_default()).map_err(io)?;
    // Le processus relancé par l'application hérite de ceci et attend notre fermeture
    // au lieu de se prendre pour un second lancement (voir `instance`).
    std::env::set_var(crate::instance::RESTART_ENV, "1");
    log::info!("Mise à jour {} -> {} installée, redémarrage requis", current, release.version);
    Ok(())
}

/// État au démarrage.
#[derive(Debug, PartialEq, Eq)]
pub enum Startup {
    Normal,
    /// L'ancienne version vient d'être restaurée : afficher la bannière (version restaurée).
    RolledBack(String),
    /// La nouvelle version a été restaurée en ancienne version et relancée : quitter.
    Relaunched,
}

/// À appeler au tout début de `main` (avant l'interface).
pub fn startup(data_dir: &Path, current: &str) -> Startup {
    if let Ok(text) = std::fs::read_to_string(restored_path(data_dir)) {
        let _ = std::fs::remove_file(restored_path(data_dir));
        return Startup::RolledBack(text.trim().to_owned());
    }
    let Some(mut p) = std::fs::read_to_string(pending_path(data_dir)).ok().and_then(|t| toml::from_str::<Pending>(&t).ok()) else {
        return Startup::Normal;
    };
    if p.to_version != current {
        let _ = std::fs::remove_file(pending_path(data_dir));
        return Startup::Normal;
    }
    p.launches += 1;
    if p.launches == 1 {
        let _ = std::fs::write(pending_path(data_dir), toml::to_string(&p).unwrap_or_default());
        return Startup::Normal;
    }
    // Deuxième démarrage sans déclaration « saine » : la nouvelle version a planté.
    log::error!("La version {current} n'a pas démarré correctement : restauration de {}", p.from_version);
    let restored = (|| -> std::io::Result<()> {
        let exe = std::env::current_exe()?;
        let failed = exe.with_extension("failed");
        let _ = std::fs::remove_file(&failed);
        std::fs::rename(&exe, &failed)?;
        std::fs::copy(&p.backup, &exe)?;
        std::fs::write(restored_path(data_dir), &p.from_version)?;
        std::fs::remove_file(pending_path(data_dir))?;
        std::process::Command::new(&exe).args(std::env::args().skip(1)).spawn()?;
        Ok(())
    })();
    match restored {
        Ok(()) => Startup::Relaunched,
        Err(e) => {
            log::error!("Restauration impossible : {e}");
            Startup::Normal
        }
    }
}

/// Déclare la version en cours saine : supprime le marqueur et les fichiers temporaires.
pub fn mark_healthy(data_dir: &Path) {
    if std::fs::remove_file(pending_path(data_dir)).is_ok() {
        log::info!("Nouvelle version déclarée saine");
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(exe.with_extension("old"));
        let _ = std::fs::remove_file(exe.with_extension("failed"));
    }
}

/// Temps de fonctionnement minimal avant de déclarer la nouvelle version saine.
pub const HEALTHY_AFTER: Duration = Duration::from_secs(20);

/// Déclare la version saine après [`HEALTHY_AFTER`] sans plantage (fil séparé).
pub fn mark_healthy_later(data_dir: PathBuf) {
    std::thread::spawn(move || {
        std::thread::sleep(HEALTHY_AFTER);
        mark_healthy(&data_dir);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(parse_version("v0.3.0"), Some((0, 3, 0)));
        assert_eq!(parse_version("1.2"), Some((1, 2, 0)));
        assert_eq!(parse_version("Win_&_Linux"), None);
        assert!(parse_version("v0.10.0") > parse_version("v0.9.9"));
    }

    fn gh(json: &str) -> GhRelease {
        serde_json::from_str(json).unwrap()
    }

    fn sample(tag: &str, draft: bool, pre: bool, with_bin: bool) -> GhRelease {
        let name = asset_name("rusty_x");
        let bin = if with_bin { format!(r#"{{"name":"{name}","browser_download_url":"https://h/bin","size":10}},"#) } else { String::new() };
        gh(&format!(
            r#"{{"tag_name":"{tag}","draft":{draft},"prerelease":{pre},"assets":[{bin}{{"name":"SHA256SUMS","browser_download_url":"https://h/sums","size":5}}]}}"#
        ))
    }

    #[test]
    fn release_selection() {
        let r = select_release(sample("v0.4.0", false, false, true), "rusty_x", "0.3.9").unwrap();
        assert_eq!((r.version.as_str(), r.asset_url.as_str(), r.sums_url.as_str()), ("0.4.0", "https://h/bin", "https://h/sums"));
        assert!(select_release(sample("v0.3.9", false, false, true), "rusty_x", "0.3.9").is_none()); // identique
        assert!(select_release(sample("v0.3.0", false, false, true), "rusty_x", "0.3.9").is_none()); // plus ancienne
        assert!(select_release(sample("v0.10.0", false, false, true), "rusty_x", "0.9.0").is_some()); // comparaison numérique
        assert!(select_release(sample("v0.4.0", true, false, true), "rusty_x", "0.3.9").is_none());
        assert!(select_release(sample("v0.4.0", false, true, true), "rusty_x", "0.3.9").is_none());
        assert!(select_release(sample("v0.4.0", false, false, false), "rusty_x", "0.3.9").is_none()); // pas de binaire
        assert!(select_release(sample("nightly", false, false, true), "rusty_x", "0.3.9").is_none());
    }

    #[test]
    fn asset_names_follow_convention() {
        let n = asset_name("rusty_bssh");
        assert!(n == "rusty_bssh.exe" || n == "rusty_bssh-linux-x86_64");
    }

    #[test]
    fn checksum_accepts_binary_marker_and_crlf() {
        let data = b"abc";
        let sum = hex(&Sha256::digest(data));
        let sums = format!("{sum} *app.exe
");
        assert!(verify_sha256(data, &sums, "app.exe"));
    }

    #[test]
    fn checksum_verification() {
        let data = b"rusty";
        let sum = hex(&Sha256::digest(data));
        let sums = format!("{sum}  app.exe\n0000  other\n");
        assert!(verify_sha256(data, &sums, "app.exe"));
        assert!(!verify_sha256(b"other", &sums, "app.exe"));
        assert!(!verify_sha256(data, &sums, "missing.exe"));
    }

    #[test]
    fn startup_counts_launches_then_normal_after_healthy() {
        let dir = std::env::temp_dir().join(format!("rusty_core_update_{}", std::process::id()));
        std::fs::create_dir_all(update_dir(&dir)).unwrap();
        let p = Pending { from_version: "0.1.0".into(), to_version: "0.2.0".into(), backup: dir.join("none"), launches: 0 };
        std::fs::write(pending_path(&dir), toml::to_string(&p).unwrap()).unwrap();
        assert_eq!(startup(&dir, "0.2.0"), Startup::Normal); // premier démarrage
        mark_healthy(&dir);
        assert_eq!(startup(&dir, "0.2.0"), Startup::Normal);
        std::fs::write(restored_path(&dir), "0.1.0").unwrap();
        assert_eq!(startup(&dir, "0.1.0"), Startup::RolledBack("0.1.0".into()));
        let _ = std::fs::remove_dir_all(dir);
    }
}
