//! Windows : mode service sans programme externe.
//!
//! - La tâche planifiée est créée, lancée, arrêtée et retirée par l'API COM du
//!   Planificateur de tâches (`ITaskService`).
//! - Les droits d'administration sont demandés en relançant **le programme lui-même**
//!   par « Exécuter en tant qu'administrateur » (`ShellExecuteExW`, verbe `runas`) : la
//!   fenêtre UAC de Windows s'affiche, puis l'instance élevée fait l'action et se termine
//!   (voir `service::admin_args`).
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

/// Argument de ligne de commande Windows : guillemets et barres obliques inverses selon
/// les règles de `CommandLineToArgvW` (chemins avec espaces ou guillemets).
pub fn quote_arg(a: &str) -> String {
    if !a.is_empty() && !a.contains([' ', '\t', '"']) {
        return a.to_string();
    }
    let mut s = String::from("\"");
    let mut backslashes = 0;
    for c in a.chars() {
        match c {
            '\\' => backslashes += 1,
            '"' => {
                s.push_str(&"\\".repeat(backslashes * 2 + 1));
                s.push('"');
                backslashes = 0;
            }
            _ => {
                s.push_str(&"\\".repeat(backslashes));
                s.push(c);
                backslashes = 0;
            }
        }
    }
    s.push_str(&"\\".repeat(backslashes * 2));
    s.push('"');
    s
}

/// Relance le programme avec les droits d'administration (fenêtre UAC) et `args`, puis
/// attend la fin : `Ok` si l'instance élevée a réussi, sinon son code de sortie.
pub fn elevate_self(args: &[String]) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_CANCELLED};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
    use windows_sys::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, SW_HIDE};

    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain(Some(0)).collect::<Vec<u16>>();
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let file = wide(exe.as_os_str());
    let params = wide(std::ffi::OsStr::new(&args.iter().map(|a| quote_arg(a)).collect::<Vec<_>>().join(" ")));
    let verb = wide(std::ffi::OsStr::new("runas"));
    // SAFETY : structure C remplie à zéro puis complétée ; les chaînes vivent jusqu'au
    // retour de ShellExecuteExW ; la poignée du processus est fermée ici.
    unsafe {
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = SW_HIDE;
        // Fenêtre du programme au premier plan : la demande UAC s'affiche devant elle.
        // Sans fenêtre à nous, Windows la met en attente dans la barre des tâches.
        let fg = GetForegroundWindow();
        let mut owner = 0u32;
        if !fg.is_null() && GetWindowThreadProcessId(fg, &mut owner) != 0 && owner == std::process::id() {
            info.hwnd = fg;
        }
        if ShellExecuteExW(&mut info) == 0 {
            return Err(if GetLastError() == ERROR_CANCELLED { "cancelled".into() } else { format!("ShellExecuteEx {}", GetLastError()) });
        }
        if info.hProcess.is_null() {
            return Err("no process".into());
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 1u32;
        GetExitCodeProcess(info.hProcess, &mut code);
        CloseHandle(info.hProcess);
        if code == 0 {
            Ok(())
        } else {
            Err(format!("code {code}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_survive_spaces_quotes_and_backslashes() {
        assert_eq!(quote_arg("simple"), "simple");
        assert_eq!(quote_arg(r"C:\Program Files\x"), r#""C:\Program Files\x""#);
        assert_eq!(quote_arg(r"C:\dir with space\"), r#""C:\dir with space\\""#);
        assert_eq!(quote_arg(r#"a"b"#), r#""a\"b""#);
        assert_eq!(quote_arg(""), r#""""#);
    }

    /// Lecture seule : une tâche inexistante n'est pas trouvée, sans erreur ni droits.
    #[test]
    fn missing_task_is_not_found() {
        assert!(!exists("Rusty Suite", "rusty_test_absent_task"));
    }
}
