//! Mode service des serveurs de la suite (standard Rusty Suite) : le serveur tourne sans
//! fenêtre, démarre avec l'ordinateur et redémarre seul après une panne.
//!
//! - Windows : tâche planifiée « au démarrage », compte système, relance en cas d'échec
//!   (définie par un fichier XML : aucun problème de guillemets dans les chemins).
//! - Linux : service systemd, exécuté sous le compte de la personne qui l'installe (mêmes
//!   données que l'interface).
//!
//! Le programme est lancé avec [`SERVE_ARG`] et [`DATA_ARG`] `<dossier>` : il utilise le même
//! dossier de données que l'interface, quel que soit le compte du service. Pendant qu'il
//! tourne, il écrit un **fichier d'état** ([`write_status`], toutes les [`HEARTBEAT`]) que
//! l'interface lit ([`status`]) : en marche, depuis quand, à quelles adresses.
//!
//! Installer, retirer et redémarrer demandent les droits d'administration (UAC sous Windows,
//! `pkexec` sous Linux) : une fenêtre du système le demande, jamais en silence. Sous
//! Windows, le programme se relance lui-même en administrateur avec [`ADMIN_ARG`] ; cette
//! instance est prise en charge par [`serve_args`] (aucun appel à ajouter dans les
//! programmes) et passe par l'API du Planificateur de tâches, sans PowerShell ni
//! `schtasks` (voir `service_win`).

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Argument qui lance le serveur sans fenêtre.
pub const SERVE_ARG: &str = "--serve";
/// Argument qui donne le dossier de données (suivi du chemin).
pub const DATA_ARG: &str = "--data";
/// Windows : instance relancée en administrateur pour une action sur la tâche du service
/// (`--service-admin <action> <id> <nom affiché> <dossier de données>`).
pub const ADMIN_ARG: &str = "--service-admin";
/// Message d'erreur laissé par l'instance élevée (dans le dossier de données), lu puis
/// effacé par l'interface : la raison s'affiche au lieu d'un simple code.
#[cfg_attr(not(windows), allow(dead_code))]
const ADMIN_ERROR_FILE: &str = "service-admin-error.txt";
/// Fréquence d'écriture du fichier d'état.
pub const HEARTBEAT: Duration = Duration::from_secs(10);
/// Au-delà, un fichier d'état non rafraîchi veut dire : le service ne tourne plus.
const STALE_AFTER: u64 = 35;
/// Nom du fichier d'état, dans le dossier de données.
const STATUS_FILE: &str = "service-status.toml";
/// Dossier des tâches planifiées de la suite (Windows).
const TASK_FOLDER: &str = "Rusty Suite";

/// Un programme serveur de la suite installable en service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Service {
    /// Identifiant du programme (`rusty_share`) : nom de la tâche ou du service.
    pub id: String,
    /// Nom affiché (`Rusty Share`).
    pub display: String,
    pub exe: PathBuf,
    pub data_dir: PathBuf,
}

/// État lu par l'interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    NotInstalled,
    /// Installé, mais le serveur ne tourne pas (arrêté, en échec ou en cours de démarrage).
    Stopped,
    Running(Status),
}

/// Contenu du fichier d'état écrit par le serveur en service.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Status {
    pub pid: u32,
    /// Démarrage et dernière écriture (secondes Unix).
    pub started: u64,
    pub updated: u64,
    /// Adresses où la vue web répond.
    #[serde(default)]
    pub urls: Vec<String>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Action demandée à l'instance élevée (Windows).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdminAction {
    Install,
    Uninstall,
    Restart,
    /// Arrête le serveur sans retirer le service (il redémarrera avec l'ordinateur).
    Stop,
    /// Démarre le service installé.
    Start,
}

impl AdminAction {
    fn name(self) -> &'static str {
        match self {
            AdminAction::Install => "install",
            AdminAction::Uninstall => "uninstall",
            AdminAction::Restart => "restart",
            AdminAction::Stop => "stop",
            AdminAction::Start => "start",
        }
    }
}

/// Instance relancée en administrateur ? Renvoie l'action et le service visé
/// (programme : l'exécutable en cours, jamais un chemin reçu en argument).
pub fn admin_args(args: &[String]) -> Option<(AdminAction, Service)> {
    let i = args.iter().position(|a| a == ADMIN_ARG)?;
    let action = match args.get(i + 1)?.as_str() {
        "install" => AdminAction::Install,
        "uninstall" => AdminAction::Uninstall,
        "restart" => AdminAction::Restart,
        "stop" => AdminAction::Stop,
        "start" => AdminAction::Start,
        _ => return None,
    };
    let (id, display, data) = (args.get(i + 2)?, args.get(i + 3)?, args.get(i + 4)?);
    let exe = std::env::current_exe().ok()?;
    Some((action, Service::new(id, display, exe, PathBuf::from(data))))
}

