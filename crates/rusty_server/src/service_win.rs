//! Windows : mode service sans programme externe.
//!
//! - La tâche planifiée est créée, lancée, arrêtée et retirée par l'API COM du
//!   Planificateur de tâches (`ITaskService`).
//! - Les droits d'administration sont demandés en relançant **le programme lui-même**
//!   en administrateur (`rusty_core::elevate::run_elevated_and_wait`) : la fenêtre UAC de
//!   Windows s'affiche, puis l'instance élevée fait l'action et se termine (voir
//!   `service::admin_args`).
//!
//! Avant, ces actions passaient par PowerShell (`Start-Process -Verb RunAs`) et
//! `schtasks` : les antivirus voient dans ces lancements un détournement d'outils système.

use windows::core::{BSTR, VARIANT};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::System::TaskScheduler::{ITaskFolder, ITaskService, TaskScheduler, TASK_CREATE_OR_UPDATE, TASK_LOGON_SERVICE_ACCOUNT};

/// Droits de la tâche et du dossier : contrôle total pour les administrateurs et le
/// système, **lecture** pour les utilisateurs connectés. Sans cela, l'interface (sans
/// droits d'administration) ne voit pas la tâche et la croit absente.
const SDDL: &str = "D:(A;;FA;;;BA)(A;;FA;;;SY)(A;;GR;;;AU)";

/// Accès refusé : la tâche existe mais n'est pas lisible avec ce compte.
const E_ACCESSDENIED: i32 = 0x8007_0005u32 as i32;

/// COM initialisé pour ce fil le temps d'une action. Un fil déjà initialisé dans un
/// autre mode (fenêtre : STA) garde le sien, et rien n'est alors à libérer.
struct Com(bool);

impl Com {
    fn init() -> Self {
        // SAFETY : appel sans pointeur ; S_OK et S_FALSE demandent un CoUninitialize.
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Com(hr.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY : équilibre le CoInitializeEx réussi ci-dessus, sur le même fil.
            unsafe { CoUninitialize() };
        }
    }
}

fn text(e: windows::core::Error) -> String {
    format!("{} (0x{:08X})", e.message(), e.code().0 as u32)
}

/// Dossier des tâches de la suite (`\<folder>`), créé si demandé.
fn folder(folder_name: &str, create: bool) -> Result<(Com, ITaskFolder), String> {
    let com = Com::init();
    // SAFETY : objets COM utilisés sur ce fil, pendant que `com` est vivant (rendu avec).
    unsafe {
        let svc: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER).map_err(text)?;
        let none = VARIANT::default();
        svc.Connect(&none, &none, &none, &none).map_err(text)?;
        let path = BSTR::from(format!("\\{folder_name}"));
        match svc.GetFolder(&path) {
            Ok(f) => Ok((com, f)),
            Err(_) if create => {
                let root = svc.GetFolder(&BSTR::from("\\")).map_err(text)?;
                let f = root.CreateFolder(&BSTR::from(folder_name), &VARIANT::from(BSTR::from(SDDL))).map_err(text)?;
                Ok((com, f))
            }
            Err(e) => Err(text(e)),
        }
    }
}

/// La tâche `name` existe-t-elle dans le dossier ? (lecture : sans droits particuliers ;
/// une tâche présente mais illisible pour ce compte compte comme présente)
pub fn exists(folder_name: &str, name: &str) -> bool {
    let Ok((_com, f)) = folder(folder_name, false) else { return false };
    // SAFETY : `f` vit avec `_com`.
    match unsafe { f.GetTask(&BSTR::from(name)) } {
        Ok(_) => true,
        Err(e) => e.code().0 == E_ACCESSDENIED,
    }
}

/// Crée ou remplace la tâche à partir de sa définition XML (compte, déclencheur, relance).
pub fn register(folder_name: &str, name: &str, xml: &str) -> Result<(), String> {
    let (_com, f) = folder(folder_name, true)?;
    let none = VARIANT::default();
    // SAFETY : `f` vit avec `_com` ; compte « service » : celui que donne le XML (système).
    let sddl = VARIANT::from(BSTR::from(SDDL));
    unsafe { f.RegisterTask(&BSTR::from(name), &BSTR::from(xml), TASK_CREATE_OR_UPDATE.0, &none, &none, TASK_LOGON_SERVICE_ACCOUNT, &sddl) }.map(|_| ()).map_err(text)
}

/// Lance la tâche maintenant.
pub fn run(folder_name: &str, name: &str) -> Result<(), String> {
    let (_com, f) = folder(folder_name, false)?;
    // SAFETY : `f` vit avec `_com`.
    unsafe { f.GetTask(&BSTR::from(name)).and_then(|t| t.Run(&VARIANT::default())) }.map(|_| ()).map_err(text)
}

/// Arrête les instances en cours de la tâche (sans erreur si elle ne tourne pas).
pub fn stop(folder_name: &str, name: &str) -> Result<(), String> {
    let (_com, f) = folder(folder_name, false)?;
    // SAFETY : `f` vit avec `_com`.
    unsafe { f.GetTask(&BSTR::from(name)).and_then(|t| t.Stop(0)) }.map_err(text)
}

/// Retire la tâche.
pub fn delete(folder_name: &str, name: &str) -> Result<(), String> {
    let (_com, f) = folder(folder_name, false)?;
    // SAFETY : `f` vit avec `_com`.
    unsafe { f.DeleteTask(&BSTR::from(name), 0) }.map_err(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lecture seule : une tâche inexistante n'est pas trouvée, sans erreur ni droits.
    #[test]
    fn missing_task_is_not_found() {
        assert!(!exists("Rusty Suite", "rusty_test_absent_task"));
    }
}
