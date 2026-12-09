//! Mise à jour automatique avec retour arrière (charte, 06).
//!
//! 1. [`check_throttled`] / [`check_now`] lisent la dernière release GitHub (`rusty-suite/<dépôt>`)
//!    par la redirection web `github.com/.../releases/latest` (jamais api.github.com, limité à
//!    60 requêtes/h), à chaque démarrage (au plus une fois par 15 min), et comparent les versions.
//! 2. [`install`] télécharge le binaire de la plateforme et `SHA256SUMS`, vérifie le SHA-256,
//!    garde l'ancienne version en sauvegarde, remplace l'exécutable et écrit le marqueur
//!    « mise à jour en attente ».
//! 3. Au lancement suivant, [`startup`] compte les démarrages de la nouvelle version ; si
//!    elle n'a pas été déclarée saine ([`mark_healthy`], après un temps de fonctionnement
//!    minimal) au bout de [`MAX_UNHEALTHY_LAUNCHES`] démarrages, l'ancienne version est
//!    restaurée et relancée, puis affiche « Version précédente restaurée ».
//!
//! Signature des binaires : la vérification Authenticode sera branchée quand les releases
//! seront signées (validé : certificat de signature de la suite) ; d'ici là, seul le SHA-256 est contrôlé.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// Nom du fichier publié pour cette plateforme (convention de la suite) : `<base>.exe` sous
/// Windows ; sous Linux, le paquet `<base avec tirets>_<version>_amd64.deb` (seul fichier
/// Linux publié depuis le 2026-12-04).
pub fn asset_name_for(base: &str, version: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        deb_name(base, version)
    }
}

/// Nom du paquet Debian d'un programme (`rusty_share` 0.7.0 → `rusty-share_0.7.0_amd64.deb`).
pub fn deb_name(base: &str, version: &str) -> String {
    format!("{}_{}_amd64.deb", base.replace('_', "-"), version.trim_start_matches('v'))
}

/// Organisation GitHub qui héberge les dépôts de la suite.
pub const ORG: &str = "rusty-suite";

/// Délai minimal entre deux vérifications automatiques (charte, 09). Court pour qu'une
/// version publiée soit vue au démarrage suivant : la redirection web n'est pas comptée
/// dans le quota de l'API, et ce délai évite seulement de questionner GitHub à chaque
/// redémarrage rapproché (mise à jour, essais).
pub const CHECK_INTERVAL_SECS: u64 = 15 * 60;

/// Pause après une réponse « trop de requêtes » (403/429) : aucune requête avant son terme,
/// même sur demande manuelle, pour ne jamais entrer dans une boucle de relances.
pub const RATE_LIMIT_BACKOFF_SECS: u64 = 6 * 3600;

/// Nombre maximal de redirections suivies à la main (renommage de dépôt + tag).
const MAX_HOPS: usize = 4;

/// Release disponible, plus récente que la version en cours.
#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub asset_url: String,
    pub asset_name: String,
    pub sums_url: String,
    /// Nom du programme (binaire contenu dans le paquet Linux : `/usr/bin/<base>`).
    pub base: String,
}

/// Erreur de mise à jour, traduite par l'application (clés `kit.update_*`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateError {
    Network(String),
    /// GitHub limite les requêtes (HTTP 403/429) : ne pas réessayer avant la fin de la pause.
    RateLimited,
    /// Le dépôt n'a aucune release publiée.
    NoRelease,
    NoAsset,
    Checksum,
    /// Le binaire téléchargé ne porte pas la signature de Rusty Suite (Windows).
    Unsigned,
    Io(String),
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UpdateError::Network(e) => write!(f, "network: {e}"),
            UpdateError::RateLimited => write!(f, "rate limited by GitHub"),
            UpdateError::NoRelease => write!(f, "no release published"),
            UpdateError::NoAsset => write!(f, "no binary for this platform"),
            UpdateError::Checksum => write!(f, "SHA-256 mismatch"),
            UpdateError::Unsigned => write!(f, "not signed by Rusty Suite"),
            UpdateError::Io(e) => write!(f, "io: {e}"),
        }
    }
}