/// Lancé en service ? (arguments de la ligne de commande) ; renvoie le dossier de données imposé.
///
/// Windows : une instance relancée en administrateur ([`ADMIN_ARG`]) fait son action sur la
/// tâche puis **termine le processus** ici (code 0 si réussi), avant toute fenêtre.
pub fn serve_args(args: &[String]) -> Option<Option<PathBuf>> {
    #[cfg(windows)]
    if let Some((action, svc)) = admin_args(args) {
        let code = match svc.apply(action) {
            Ok(()) => 0,
            Err(e) => {
                let _ = std::fs::write(svc.data_dir.join(ADMIN_ERROR_FILE), &e);
                1
            }
        };
        std::process::exit(code);
    }
    if !args.iter().any(|a| a == SERVE_ARG) {
        return None;
    }
    let data = args.iter().position(|a| a == DATA_ARG).and_then(|i| args.get(i + 1)).map(PathBuf::from);
    Some(data)
}

/// Écrit (ou rafraîchit) le fichier d'état ; `started` reste celui du premier appel.
pub fn write_status(data_dir: &Path, started: u64, urls: &[String]) -> std::io::Result<()> {
    let s = Status { pid: std::process::id(), started, updated: now(), urls: urls.to_vec() };
    let text = toml::to_string(&s).map_err(std::io::Error::other)?;
    let tmp = data_dir.join(format!("{STATUS_FILE}.tmp"));
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, data_dir.join(STATUS_FILE))
}

/// Supprime le fichier d'état (arrêt propre du serveur en service).
pub fn clear_status(data_dir: &Path) {
    let _ = std::fs::remove_file(data_dir.join(STATUS_FILE));
}

/// Démarre l'écriture périodique du fichier d'état (fil en arrière-plan) ; renvoie l'heure de départ.
pub fn start_heartbeat(data_dir: PathBuf, urls: Vec<String>) -> u64 {
    let started = now();
    let _ = write_status(&data_dir, started, &urls);
    std::thread::spawn(move || loop {
        std::thread::sleep(HEARTBEAT);
        let _ = write_status(&data_dir, started, &urls);
    });
    started
}

/// Fichier d'état récent (le serveur en service tourne).
fn fresh_status(data_dir: &Path, at: u64) -> Option<Status> {
    let s: Status = toml::from_str(&std::fs::read_to_string(data_dir.join(STATUS_FILE)).ok()?).ok()?;
    (at.saturating_sub(s.updated) <= STALE_AFTER).then_some(s)
}

impl Service {
    pub fn new(id: &str, display: &str, exe: PathBuf, data_dir: PathBuf) -> Self {
        Self { id: id.to_string(), display: display.to_string(), exe, data_dir }
    }

    /// Service du programme en cours (exécutable actuel).
    pub fn current(id: &str, display: &str, data_dir: &Path) -> Option<Self> {
        Some(Self::new(id, display, std::env::current_exe().ok()?, data_dir.to_path_buf()))
    }

    /// Arguments du serveur en service.
    pub fn args(&self) -> Vec<String> {
        vec![SERVE_ARG.into(), DATA_ARG.into(), self.data_dir.display().to_string()]
    }

    /// État actuel : installé ? en marche (fichier d'état récent) ?
    pub fn state(&self) -> State {
        if let Some(s) = fresh_status(&self.data_dir, now()) {
            return State::Running(s);
        }
        if self.installed() {
            State::Stopped
        } else {
            State::NotInstalled
        }
    }

    // ── Windows ──────────────────────────────────────────────────────────────

    /// Nom complet de la tâche planifiée.
    pub fn task_name(&self) -> String {
        format!("{TASK_FOLDER}\\{}", self.id)
    }

