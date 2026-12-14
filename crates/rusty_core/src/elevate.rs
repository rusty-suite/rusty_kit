//! Droits d'administration, sans programme intermédiaire : test du jeton du processus et
//! relance du programme par « Exécuter en tant qu'administrateur » (Windows), `pkexec`
//! (Linux). La fenêtre du système (UAC, mot de passe) le demande toujours, jamais en
//! silence.
//!
//! Windows : rien ne passe par PowerShell, `net session` ou un autre outil du système,
//! lancements que les antivirus prennent pour un détournement d'outils (alertes LOLBin).

/// Raison renvoyée quand la personne refuse la demande de droits.
pub const CANCELLED: &str = "cancelled";

/// Le programme a-t-il déjà les droits d'administration (Windows : jeton élevé ;
/// Linux : root) ?
pub fn is_elevated() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
        // SAFETY : jeton du processus ouvert en lecture puis fermé ; tampon de la taille
        // exacte de TOKEN_ELEVATION.
        unsafe {
            let mut token = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let mut info = TOKEN_ELEVATION { TokenIsElevated: 0 };
            let mut len = 0u32;
            let ok = GetTokenInformation(token, TokenElevation, (&mut info as *mut TOKEN_ELEVATION).cast(), std::mem::size_of::<TOKEN_ELEVATION>() as u32, &mut len) != 0;
            CloseHandle(token);
            ok && info.TokenIsElevated != 0
        }
    }
    #[cfg(not(windows))]
    {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| s.lines().find(|l| l.starts_with("Uid:")).map(str::to_owned))
            .and_then(|l| l.split_whitespace().nth(2).map(|euid| euid == "0"))
            .unwrap_or(false)
    }
}

/// Relance le programme avec les droits d'administration et `args`, sans attendre :
/// `Ok` veut dire que la nouvelle instance est lancée (l'actuelle peut se fermer) ;
/// [`CANCELLED`] si la demande est refusée.
pub fn relaunch_elevated(args: &[String]) -> Result<(), String> {
    #[cfg(windows)]
    {
        shell_runas(args, false)
    }
    #[cfg(not(windows))]
    {
        // pkexec ne transmet pas l'environnement graphique : on passe l'affichage.
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut cmd = std::process::Command::new("pkexec");
        cmd.arg("env");
        for var in ["DISPLAY", "XAUTHORITY", "WAYLAND_DISPLAY", "XDG_RUNTIME_DIR"] {
            if let Ok(v) = std::env::var(var) {
                cmd.arg(format!("{var}={v}"));
            }
        }
        cmd.arg(exe).args(args).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
}

/// Windows : relance le programme en administrateur avec `args` et attend la fin de
/// cette instance (action ponctuelle : tâche planifiée, règle de pare-feu…). `Ok` si
/// elle a réussi (code 0), [`CANCELLED`] si la demande est refusée.
#[cfg(windows)]
pub fn run_elevated_and_wait(args: &[String]) -> Result<(), String> {
    shell_runas(args, true)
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

#[cfg(windows)]
/// « Exécuter en tant qu'administrateur » du programme en cours avec `args` ; si `wait`,
/// attend la fin de l'instance élevée et renvoie son résultat (code de sortie 0 = réussi).
fn shell_runas(args: &[String], wait: bool) -> Result<(), String> {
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
        info.fMask = if wait { SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC } else { SEE_MASK_NOASYNC };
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
            return Err(if GetLastError() == ERROR_CANCELLED { CANCELLED.into() } else { format!("ShellExecuteEx {}", GetLastError()) });
        }
        if !wait {
            return Ok(());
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

    /// Les tests ne tournent pas en administrateur (ni root) : la lecture répond « non »
    /// sans erreur.
    #[test]
    fn elevation_is_read_without_launching_anything() {
        let _ = is_elevated();
    }
}