/// Résultat d'une vérification pilotée par [`check_throttled`], affichable sans bloquer l'interface.
#[derive(Clone, Debug)]
pub enum UpdateStatus {
    /// Version à jour (ou aucune release exploitable).
    UpToDate,
    Available(Release),
    /// Limite GitHub atteinte : afficher `kit.update_rate_limited`, ne rien relancer.
    RateLimited,
    /// Échec réseau ordinaire : discret, la vérification sera retentée au prochain lancement.
    Failed(String),
}

/// Réponse minimale de l'API, utilisée seulement par le repli (une fois par lancement).
#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
}

/// « v1.2.3 » ou « 1.2.3 » → (1, 2, 3) ; `None` pour un tag non SemVer (ex. ancien tag).
pub fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let mut it = v.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u64>().ok());
    Some((it.next()??, it.next()??, it.next().flatten().unwrap_or(0)))
}

fn agent(user_agent: &str, url: &str) -> ureq::Request {
    ureq::get(url).set("User-Agent", user_agent).timeout(Duration::from_secs(30))
}

// ---------------------------------------------------------------------------------------------
// Résolution par le web (sans api.github.com : pas de limite de 60 requêtes/h)
// ---------------------------------------------------------------------------------------------

/// URL de la page « dernière release » : GitHub répond par une redirection vers le tag.
fn latest_url(owner: &str, repo: &str) -> String {
    format!("https://github.com/{owner}/{repo}/releases/latest")
}

/// URL de téléchargement d'un fichier de release (binaire ou `SHA256SUMS`), sans API.
pub fn asset_url(owner: &str, repo: &str, tag: &str, asset: &str) -> String {
    format!("https://github.com/{owner}/{repo}/releases/download/{tag}/{asset}")
}

/// Extrait le tag d'un en-tête `Location` (`.../releases/tag/vX.Y.Z`, éventuellement avec requête).
pub fn tag_from_location(location: &str) -> Option<String> {
    let rest = location.split("/releases/tag/").nth(1)?;
    let tag = rest.split(['?', '#', '/']).next()?.trim();
    (!tag.is_empty()).then(|| tag.to_owned())
}

/// Code HTTP → erreur « limite atteinte » (GitHub répond 429, parfois 403) ; pur, donc testable.
fn rate_limit_status(code: u16) -> Option<UpdateError> {
    matches!(code, 403 | 429).then_some(UpdateError::RateLimited)
}

fn map_http_error(e: ureq::Error) -> UpdateError {
    match e {
        ureq::Error::Status(code, _) => {
            rate_limit_status(code).unwrap_or_else(|| if code == 404 { UpdateError::NoRelease } else { UpdateError::Network(format!("HTTP {code}")) })
        }
        other => UpdateError::Network(other.to_string()),
    }
}

/// Requête sans suivi des redirections : renvoie (code, `Location`).
fn request_no_follow(method: &str, url: &str, user_agent: &str) -> Result<(u16, Option<String>), UpdateError> {
    let agent = ureq::AgentBuilder::new().redirects(0).timeout(Duration::from_secs(30)).build();
    match agent.request(method, url).set("User-Agent", user_agent).call() {
        Ok(r) => Ok((r.status(), r.header("Location").map(str::to_owned))),
        // Selon la version d'ureq, un 3xx non suivi peut arriver comme erreur de statut.
        Err(ureq::Error::Status(code, r)) if (300..400).contains(&code) => Ok((code, r.header("Location").map(str::to_owned))),
        Err(e) => Err(map_http_error(e)),
    }
}

/// Rend absolue une cible de redirection, en refusant tout autre hôte que github.com.
fn resolve_location(loc: &str) -> Option<String> {
    if loc.starts_with('/') {
        Some(format!("https://github.com{loc}"))
    } else if loc.starts_with("https://github.com/") {
        Some(loc.to_owned())
    } else {
        None
    }
}

/// Lit le dernier tag par la redirection web (une requête, deux en cas de dépôt renommé).
fn latest_tag_web(owner: &str, repo: &str, user_agent: &str) -> Result<String, UpdateError> {
    let mut url = latest_url(owner, repo);
    for _ in 0..MAX_HOPS {
        let (code, loc) = request_no_follow("GET", &url, user_agent)?;
        let Some(loc) = loc.filter(|_| (300..400).contains(&code)) else {
            return Err(UpdateError::NoRelease);
        };
        if let Some(tag) = tag_from_location(&loc) {
            return Ok(tag);
        }
        // Dépôt renommé (301 vers le nouveau nom) : on suit, mais seulement sur github.com.
        url = resolve_location(&loc).ok_or_else(|| UpdateError::Network("unexpected redirect".into()))?;
    }
    Err(UpdateError::NoRelease)
}