    /// Définition XML de la tâche : au démarrage, compte système, sans limite de durée,
    /// relance toutes les minutes en cas d'échec, une seule instance.
    pub fn task_xml(&self) -> String {
        let x = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
        let args = self.args().iter().map(|a| if a.contains(' ') { format!("\"{a}\"") } else { a.clone() }).collect::<Vec<_>>().join(" ");
        let dir = self.exe.parent().map(|p| p.display().to_string()).unwrap_or_default();
        format!(
            r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>{desc}</Description></RegistrationInfo>
  <Triggers><BootTrigger><Enabled>true</Enabled></BootTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>S-1-5-18</UserId><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <RestartOnFailure><Interval>PT1M</Interval><Count>999</Count></RestartOnFailure>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author"><Exec><Command>{cmd}</Command><Arguments>{args}</Arguments><WorkingDirectory>{dir}</WorkingDirectory></Exec></Actions>
</Task>
"#,
            desc = x(&format!("{} (Rusty Suite)", self.display)),
            cmd = x(&self.exe.display().to_string()),
            args = x(&args),
            dir = x(&dir),
        )
    }

    /// Arguments de l'instance élevée pour `action`.
    pub fn admin_command(&self, action: AdminAction) -> Vec<String> {
        vec![ADMIN_ARG.into(), action.name().into(), self.id.clone(), self.display.clone(), self.data_dir.display().to_string()]
    }

    /// Relance le programme en administrateur pour `action` et attend son résultat.
    #[cfg(windows)]
    fn elevated_action(&self, action: AdminAction) -> Result<(), String> {
        let err_file = self.data_dir.join(ADMIN_ERROR_FILE);
        let _ = std::fs::remove_file(&err_file);
        let r = rusty_core::elevate::run_elevated_and_wait(&self.admin_command(action));
        // Raison laissée par l'instance élevée, plus parlante que son code de sortie.
        match (r, std::fs::read_to_string(&err_file)) {
            (Err(_), Ok(reason)) => {
                let _ = std::fs::remove_file(&err_file);
                Err(reason)
            }
            (r, _) => r,
        }
    }

    /// Action faite par l'instance élevée (API du Planificateur de tâches).
    #[cfg(windows)]
    fn apply(&self, action: AdminAction) -> Result<(), String> {
        use crate::service_win as task;
        match action {
            AdminAction::Install => {
                task::register(TASK_FOLDER, &self.id, &self.task_xml())?;
                task::run(TASK_FOLDER, &self.id)
            }
            AdminAction::Uninstall => {
                // Arrêt d'abord ; une tâche déjà arrêtée n'est pas une erreur.
                let _ = task::stop(TASK_FOLDER, &self.id);
                task::delete(TASK_FOLDER, &self.id)
            }
            AdminAction::Restart => {
                let _ = task::stop(TASK_FOLDER, &self.id);
                task::run(TASK_FOLDER, &self.id)
            }
            AdminAction::Stop => task::stop(TASK_FOLDER, &self.id),
            AdminAction::Start => task::run(TASK_FOLDER, &self.id),
        }
    }

    // ── Linux ────────────────────────────────────────────────────────────────

    /// Nom de l'unité systemd.
    pub fn unit_name(&self) -> String {
        format!("rusty-suite-{}.service", self.id.replace('_', "-"))
    }

    /// Unité systemd : sous le compte `user`, relance en cas d'échec, après le réseau.
    pub fn unit_file(&self, user: &str) -> String {
        let q = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
        let exec = std::iter::once(q(&self.exe.display().to_string())).chain(self.args().iter().map(|a| q(a))).collect::<Vec<_>>().join(" ");
        format!(
            "[Unit]\nDescription={} (Rusty Suite)\nAfter=network-online.target\nWants=network-online.target\n\n\
             [Service]\nType=simple\nUser={user}\nExecStart={exec}\nRestart=on-failure\nRestartSec=10\n\n\
             [Install]\nWantedBy=multi-user.target\n",
            self.display
        )
    }

    // ── Actions ──────────────────────────────────────────────────────────────

    /// Le service est-il installé ?
    pub fn installed(&self) -> bool {
        #[cfg(windows)]
        {
            crate::service_win::exists(TASK_FOLDER, &self.id)
        }
        #[cfg(not(windows))]
        {
            std::path::Path::new("/etc/systemd/system").join(self.unit_name()).is_file()
        }
    }

