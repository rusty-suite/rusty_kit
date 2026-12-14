//! Processus en cours : savoir si un programme tourne et lui demander poliment de se
//! fermer, avec les API natives du système.
//!
//! Pourquoi pas `tasklist` / `taskkill` : lancer ces outils depuis une application fait
//! réagir les antivirus (comportement typique des logiciels malveillants). Sous Windows on
//! passe donc par un instantané Toolhelp32 et par `WM_CLOSE` envoyé aux fenêtres du
//! programme ; sous Linux par `/proc`.

/// Identifiants des processus dont l'exécutable s'appelle `name` (casse ignorée, avec ou
/// sans `.exe` sous Windows). Liste vide si rien ne tourne ou en cas d'erreur.
pub fn pids(name: &str) -> Vec<u32> {
    sys::pids(name)
}

/// Vrai si au moins un processus nommé `name` est en cours d'exécution.
pub fn is_running(name: &str) -> bool {
    !pids(name).is_empty()
}

/// Demande poliment aux processus nommés `name` de se fermer, comme un clic sur la croix :
/// rien n'est tué de force, le programme peut encore proposer d'enregistrer. Renvoie le
/// nombre de fenêtres (Windows) ou de processus (Linux, `SIGTERM`) prévenus.
pub fn request_close(name: &str) -> usize {
    sys::request_close(&pids(name))
}

/// Compare un nom d'exécutable à celui cherché : casse ignorée, `.exe` facultatif des deux
/// côtés (« OUTLOOK », « outlook.exe » et « OUTLOOK.EXE » désignent le même programme).
pub fn same_name(exe: &str, wanted: &str) -> bool {
    fn base(s: &str) -> &str {
        let s = s.rsplit(['\\', '/']).next().unwrap_or(s);
        match s.len().checked_sub(4) {
            Some(i) if s.is_char_boundary(i) && s[i..].eq_ignore_ascii_case(".exe") => &s[..i],
            _ => s,
        }
    }
    !wanted.is_empty() && base(exe).eq_ignore_ascii_case(base(wanted))
}

#[cfg(windows)]
mod sys {
    use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HWND, INVALID_HANDLE_VALUE, LPARAM, TRUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindow, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, GW_OWNER, WM_CLOSE,
    };

    pub fn pids(name: &str) -> Vec<u32> {
        let mut out = Vec::new();
        // SAFETY : instantané fermé avant de sortir ; la structure est initialisée avec sa
        // taille comme l'exige Process32FirstW.
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE {
                return out;
            }
            let mut e: PROCESSENTRY32W = std::mem::zeroed();
            e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut ok = Process32FirstW(snap, &mut e);
            while ok != 0 {
                let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
                if super::same_name(&String::from_utf16_lossy(&e.szExeFile[..len]), name) {
                    out.push(e.th32ProcessID);
                }
                ok = Process32NextW(snap, &mut e);
            }
            CloseHandle(snap);
        }
        out
    }

    struct Search<'a> {
        pids: &'a [u32],
        sent: usize,
    }

    /// Fenêtres principales (visibles, sans propriétaire) des processus visés : ce sont
    /// celles qui réagissent à la croix ; les fenêtres outils cachées sont laissées.
    unsafe extern "system" fn on_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let search = &mut *(lparam as *mut Search);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if search.pids.contains(&pid) && IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER).is_null() {
            if PostMessageW(hwnd, WM_CLOSE, 0, 0) != 0 {
                search.sent += 1;
            }
        }
        TRUE
    }

    pub fn request_close(pids: &[u32]) -> usize {
        if pids.is_empty() {
            return 0;
        }
        let mut search = Search { pids, sent: 0 };
        // SAFETY : `search` vit plus longtemps qu'EnumWindows, qui est synchrone.
        unsafe { EnumWindows(Some(on_window), &mut search as *mut Search as LPARAM) };
        search.sent
    }
}

#[cfg(not(windows))]
mod sys {
    pub fn pids(name: &str) -> Vec<u32> {
        let Ok(dir) = std::fs::read_dir("/proc") else { return Vec::new() };
        dir.flatten()
            .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
            .filter(|pid| {
                // `comm` est tronqué à 15 caractères : on compare aussi le lien `exe`.
                let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
                let exe = std::fs::read_link(format!("/proc/{pid}/exe")).ok();
                super::same_name(comm.trim(), name)
                    || exe.and_then(|p| p.file_name().map(|f| super::same_name(&f.to_string_lossy(), name))).unwrap_or(false)
            })
            .collect()
    }

    pub fn request_close(pids: &[u32]) -> usize {
        // `kill` est une commande du système de base sous Linux, pas un LOLBin Windows ;
        // l'appel système direct demanderait une dépendance (libc) pour un seul signal.
        pids.iter()
            .filter(|pid| std::process::Command::new("kill").args(["-TERM", &pid.to_string()]).status().is_ok_and(|s| s.success()))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_compare_without_case_and_extension() {
        assert!(same_name("OUTLOOK.EXE", "outlook.exe"));
        assert!(same_name("outlook.exe", "OUTLOOK"));
        assert!(same_name("C:\\Program Files\\x\\OUTLOOK.EXE", "Outlook"));
        assert!(!same_name("NOTOUTLOOK.EXE", "OUTLOOK.EXE"));
        assert!(!same_name("outlook.exe", ""));
        assert!(!same_name("é", "x.exe"));
    }

    #[test]
    fn finds_the_current_process() {
        let exe = std::env::current_exe().unwrap();
        let name = exe.file_name().unwrap().to_string_lossy().to_string();
        assert!(pids(&name).contains(&std::process::id()), "{name}");
        assert!(is_running(&name));
        assert!(!is_running("rusty-no-such-program-0123456789.exe"));
        assert_eq!(request_close("rusty-no-such-program-0123456789.exe"), 0);
    }
}