/// Repli unique : l'API, seulement si la méthode web a échoué pour une raison réseau.
/// Jamais après une limitation (l'API serait limitée aussi) et au plus une fois par lancement.
fn latest_tag_api_once(owner: &str, repo: &str, user_agent: &str) -> Result<String, UpdateError> {
    static USED: AtomicBool = AtomicBool::new(false);
    if USED.swap(true, Ordering::SeqCst) {
        return Err(UpdateError::Network("API fallback already used".into()));
    }
    log::warn!("Résolution web impossible pour {repo} : repli unique sur l'API GitHub");
    let url = format!("https://api.github.com/repos/{owner}/{repo}/releases/latest");
    let rel: GhRelease = agent(user_agent, &url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(map_http_error)?
        .into_json()
        .map_err(|e| UpdateError::Network(e.to_string()))?;
    Ok(rel.tag_name)
}

type TagCache = Mutex<HashMap<String, Result<String, UpdateError>>>;

fn tag_cache() -> &'static TagCache {
    static CACHE: OnceLock<TagCache> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

fn resolve_tag(owner: &str, repo: &str, user_agent: &str) -> Result<String, UpdateError> {
    let result = match latest_tag_web(owner, repo, user_agent) {
        Err(UpdateError::Network(e)) => {
            log::warn!("Redirection GitHub illisible pour {repo} : {e}");
            latest_tag_api_once(owner, repo, user_agent)
        }
        other => other,
    };
    if result == Err(UpdateError::RateLimited) {
        log::warn!("GitHub limite les requêtes (HTTP 403/429) : vérification suspendue, aucune relance");
    }
    tag_cache().lock().unwrap().insert(format!("{owner}/{repo}"), result.clone());
    result
}

/// Dernier tag publié (`vX.Y.Z`) d'un dépôt, sans api.github.com. Mis en cache pour le
/// processus, succès comme échecs : plusieurs appels pour un même dépôt = une seule requête.
pub fn latest_tag(owner: &str, repo: &str, user_agent: &str) -> Result<String, UpdateError> {
    if let Some(hit) = tag_cache().lock().unwrap().get(&format!("{owner}/{repo}")) {
        return hit.clone();
    }
    resolve_tag(owner, repo, user_agent)
}

/// Comme [`latest_tag`] mais ignore le cache : réservé à l'action manuelle « Vérifier maintenant ».
pub fn latest_tag_fresh(owner: &str, repo: &str, user_agent: &str) -> Result<String, UpdateError> {
    resolve_tag(owner, repo, user_agent)
}

/// Construit la release à proposer depuis un tag (séparé pour être testable hors ligne).
/// `None` : tag non SemVer ou version pas plus récente que `current`. Les brouillons et
/// pré-releases n'apparaissent jamais : `/releases/latest` ne les renvoie pas.
fn release_from_tag(tag: &str, repo: &str, asset_base: &str, current: &str) -> Option<Release> {
    let (latest, cur) = (parse_version(tag)?, parse_version(current)?);
    if latest <= cur {
        return None;
    }
    let name = asset_name_for(asset_base, tag);
    Some(Release {
        version: tag.trim_start_matches('v').to_owned(),
        asset_url: asset_url(ORG, repo, tag, &name),
        asset_name: name,
        sums_url: asset_url(ORG, repo, tag, "SHA256SUMS"),
        base: asset_base.to_owned(),
    })
}

/// Vérifie qu'un fichier de release existe (HEAD : le web répond 302 vers le CDN, 404 sinon).
/// On ne propose jamais une mise à jour dont le binaire ou `SHA256SUMS` manque.
fn asset_exists(url: &str, user_agent: &str) -> Result<bool, UpdateError> {
    match request_no_follow("HEAD", url, user_agent) {
        Ok((code, _)) => Ok(code < 400),
        Err(UpdateError::NoRelease) => Ok(false),
        Err(e) => Err(e),
    }
}

/// Cherche une version plus récente que `current` pour le dépôt `repo` (sans throttle :
/// préférer [`check_throttled`] dans les applications).
pub fn check(repo: &str, asset_base: &str, current: &str, user_agent: &str) -> Result<Option<Release>, UpdateError> {
    let tag = match latest_tag(ORG, repo, user_agent) {
        Ok(t) => t,
        Err(UpdateError::NoRelease) => return Ok(None),
        Err(e) => return Err(e),
    };
    release_if_assets(&tag, repo, asset_base, current, user_agent)
}

/// Release à proposer si le tag est plus récent et si ses fichiers existent réellement.
fn release_if_assets(tag: &str, repo: &str, asset_base: &str, current: &str, user_agent: &str) -> Result<Option<Release>, UpdateError> {
    let Some(rel) = release_from_tag(tag, repo, asset_base, current) else { return Ok(None) };
    if asset_exists(&rel.asset_url, user_agent)? && asset_exists(&rel.sums_url, user_agent)? {
        Ok(Some(rel))
    } else {
        Ok(None)
    }
}

// ---------------------------------------------------------------------------------------------
// Fréquence des vérifications (au plus une par 15 min, pause après une limitation)
// ---------------------------------------------------------------------------------------------

/// État persistant des vérifications, dans `<données>/update/check.toml`.
#[derive(Serialize, Deserialize, Default, Debug, PartialEq, Eq)]
#[serde(default)]
struct CheckState {
    /// Dernière vérification réussie (secondes Unix).
    last_ok: u64,
    /// Aucune requête avant cet instant (secondes Unix) : pause après une limitation.
    blocked_until: u64,
    /// Dernier tag vu : permet de re-proposer la mise à jour sans réseau pendant le délai.
    latest_tag: String,
}

/// Décision de vérifier maintenant (pure). `force` : demande manuelle, qui ignore le délai de
/// minimal mais jamais la pause après limitation.
fn should_check(state: &CheckState, now: u64, force: bool) -> bool {
    if now < state.blocked_until {
        return false;
    }
    force || now.saturating_sub(state.last_ok) >= CHECK_INTERVAL_SECS
}

fn state_path(data_dir: &Path) -> PathBuf {
    update_dir(data_dir).join("check.toml")
}

fn load_state(data_dir: &Path) -> CheckState {
    std::fs::read_to_string(state_path(data_dir)).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
}

fn save_state(data_dir: &Path, state: &CheckState) {
    let _ = std::fs::create_dir_all(update_dir(data_dir));
    let _ = std::fs::write(state_path(data_dir), toml::to_string(state).unwrap_or_default());
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Erreur → statut affichable (pur) ; `NoRelease` et `NoAsset` ne sont pas des échecs.
fn status_from_error(e: UpdateError) -> UpdateStatus {
    match e {
        UpdateError::RateLimited => UpdateStatus::RateLimited,
        UpdateError::NoRelease | UpdateError::NoAsset => UpdateStatus::UpToDate,
        other => UpdateStatus::Failed(other.to_string()),
    }
}

fn check_with(data_dir: &Path, repo: &str, asset_base: &str, current: &str, user_agent: &str, force: bool) -> UpdateStatus {
    let now = now_secs();
    let mut state = load_state(data_dir);
    if now < state.blocked_until {
        return UpdateStatus::RateLimited;
    }
    if !should_check(&state, now, force) {
        // Délai minimal non écoulé : aucune requête, on rejoue le dernier résultat connu.
        return release_from_tag(&state.latest_tag, repo, asset_base, current).map_or(UpdateStatus::UpToDate, UpdateStatus::Available);
    }
    let tag = if force { latest_tag_fresh(ORG, repo, user_agent) } else { latest_tag(ORG, repo, user_agent) };
    let outcome = tag.and_then(|tag| {
        state.last_ok = now;
        state.latest_tag = tag.clone();
        release_if_assets(&tag, repo, asset_base, current, user_agent)
    });
    match outcome {
        Ok(rel) => {
            save_state(data_dir, &state);
            rel.map_or(UpdateStatus::UpToDate, UpdateStatus::Available)
        }
        Err(e) => {
            if e == UpdateError::RateLimited {
                state.blocked_until = now + RATE_LIMIT_BACKOFF_SECS;
                save_state(data_dir, &state);
            }
            status_from_error(e)
        }
    }
}

/// Vérification automatique (au démarrage) : au plus une fois par 15 min, pause après limitation.
/// Bloquant : à appeler dans un fil séparé.
pub fn check_throttled(data_dir: &Path, repo: &str, asset_base: &str, current: &str, user_agent: &str) -> UpdateStatus {
    check_with(data_dir, repo, asset_base, current, user_agent, false)
}

/// Action manuelle « Vérifier maintenant » : ignore le délai minimal (pas la pause après limitation).
pub fn check_now(data_dir: &Path, repo: &str, asset_base: &str, current: &str, user_agent: &str) -> UpdateStatus {
    check_with(data_dir, repo, asset_base, current, user_agent, true)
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
    // Linux : le paquet .deb. Installé par le système (programme dans /usr) : le paquet est
    // installé avec les droits d'administration (demandés par le système) ; sinon le
    // binaire est sorti du paquet et remplace l'actuel, comme sous Windows.
    #[cfg(unix)]
    let bytes = if release.asset_name.ends_with(".deb") {
        if exe.starts_with("/usr/") {
            return install_deb_system(release, &bytes, current, data_dir);
        }
        binary_from_deb(&bytes, &release.base, data_dir)?
    } else {
        bytes
    };
    let dir = update_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(io)?;
    let backup = dir.join(format!("backup-{current}.bin"));
    std::fs::copy(&exe, &backup).map_err(io)?;

    let new = exe.with_extension("new");
    std::fs::write(&new, &bytes).map_err(io)?;
    // Windows : la nouvelle version doit porter la signature de Rusty Suite (voir
    // `signature`). Une somme SHA-256 seule ne suffit pas : `SHA256SUMS` peut avoir été
    // remplacé en même temps que le binaire.
    #[cfg(windows)]
    {
        let sig = crate::signature::check_file(&new);
        if !sig.is_trusted() {
            let _ = std::fs::remove_file(&new);
            log::warn!("Mise à jour {} refusée : signature {:?}", release.version, sig);
            return Err(UpdateError::Unsigned);
        }
    }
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

/// Installe le paquet avec `pkexec apt-get install` (fenêtre de mot de passe du système).
/// Pas de retour en arrière automatique : la version précédente reste installable par apt.
#[cfg(unix)]
fn install_deb_system(release: &Release, bytes: &[u8], current: &str, data_dir: &Path) -> Result<(), UpdateError> {
    let dir = update_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(io)?;
    let deb = dir.join(&release.asset_name);
    std::fs::write(&deb, bytes).map_err(io)?;
    let status = std::process::Command::new("pkexec")
        .args(["apt-get", "install", "-y", "--allow-downgrades"])
        .arg(&deb)
        .status()
        .map_err(io)?;
    let _ = std::fs::remove_file(&deb);
    if !status.success() {
        return Err(UpdateError::Io(format!("apt-get : code {}", status.code().unwrap_or(-1))));
    }
    std::env::set_var(crate::instance::RESTART_ENV, "1");
    log::info!("Mise à jour {} -> {} installée par le paquet, redémarrage requis", current, release.version);
    Ok(())
}

/// Binaire `/usr/bin/<base>` contenu dans un paquet .deb (outils dpkg du système).
#[cfg(unix)]
fn binary_from_deb(deb: &[u8], base: &str, data_dir: &Path) -> Result<Vec<u8>, UpdateError> {
    let dir = update_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(io)?;
    let path = dir.join("update.deb");
    std::fs::write(&path, deb).map_err(io)?;
    let script = format!("dpkg-deb --fsys-tarfile \"$1\" | tar -xO ./usr/bin/{base}");
    let out = std::process::Command::new("sh").args(["-c", &script, "sh"]).arg(&path).output().map_err(io)?;
    let _ = std::fs::remove_file(&path);
    if !out.status.success() || out.stdout.len() < 1024 {
        return Err(UpdateError::NoAsset);
    }
    Ok(out.stdout)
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
    if p.launches < MAX_UNHEALTHY_LAUNCHES {
        let _ = std::fs::write(pending_path(data_dir), toml::to_string(&p).unwrap_or_default());
        return Startup::Normal;
    }
    // Plusieurs démarrages de suite sans déclaration « saine » : la nouvelle version plante.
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

/// Démarrages tolérés avant de déclarer la nouvelle version en échec. Une seule relance
/// rapide (fermeture puis réouverture, relance en administrateur avant [`HEALTHY_AFTER`])
/// faisait restaurer l'ancienne version à tort : une version qui plante, elle, plante à
/// chaque démarrage et est toujours restaurée.
pub const MAX_UNHEALTHY_LAUNCHES: u32 = 3;

/// Code de sortie d'un serveur en service qui vient de se mettre à jour : non nul, pour que
/// le gestionnaire de services (tâche planifiée Windows « relancer en cas d'échec », systemd
/// `Restart=on-failure`) le relance aussitôt sur la nouvelle version.
pub const UPDATED_EXIT_CODE: i32 = 75;
/// Délai avant la première vérification d'un serveur en service, puis intervalle.
pub const SERVICE_FIRST_CHECK: Duration = Duration::from_secs(60);
pub const SERVICE_CHECK_EVERY: Duration = Duration::from_secs(6 * 3600);

/// Mises à jour d'un serveur **en service** (sans fenêtre pour les proposer) : vérification
/// une minute après le démarrage puis toutes les 6 heures (même délai minimal que
/// l'interface) ; une version trouvée est installée (empreinte SHA-256 et signature
/// vérifiées comme pour l'interface), puis le programme quitte avec [`UPDATED_EXIT_CODE`]
/// pour être relancé par le système sur la nouvelle version. `enabled()` est relu avant
/// chaque vérification (réglage « Rechercher les mises à jour »).
///
/// La version installée est déclarée saine après [`HEALTHY_AFTER`] de fonctionnement
/// (`mark_healthy_later`, à appeler aussi en service).
pub fn spawn_service_updates(data_dir: PathBuf, repo: &'static str, asset_base: &'static str, current: &'static str, user_agent: String, enabled: impl Fn() -> bool + Send + 'static) {
    std::thread::spawn(move || {
        std::thread::sleep(SERVICE_FIRST_CHECK);
        loop {
            if enabled() {
                match check_throttled(&data_dir, repo, asset_base, current, &user_agent) {
                    UpdateStatus::Available(release) => {
                        log::info!("Mise à jour {current} -> {} trouvée par le service", release.version);
                        match install(&release, current, &data_dir, &user_agent) {
                            Ok(()) => {
                                log::info!("Mise à jour {} installée : redémarrage du service", release.version);
                                log::logger().flush();
                                std::process::exit(UPDATED_EXIT_CODE);
                            }
                            Err(e) => log::warn!("Mise à jour du service impossible : {e:?}"),
                        }
                    }
                    UpdateStatus::Failed(e) => log::warn!("Vérification des mises à jour (service) impossible : {e}"),
                    UpdateStatus::UpToDate | UpdateStatus::RateLimited => {}
                }
            }
            std::thread::sleep(SERVICE_CHECK_EVERY);
        }
    });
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

    #[test]
    fn tag_from_location_header() {
        assert_eq!(tag_from_location("https://github.com/rusty-suite/rusty_smart/releases/tag/v0.4.1").as_deref(), Some("v0.4.1"));
        assert_eq!(tag_from_location("/rusty-suite/x/releases/tag/v1.0.0?foo=1").as_deref(), Some("v1.0.0"));
        assert_eq!(tag_from_location("https://github.com/rusty-suite/x/releases"), None);
        assert_eq!(tag_from_location("https://github.com/rusty-suite/x/releases/tag/"), None);
    }

    #[test]
    fn asset_url_building() {
        assert_eq!(asset_url("rusty-suite", "rusty_x", "v0.4.0", "SHA256SUMS"), "https://github.com/rusty-suite/rusty_x/releases/download/v0.4.0/SHA256SUMS");
        assert_eq!(latest_url("rusty-suite", "rusty_x"), "https://github.com/rusty-suite/rusty_x/releases/latest");
        assert_eq!(resolve_location("/a/b").as_deref(), Some("https://github.com/a/b"));
        assert_eq!(resolve_location("https://evil.example/a"), None);
    }

    #[test]
    fn release_selection() {
        let r = release_from_tag("v0.4.0", "rusty_x", "rusty_x", "0.3.9").unwrap();
        assert_eq!(r.version, "0.4.0");
        assert_eq!(r.asset_url, asset_url(ORG, "rusty_x", "v0.4.0", &asset_name_for("rusty_x", "v0.4.0")));
        assert_eq!(r.sums_url, asset_url(ORG, "rusty_x", "v0.4.0", "SHA256SUMS"));
        assert!(release_from_tag("v0.3.9", "r", "r", "0.3.9").is_none()); // identique
        assert!(release_from_tag("v0.3.0", "r", "r", "0.3.9").is_none()); // plus ancienne
        assert!(release_from_tag("v0.10.0", "r", "r", "0.9.0").is_some()); // comparaison numérique
        assert!(release_from_tag("nightly", "r", "r", "0.3.9").is_none());
    }

    #[test]
    fn throttle_decision() {
        let day = CHECK_INTERVAL_SECS; // délai minimal
        let s = CheckState { last_ok: 1000, blocked_until: 0, latest_tag: String::new() };
        assert!(should_check(&CheckState::default(), day + 5000, false)); // jamais vérifié
        assert!(!should_check(&s, 1000 + day - 1, false)); // dans le délai
        assert!(should_check(&s, 1000 + day, false)); // délai écoulé
        assert!(should_check(&s, 1001, true)); // manuel : ignore le délai
        let blocked = CheckState { blocked_until: 9000, ..s };
        assert!(!should_check(&blocked, 8999, true)); // pause : même en manuel
        assert!(should_check(&blocked, 9000 + day, false));
    }

    #[test]
    fn rate_limit_mapping() {
        assert_eq!(rate_limit_status(429), Some(UpdateError::RateLimited));
        assert_eq!(rate_limit_status(403), Some(UpdateError::RateLimited));
        assert_eq!(rate_limit_status(404), None);
        assert!(matches!(status_from_error(UpdateError::RateLimited), UpdateStatus::RateLimited));
        assert!(matches!(status_from_error(UpdateError::NoRelease), UpdateStatus::UpToDate));
        assert!(matches!(status_from_error(UpdateError::Network("x".into())), UpdateStatus::Failed(_)));
    }

    /// Réseau réel, lancé à la main : `cargo test -p rusty_core -- --ignored web_redirect`.
    #[test]
    #[ignore]
    fn web_redirect_live() {
        let tag = latest_tag("rusty-suite", "rusty_smart", "rusty_kit-test").unwrap();
        assert!(parse_version(&tag).is_some(), "tag: {tag}");
    }

    /// Linux avec les outils dpkg : le binaire sort intact d'un vrai paquet .deb.
    #[cfg(unix)]
    #[test]
    fn binary_is_extracted_from_a_real_deb() {
        if std::process::Command::new("dpkg-deb").arg("--version").output().is_err() {
            return; // système sans dpkg : rien à vérifier
        }
        let dir = std::env::temp_dir().join(format!("rk_deb_{}", std::process::id()));
        let root = dir.join("root");
        std::fs::create_dir_all(root.join("usr/bin")).unwrap();
        std::fs::create_dir_all(root.join("DEBIAN")).unwrap();
        let content: Vec<u8> = (0..4096u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(root.join("usr/bin/rusty_t"), &content).unwrap();
        std::fs::write(root.join("DEBIAN/control"), "Package: rusty-t
Version: 1.0.0
Architecture: amd64
Maintainer: t <t@example.invalid>
Description: t
").unwrap();
        let deb = dir.join("t.deb");
        assert!(std::process::Command::new("dpkg-deb").args(["--build", "--root-owner-group"]).arg(&root).arg(&deb).output().unwrap().status.success());
        let bytes = std::fs::read(&deb).unwrap();
        assert_eq!(binary_from_deb(&bytes, "rusty_t", &dir).unwrap(), content);
        assert!(binary_from_deb(&bytes, "autre", &dir).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn asset_names_follow_convention() {
        let n = asset_name_for("rusty_bssh", "v0.12.1");
        assert!(n == "rusty_bssh.exe" || n == "rusty-bssh_0.12.1_amd64.deb", "{n}");
        assert_eq!(deb_name("rusty_share", "0.7.0"), "rusty-share_0.7.0_amd64.deb");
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
        // Relance rapide (ex. en administrateur) avant d'être déclarée saine : pas d'échec.
        assert_eq!(startup(&dir, "0.2.0"), Startup::Normal);
        let left: Pending = toml::from_str(&std::fs::read_to_string(pending_path(&dir)).unwrap()).unwrap();
        assert_eq!(left.launches, 2);
        mark_healthy(&dir);
        assert_eq!(startup(&dir, "0.2.0"), Startup::Normal);
        std::fs::write(restored_path(&dir), "0.1.0").unwrap();
        assert_eq!(startup(&dir, "0.1.0"), Startup::RolledBack("0.1.0".into()));
        let _ = std::fs::remove_dir_all(dir);
    }
}