    /// Installe et démarre le service (droits d'administration demandés).
    pub fn install(&self) -> Result<(), String> {
        #[cfg(windows)]
        {
            self.elevated_action(AdminAction::Install)
        }
        #[cfg(not(windows))]
        {
            let user = std::env::var("USER").map_err(|_| "compte inconnu".to_string())?;
            let tmp = self.data_dir.join("service.unit");
            std::fs::write(&tmp, self.unit_file(&user)).map_err(|e| e.to_string())?;
            let unit = format!("/etc/systemd/system/{}", self.unit_name());
            let tmp_s = tmp.display().to_string();
            let r = elevated(&[&["install", "-m", "644", &tmp_s, &unit], &["systemctl", "daemon-reload"], &["systemctl", "enable", "--now", &self.unit_name()]]);
            let _ = std::fs::remove_file(tmp);
            r
        }
    }

    /// Arrête et retire le service.
    pub fn uninstall(&self) -> Result<(), String> {
        #[cfg(windows)]
        let r = self.elevated_action(AdminAction::Uninstall);
        #[cfg(not(windows))]
        let r = {
            let unit = format!("/etc/systemd/system/{}", self.unit_name());
            elevated(&[&["systemctl", "disable", "--now", &self.unit_name()], &["rm", "-f", &unit], &["systemctl", "daemon-reload"]])
        };
        clear_status(&self.data_dir);
        r
    }

    /// Redémarre le service (après un changement de réglages, par exemple).
    pub fn restart(&self) -> Result<(), String> {
        #[cfg(windows)]
        {
            self.elevated_action(AdminAction::Restart)
        }
        #[cfg(not(windows))]
        {
            elevated(&[&["systemctl", "restart", &self.unit_name()]])
        }
    }

    /// Arrête le serveur en service sans le retirer : « Démarrer avec l'ordinateur » reste
    /// actif, le service repart au prochain démarrage (ou avec [`Service::start`]).
    pub fn stop(&self) -> Result<(), String> {
        #[cfg(windows)]
        let r = self.elevated_action(AdminAction::Stop);
        #[cfg(not(windows))]
        let r = elevated(&[&["systemctl", "stop", &self.unit_name()]]);
        // Le fichier d'état n'est plus rafraîchi : on l'efface pour que l'interface voie
        // l'arrêt tout de suite, sans attendre qu'il devienne périmé.
        if r.is_ok() {
            clear_status(&self.data_dir);
        }
        r
    }

    /// Démarre le service installé (après [`Service::stop`]).
    pub fn start(&self) -> Result<(), String> {
        #[cfg(windows)]
        {
            self.elevated_action(AdminAction::Start)
        }
        #[cfg(not(windows))]
        {
            elevated(&[&["systemctl", "start", &self.unit_name()]])
        }
    }
}

/// Action sur le service, demandée depuis l'interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Install,
    Restart,
    Uninstall,
    /// Arrêt du serveur, service conservé.
    Stop,
    /// Démarrage du service installé.
    Start,
}

/// Intervalle de relecture de l'état par l'interface.
pub const POLL_EVERY: Duration = Duration::from_secs(5);

/// Côté interface : lit l'état en arrière-plan (toutes les [`POLL_EVERY`]) et exécute les
/// actions sans bloquer la fenêtre (la demande de droits peut attendre la personne).
/// À appeler à chaque image : [`Controller::tick`].
pub struct Controller {
    service: Service,
    state: Option<State>,
    state_rx: Option<std::sync::mpsc::Receiver<State>>,
    action_rx: Option<std::sync::mpsc::Receiver<(Action, Result<(), String>)>>,
    last_poll: Option<std::time::Instant>,
}

impl Controller {
    pub fn new(service: Service) -> Self {
        Self { service, state: None, state_rx: None, action_rx: None, last_poll: None }
    }

    /// Dernier état lu (`None` : pas encore lu).
    pub fn state(&self) -> Option<&State> {
        self.state.as_ref()
    }

    /// Une action est en cours.
    pub fn busy(&self) -> bool {
        self.action_rx.is_some()
    }

    /// Relève l'état et les actions terminées ; relance une lecture si elle date.
    /// Renvoie l'action qui vient de se terminer et son résultat.
    pub fn tick(&mut self) -> Option<(Action, Result<(), String>)> {
        if let Some(s) = self.state_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.state = Some(s);
            self.state_rx = None;
        }
        let done = self.action_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if done.is_some() {
            self.action_rx = None;
            self.last_poll = None; // nouvel état tout de suite
        }
        let due = self.last_poll.is_none_or(|t| t.elapsed() >= POLL_EVERY);
        if due && self.state_rx.is_none() && self.action_rx.is_none() {
            let (tx, rx) = std::sync::mpsc::channel();
            let svc = self.service.clone();
            std::thread::spawn(move || {
                let _ = tx.send(svc.state());
            });
            self.state_rx = Some(rx);
            self.last_poll = Some(std::time::Instant::now());
        }
        done
    }

    /// Lance une action en arrière-plan (ignorée si une autre est en cours).
    pub fn run(&mut self, action: Action) {
        if self.action_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let svc = self.service.clone();
        std::thread::spawn(move || {
            let r = match action {
                Action::Install => svc.install(),
                Action::Restart => svc.restart(),
                Action::Uninstall => svc.uninstall(),
                Action::Stop => svc.stop(),
                Action::Start => svc.start(),
            };
            let _ = tx.send((action, r));
        });
        self.action_rx = Some(rx);
    }

    /// Réglage « Démarrer avec l'ordinateur » : `Some(true)` si le service est installé
    /// (il démarre avec l'ordinateur), `None` tant que l'état n'est pas lu.
    pub fn installed(&self) -> Option<bool> {
        self.state.as_ref().map(|s| !matches!(s, State::NotInstalled))
    }

    /// Activé par défaut : au premier lancement d'un programme installé, le service est
    /// installé **une fois** (la demande de droits du système s'affiche, jamais en silence).
    /// `offered` passe à vrai dès que l'état est connu : on ne redemande jamais, même si la
    /// personne refuse (le réglage reste dans les paramètres). Jamais pendant le
    /// développement (`debug_assertions`). Renvoie `true` quand l'installation part :
    /// l'appelant arrête alors le serveur de sa fenêtre (le service prend le port) et
    /// enregistre `offered`.
    pub fn offer_default(&mut self, offered: &mut bool) -> bool {
        match offer_decision(self.state.as_ref(), *offered, self.busy(), !cfg!(debug_assertions)) {
            Offer::Wait => false,
            Offer::Done => {
                *offered = true;
                false
            }
            Offer::Install => {
                *offered = true;
                self.run(Action::Install);
                true
            }
        }
    }
}

/// Décision de [`Controller::offer_default`].
#[derive(Debug, PartialEq, Eq)]
enum Offer {
    /// État pas encore lu, action en cours, ou version de développement : plus tard.
    Wait,
    /// Déjà proposé, ou déjà installé : rien à faire (on le note).
    Done,
    Install,
}

fn offer_decision(state: Option<&State>, offered: bool, busy: bool, release: bool) -> Offer {
    if offered {
        return Offer::Done;
    }
    if !release || busy {
        return Offer::Wait;
    }
    match state {
        None => Offer::Wait,
        Some(State::NotInstalled) => Offer::Install,
        Some(_) => Offer::Done,
    }
}

/// Linux : exécute des commandes avec les droits d'administration, dans l'ordre, en une
/// seule demande (`pkexec`) ; la première qui échoue arrête la suite.
#[cfg(not(windows))]
fn elevated(commands: &[&[&str]]) -> Result<(), String> {
    {
        let quote = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
        let script = commands.iter().map(|c| c.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" && ");
        match std::process::Command::new("pkexec").args(["sh", "-c", &script]).status() {
            Ok(s) if s.success() => Ok(()),
            Ok(s) => Err(format!("code {}", s.code().unwrap_or(-1))),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elevated_instance_reads_its_action_and_never_a_foreign_program() {
        let svc = Service::new("rusty_share", "Rusty Share", PathBuf::from("ignored.exe"), PathBuf::from(r"C:\data dir"));
        let mut args = vec!["prog.exe".to_string()];
        args.extend(svc.admin_command(AdminAction::Restart));
        let (action, got) = admin_args(&args).expect("instance élevée");
        assert_eq!(action, AdminAction::Restart);
        assert_eq!((got.id.as_str(), got.display.as_str()), ("rusty_share", "Rusty Share"));
        assert_eq!(got.data_dir, PathBuf::from(r"C:\data dir"));
        // Le programme lancé par la tâche est toujours l'exécutable en cours.
        assert_eq!(got.exe, std::env::current_exe().unwrap());
        assert!(admin_args(&["prog".into(), ADMIN_ARG.into(), "format-disk".into(), "a".into(), "b".into(), "c".into()]).is_none());
        assert!(admin_args(&["prog".into(), SERVE_ARG.into()]).is_none());
        // Arrêt et démarrage passent aussi par l'instance élevée.
        for action in [AdminAction::Stop, AdminAction::Start, AdminAction::Install, AdminAction::Uninstall] {
            let mut args = vec!["prog.exe".to_string()];
            args.extend(svc.admin_command(action));
            assert_eq!(admin_args(&args).map(|(a, _)| a), Some(action));
        }
    }

    #[test]
    fn startup_is_offered_once_in_release_builds_only() {
        let not = State::NotInstalled;
        assert_eq!(offer_decision(Some(&not), false, false, true), Offer::Install);
        assert_eq!(offer_decision(Some(&not), true, false, true), Offer::Done, "jamais redemandé");
        assert_eq!(offer_decision(Some(&State::Stopped), false, false, true), Offer::Done, "déjà installé");
        assert_eq!(offer_decision(None, false, false, true), Offer::Wait, "état pas encore lu");
        assert_eq!(offer_decision(Some(&not), false, true, true), Offer::Wait, "action en cours");
        assert_eq!(offer_decision(Some(&not), false, false, false), Offer::Wait, "développement");
    }

    fn svc() -> Service {
        Service::new("rusty_share", "Rusty Share", PathBuf::from("C:/Apps/Rusty Suite/rusty_share.exe"), PathBuf::from("C:/Apps/Rusty Suite/rusty_share-data"))
    }

    #[test]
    fn serve_arguments_are_recognised() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(serve_args(&a(&["x"])), None);
        assert_eq!(serve_args(&a(&["--serve"])), Some(None));
        assert_eq!(serve_args(&a(&["--serve", "--data", "D:/d"])), Some(Some(PathBuf::from("D:/d"))));
        assert_eq!(svc().args(), ["--serve", "--data", "C:/Apps/Rusty Suite/rusty_share-data"]);
    }

    #[test]
    fn task_definition_runs_at_boot_as_system_with_quoted_paths() {
        let x = svc().task_xml();
        assert!(x.contains("<BootTrigger>") && x.contains("<UserId>S-1-5-18</UserId>") && x.contains("<RestartOnFailure>"));
        assert!(x.contains("<Command>C:/Apps/Rusty Suite/rusty_share.exe</Command>"));
        // Chemin avec espace : entre guillemets (échappés en XML).
        assert!(x.contains("--serve --data &quot;C:/Apps/Rusty Suite/rusty_share-data&quot;"), "{x}");
        assert_eq!(svc().task_name(), "Rusty Suite\\rusty_share");
    }

    #[test]
    fn systemd_unit_runs_as_the_user_and_restarts() {
        let u = svc().unit_file("alice");
        assert!(u.contains("User=alice") && u.contains("Restart=on-failure") && u.contains("WantedBy=multi-user.target"));
        assert!(u.contains("ExecStart=\"C:/Apps/Rusty Suite/rusty_share.exe\" \"--serve\""));
        assert_eq!(svc().unit_name(), "rusty-suite-rusty-share.service");
    }

    #[test]
    fn status_file_tells_if_the_service_runs() {
        let dir = std::env::temp_dir().join(format!("rs_service_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(fresh_status(&dir, now()), None);
        write_status(&dir, 100, &["https://srv.local:8443".into()]).unwrap();
        let s = fresh_status(&dir, now()).expect("état récent");
        assert_eq!((s.pid, s.started, s.urls.len()), (std::process::id(), 100, 1));
        // Plus rafraîchi depuis longtemps : le service ne tourne plus.
        assert_eq!(fresh_status(&dir, now() + STALE_AFTER + 5), None);
        clear_status(&dir);
        assert_eq!(fresh_status(&dir, now()), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn controller_reads_the_state_in_the_background() {
        let dir = std::env::temp_dir().join(format!("rs_ctrl_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Programme jamais installé : « non installé » ; avec un fichier d'état récent : en marche.
        let svc = Service::new("rusty_test_jamais_installe", "Test", PathBuf::from("x"), dir.clone());
        let mut c = Controller::new(svc);
        assert!(c.state().is_none() && !c.busy());
        let wait = |c: &mut Controller| {
            for _ in 0..200 {
                c.tick();
                if c.state().is_some() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        };
        wait(&mut c);
        assert_eq!(c.state(), Some(&State::NotInstalled));
        write_status(&dir, 7, &[]).unwrap();
        let mut c2 = Controller::new(Service::new("rusty_test_jamais_installe", "Test", PathBuf::from("x"), dir.clone()));
        wait(&mut c2);
        assert!(matches!(c2.state(), Some(State::Running(s)) if s.started == 7));
        let _ = std::fs::remove_dir_all(dir);
    }
}
