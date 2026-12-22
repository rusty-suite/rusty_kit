//! Intégration à l'explorateur de fichiers (charte, 06) : entrées du clic droit, type de
//! fichier « ouvrir avec », programme par défaut.
//!
//! Windows : tout est écrit dans `HKEY_CURRENT_USER` (aucun droit administrateur, rien
//! pour les autres comptes). Windows 10/11 ne laisse aucun programme se déclarer lui-même
//! programme par défaut : l'application s'inscrit comme candidate, puis la page
//! « Applications par défaut » des Paramètres s'ouvre sur elle pour que l'utilisateur
//! confirme d'un clic.
//!
//! Linux : fichier `.desktop` (menu « Ouvrir avec »), `xdg-mime` pour le programme par
//! défaut, menu de service Dolphin (KDE) et script Nautilus (GNOME) pour le clic droit.
//!
//! Fichiers propres à un programme (`DocumentType`, ex. `.rmock`) : une icône de document
//! distincte de celle de l'exe (feuille à coin plié, voir `tools/icon_render --document`).
//! Windows : un ProgID par extension dont l'icône est une ressource de l'exe (`exe,-N`) ;
//! l'extension est revendiquée si personne d'autre ne l'a. Linux : type MIME déclaré dans
//! `~/.local/share/mime` avec son icône dans le thème `hicolor` de l'utilisateur.
//!
//! Plusieurs fichiers sélectionnés : l'explorateur lance une fois le programme par
//! fichier ; l'instance unique (`instance`) regroupe ces lancements dans la fenêtre déjà
//! ouverte.

use std::io;
use std::path::Path;

/// Préfixe des identifiants (ProgID Windows, fichiers `.desktop`) de la suite.
pub const VENDOR: &str = "RustySuite";

/// Entrée du clic droit : `<exe> <args…> <fichier>`.
#[derive(Debug, Clone, PartialEq)]
pub struct Verb {
    /// Identifiant stable (« RustySeal », « RustyPdfConvert ») : nom de la clé de registre.
    pub key: String,
    /// Texte affiché, dans la langue de l'utilisateur.
    pub label: String,
    /// Arguments placés avant le fichier (« --sign »).
    pub args: Vec<String>,
    /// Extensions concernées (« .pdf ») ; vide = tous les fichiers.
    pub extensions: Vec<String>,
    /// Types MIME équivalents pour Linux ; vide = tous les fichiers.
    pub mime_types: Vec<String>,
}

/// Fichier propre à une application, avec sa propre icône de document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentType {
    /// Extension (« .rmock »).
    pub extension: String,
    /// Type MIME (Linux) : « application/x-rusty-mockup ».
    pub mime_type: String,
    /// Description du type (« Maquette Rusty Mockup »).
    pub description: String,
    /// Windows : numéro de la ressource icône dans l'exe (ajoutée par `build.rs`).
    pub icon_resource: u16,
    /// Linux : icône PNG 256 × 256 du document.
    pub icon_png: &'static [u8],
}

impl DocumentType {
    /// Nom d'icône freedesktop du type MIME (« application-x-rusty-mockup »).
    pub fn icon_name(&self) -> String {
        self.mime_type.replace('/', "-")
    }
}

/// Type de fichier qu'une application sait ouvrir (« Ouvrir avec », programme par défaut).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FileType {
    /// Identifiant de l'application (« rusty_pdf »).
    pub app_id: String,
    /// Nom affiché (« Rusty PDF »).
    pub app_name: String,
    /// Description du type (« Document PDF »).
    pub description: String,
    pub extensions: Vec<String>,
    pub mime_types: Vec<String>,
    /// Fichiers propres à l'application (icône de document) ; vide si elle n'en a pas.
    pub documents: Vec<DocumentType>,
}

/// Issue d'une demande « programme par défaut ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultRequest {
    /// L'association est faite (Linux).
    Done,
    /// La page des Paramètres est ouverte : l'utilisateur confirme (Windows).
    SettingsOpened,
}

impl FileType {
    /// ProgID Windows : « RustySuite.rusty_pdf ».
    pub fn prog_id(&self) -> String {
        format!("{VENDOR}.{}", self.app_id)
    }

    /// ProgID choisi par Windows qui désigne cette application : le sien, ou
    /// `Applications\<app>.exe` quand elle a été choisie par « Ouvrir avec ».
    pub fn is_own_prog_id(&self, prog_id: &str) -> bool {
        prog_id.eq_ignore_ascii_case(&self.prog_id()) || prog_id.eq_ignore_ascii_case(&format!(r"Applications\{}.exe", self.app_id))
    }

    /// ProgID Windows d'un fichier propre : « RustySuite.rusty_mockup.rmock ».
    pub fn document_prog_id(&self, doc: &DocumentType) -> String {
        format!("{}.{}", self.prog_id(), doc.extension.trim_start_matches('.').to_lowercase())
    }

    /// Déclaration des types MIME propres (Linux, `shared-mime-info`).
    pub fn mime_package(&self) -> String {
        let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
        let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">\n");
        for d in &self.documents {
            x.push_str(&format!(
                "  <mime-type type=\"{}\">\n    <comment>{}</comment>\n    <icon name=\"{}\"/>\n    <glob pattern=\"*{}\"/>\n  </mime-type>\n",
                esc(&d.mime_type),
                esc(&d.description),
                esc(&d.icon_name()),
                esc(&d.extension.to_lowercase())
            ));
        }
        x.push_str("</mime-info>\n");
        x
    }

    /// Nom du fichier de déclaration MIME Linux : « rustysuite-rusty_mockup.xml ».
    pub fn mime_file(&self) -> String {
        format!("{}-{}.xml", VENDOR.to_lowercase(), self.app_id)
    }

    /// Nom du fichier `.desktop` Linux : « rustysuite-rusty_pdf.desktop ».
    pub fn desktop_file(&self) -> String {
        format!("{}-{}.desktop", VENDOR.to_lowercase(), self.app_id)
    }
}

/// Ligne de commande Windows : chemin de l'exe entre guillemets, arguments, puis `"%1"`.
pub fn command_line(exe: &Path, args: &[String]) -> String {
    let mut parts = vec![format!("\"{}\"", exe.display())];
    parts.extend(args.iter().map(|a| if a.contains(' ') { format!("\"{a}\"") } else { a.clone() }));
    parts.push("\"%1\"".into());
    parts.join(" ")
}

/// Extension normalisée : minuscules, point initial (clés du registre Windows).
#[cfg(windows)]
fn norm_ext(ext: &str) -> String {
    let e = ext.trim().to_lowercase();
    if e.starts_with('.') { e } else { format!(".{e}") }
}

/// Guillemets pour la ligne `Exec=` d'un fichier `.desktop` (spécification freedesktop).
fn desktop_quote(s: &str) -> String {
    if s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./=:".contains(c)) {
        s.to_string()
    } else {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('`', "\\`").replace('$', "\\$"))
    }
}

/// Fichier `.desktop` d'application (Linux) : « Ouvrir avec » pour ses types MIME.
pub fn desktop_entry(ft: &FileType, exe: &Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec={} %F\nMimeType={};\nTerminal=false\nCategories=Utility;\n",
        ft.app_name,
        ft.description,
        desktop_quote(&exe.display().to_string()),
        ft.mime_types.join(";")
    )
}

/// Menu de service Dolphin (KDE) pour une entrée du clic droit.
pub fn kde_service_menu(verb: &Verb, exe: &Path) -> String {
    let mimes = if verb.mime_types.is_empty() { "all/allfiles".to_string() } else { verb.mime_types.join(";") };
    let args: Vec<String> = verb.args.iter().map(|a| desktop_quote(a)).collect();
    format!(
        "[Desktop Entry]\nType=Service\nMimeType={mimes};\nActions={key};\nX-KDE-ServiceTypes=KonqPopupMenu/Plugin\n\n[Desktop Action {key}]\nName={label}\nExec={exe} {args} %F\n",
        key = verb.key,
        label = verb.label,
        exe = desktop_quote(&exe.display().to_string()),
        args = args.join(" ")
    )
}

/// Script Nautilus (GNOME) : reçoit les fichiers sélectionnés en arguments.
pub fn nautilus_script(verb: &Verb, exe: &Path) -> String {
    let q = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    let args: Vec<String> = verb.args.iter().map(|a| q(a)).collect();
    format!("#!/bin/sh\n# Rusty Suite : {}\nexec {} {} \"$@\"\n", verb.label, q(&exe.display().to_string()), args.join(" "))
}

// ─── Windows ──────────────────────────────────────────────────────────────────

#[cfg(windows)]
mod imp {
    use super::*;
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    /// Racine des classes de l'utilisateur. Les tests passent une autre racine pour ne
    /// jamais toucher à la vraie configuration de l'explorateur.
    pub const CLASSES: &str = r"Software\Classes";

    fn hkcu() -> RegKey {
        RegKey::predef(HKEY_CURRENT_USER)
    }

    /// Clés `…\shell\<key>` de l'entrée : une par extension, ou `*` pour tous les fichiers.
    pub fn verb_keys(classes: &str, verb: &Verb) -> Vec<String> {
        if verb.extensions.is_empty() {
            vec![format!(r"{classes}\*\shell\{}", verb.key)]
        } else {
            verb.extensions.iter().map(|e| format!(r"{classes}\SystemFileAssociations\{}\shell\{}", norm_ext(e), verb.key)).collect()
        }
    }

    pub fn register_verb(classes: &str, verb: &Verb, exe: &Path) -> io::Result<()> {
        let cmd = command_line(exe, &verb.args);
        for path in verb_keys(classes, verb) {
            let (key, _) = hkcu().create_subkey(&path)?;
            key.set_value("", &verb.label)?;
            key.set_value("Icon", &exe.display().to_string())?;
            // « Player » : l'entrée reste visible au-delà de 15 fichiers sélectionnés.
            key.set_value("MultiSelectModel", &"Player")?;
            let (c, _) = key.create_subkey("command")?;
            c.set_value("", &cmd)?;
        }
        notify();
        Ok(())
    }

    pub fn unregister_verb(classes: &str, verb: &Verb) -> io::Result<()> {
        for path in verb_keys(classes, verb) {
            match hkcu().delete_subkey_all(&path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        notify();
        Ok(())
    }

    pub fn verb_registered(classes: &str, verb: &Verb) -> bool {
        verb_keys(classes, verb).iter().all(|p| hkcu().open_subkey(format!(r"{p}\command")).is_ok())
    }

    pub fn register_file_type(classes: &str, software: &str, ft: &FileType, exe: &Path) -> io::Result<()> {
        let exe_s = exe.display().to_string();
        let prog = ft.prog_id();
        let (p, _) = hkcu().create_subkey(format!(r"{classes}\{prog}"))?;
        p.set_value("", &ft.description)?;
        p.set_value("FriendlyTypeName", &ft.description)?;
        let (icon, _) = p.create_subkey("DefaultIcon")?;
        icon.set_value("", &format!("{exe_s},0"))?;
        let (open, _) = p.create_subkey(r"shell\open\command")?;
        open.set_value("", &command_line(exe, &[]))?;
        for ext in &ft.extensions {
            let (k, _) = hkcu().create_subkey(format!(r"{classes}\{}\OpenWithProgids", norm_ext(ext)))?;
            k.set_value(&prog, &"")?;
        }
        // Fichiers propres : un ProgID chacun, icône de document tirée des ressources de
        // l'exe. Une extension que personne n'a revendiquée l'est par l'application (son
        // icône s'affiche alors même sans choix de programme par défaut).
        for d in &ft.documents {
            let dp = ft.document_prog_id(d);
            let (k, _) = hkcu().create_subkey(format!(r"{classes}\{dp}"))?;
            k.set_value("", &d.description)?;
            k.set_value("FriendlyTypeName", &d.description)?;
            let (icon, _) = k.create_subkey("DefaultIcon")?;
            icon.set_value("", &format!("{exe_s},-{}", d.icon_resource))?;
            let (open, _) = k.create_subkey(r"shell\open\command")?;
            open.set_value("", &command_line(exe, &[]))?;
            let (e, _) = hkcu().create_subkey(format!(r"{classes}\{}", norm_ext(&d.extension)))?;
            let (owp, _) = e.create_subkey("OpenWithProgids")?;
            owp.set_value(&dp, &"")?;
            let current: String = e.get_value("").unwrap_or_default();
            if current.is_empty() || current.starts_with(&format!("{VENDOR}.")) {
                e.set_value("", &dp)?;
            }
        }
        // Capacités : l'application apparaît dans « Applications par défaut ».
        let caps_path = format!(r"{software}\{VENDOR}\{}\Capabilities", ft.app_id);
        let (caps, _) = hkcu().create_subkey(&caps_path)?;
        caps.set_value("ApplicationName", &ft.app_name)?;
        caps.set_value("ApplicationDescription", &ft.description)?;
        let (assoc, _) = caps.create_subkey("FileAssociations")?;
        for ext in &ft.extensions {
            // Fichier propre : son ProgID (et son icône) ; sinon le ProgID de l'application.
            let p = ft.documents.iter().find(|d| norm_ext(&d.extension) == norm_ext(ext)).map(|d| ft.document_prog_id(d)).unwrap_or_else(|| prog.clone());
            assoc.set_value(norm_ext(ext), &p)?;
        }
        let (reg, _) = hkcu().create_subkey(format!(r"{software}\RegisteredApplications"))?;
        reg.set_value(&ft.app_name, &caps_path)?;
        notify();
        Ok(())
    }

    pub fn unregister_file_type(classes: &str, software: &str, ft: &FileType) -> io::Result<()> {
        let prog = ft.prog_id();
        let _ = hkcu().delete_subkey_all(format!(r"{classes}\{prog}"));
        for ext in &ft.extensions {
            if let Ok(k) = hkcu().open_subkey_with_flags(format!(r"{classes}\{}\OpenWithProgids", norm_ext(ext)), winreg::enums::KEY_SET_VALUE) {
                let _ = k.delete_value(&prog);
            }
        }
        for d in &ft.documents {
            let dp = ft.document_prog_id(d);
            let _ = hkcu().delete_subkey_all(format!(r"{classes}\{dp}"));
            let ext_key = format!(r"{classes}\{}", norm_ext(&d.extension));
            if let Ok(k) = hkcu().open_subkey_with_flags(format!(r"{ext_key}\OpenWithProgids"), winreg::enums::KEY_SET_VALUE) {
                let _ = k.delete_value(&dp);
            }
            // Revendication retirée seulement si elle est encore la sienne.
            if let Ok(k) = hkcu().open_subkey_with_flags(&ext_key, winreg::enums::KEY_SET_VALUE | winreg::enums::KEY_QUERY_VALUE) {
                if k.get_value::<String, _>("").is_ok_and(|v| v == dp) {
                    let _ = k.delete_value("");
                }
            }
        }
        let _ = hkcu().delete_subkey_all(format!(r"{software}\{VENDOR}\{}", ft.app_id));
        if let Ok(k) = hkcu().open_subkey_with_flags(format!(r"{software}\RegisteredApplications"), winreg::enums::KEY_SET_VALUE) {
            let _ = k.delete_value(&ft.app_name);
        }
        notify();
        Ok(())
    }

    pub fn file_type_registered(classes: &str, ft: &FileType) -> bool {
        hkcu().open_subkey(format!(r"{classes}\{}\shell\open\command", ft.prog_id())).is_ok()
    }

    /// Programme choisi par l'utilisateur pour l'extension. Windows 11 récent écrit le
    /// choix dans `UserChoiceLatest\ProgId` (l'ancienne clé `UserChoice` peut alors être
    /// périmée) : elle est lue d'abord, puis `UserChoice`.
    pub fn user_choice(ext: &str) -> Option<String> {
        let base = format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{}", norm_ext(ext));
        let read = |sub: &str| hkcu().open_subkey(format!(r"{base}\{sub}")).ok()?.get_value::<String, _>("ProgId").ok().filter(|p| !p.is_empty());
        read(r"UserChoiceLatest\ProgId").or_else(|| read("UserChoiceLatest")).or_else(|| read("UserChoice"))
    }

    /// Ouvre « Applications par défaut » sur la page de l'application, sinon la page
    /// générale. `ShellExecuteW` (comme un lien) et non `explorer.exe <uri>` : l'explorateur
    /// ouvre son dossier par défaut quand il ne reconnaît pas l'adresse.
    pub fn open_default_settings(ft: &FileType) -> io::Result<()> {
        let app_page = format!("ms-settings:defaultapps?registeredAppUser={}", ft.app_name.replace(' ', "%20"));
        if shell_open(&app_page) || shell_open("ms-settings:defaultapps") {
            Ok(())
        } else {
            Err(io::Error::other("ms-settings:defaultapps"))
        }
    }

    /// Ouvre une adresse avec le programme que Windows lui associe ; true si accepté.
    fn shell_open(target: &str) -> bool {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
        let (op, file) = (wide("open"), wide(target));
        // SAFETY : chaînes larges terminées par NUL, vivantes pendant l'appel ; pas de fenêtre parente.
        let r = unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
        // Valeur > 32 : succès (convention de ShellExecute).
        r as isize > 32
    }

    /// Prévient l'explorateur que les associations ont changé (icônes, menus).
    fn notify() {
        use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
        // SAFETY : appel sans pointeur (les deux éléments sont nuls pour cet événement).
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };
    }
}

// ─── Linux ────────────────────────────────────────────────────────────────────

#[cfg(not(windows))]
mod imp {
    use super::*;
    use std::path::PathBuf;

    fn data_home() -> PathBuf {
        dirs::data_dir().unwrap_or_else(|| PathBuf::from(".local/share"))
    }

    fn kde_file(verb: &Verb) -> PathBuf {
        data_home().join("kio/servicemenus").join(format!("{}-{}.desktop", VENDOR.to_lowercase(), verb.key.to_lowercase()))
    }

    fn nautilus_file(verb: &Verb) -> PathBuf {
        data_home().join("nautilus/scripts").join(&verb.label)
    }

    fn write_exec(path: &Path, text: &str) -> io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, text)?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
    }

    pub fn register_verb(verb: &Verb, exe: &Path) -> io::Result<()> {
        write_exec(&kde_file(verb), &kde_service_menu(verb, exe))?;
        write_exec(&nautilus_file(verb), &nautilus_script(verb, exe))
    }

    pub fn unregister_verb(verb: &Verb) -> io::Result<()> {
        let _ = std::fs::remove_file(kde_file(verb));
        // Le script Nautilus porte le libellé : on retire tout script de la suite pour cette clé.
        let dir = data_home().join("nautilus/scripts");
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for e in entries.flatten() {
                if std::fs::read_to_string(e.path()).is_ok_and(|t| t.starts_with("#!/bin/sh\n# Rusty Suite : ") && t.contains(&verb.args.join(" "))) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        Ok(())
    }

    pub fn verb_registered(verb: &Verb) -> bool {
        kde_file(verb).is_file()
    }

    fn applications() -> PathBuf {
        data_home().join("applications")
    }

    fn mime_dir() -> PathBuf {
        data_home().join("mime")
    }

    fn icon_file(d: &DocumentType) -> PathBuf {
        data_home().join("icons/hicolor/256x256/mimetypes").join(format!("{}.png", d.icon_name()))
    }

    pub fn register_file_type(ft: &FileType, exe: &Path) -> io::Result<()> {
        let dir = applications();
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join(ft.desktop_file()), desktop_entry(ft, exe))?;
        let _ = std::process::Command::new("update-desktop-database").arg(&dir).status();
        if !ft.documents.is_empty() {
            // Types MIME propres et leurs icônes de document.
            let packages = mime_dir().join("packages");
            std::fs::create_dir_all(&packages)?;
            std::fs::write(packages.join(ft.mime_file()), ft.mime_package())?;
            for d in &ft.documents {
                let icon = icon_file(d);
                if let Some(p) = icon.parent() {
                    std::fs::create_dir_all(p)?;
                }
                std::fs::write(icon, d.icon_png)?;
            }
            let _ = std::process::Command::new("update-mime-database").arg(mime_dir()).status();
        }
        Ok(())
    }

    pub fn unregister_file_type(ft: &FileType) -> io::Result<()> {
        let _ = std::fs::remove_file(applications().join(ft.desktop_file()));
        let _ = std::process::Command::new("update-desktop-database").arg(applications()).status();
        if !ft.documents.is_empty() {
            let _ = std::fs::remove_file(mime_dir().join("packages").join(ft.mime_file()));
            for d in &ft.documents {
                let _ = std::fs::remove_file(icon_file(d));
            }
            let _ = std::process::Command::new("update-mime-database").arg(mime_dir()).status();
        }
        Ok(())
    }

    pub fn file_type_registered(ft: &FileType) -> bool {
        applications().join(ft.desktop_file()).is_file()
    }

    pub fn is_default(ft: &FileType) -> bool {
        ft.mime_types.first().is_some_and(|m| {
            std::process::Command::new("xdg-mime")
                .args(["query", "default", m])
                .output()
                .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == ft.desktop_file())
        })
    }

    pub fn make_default(ft: &FileType) -> io::Result<()> {
        for m in &ft.mime_types {
            let ok = std::process::Command::new("xdg-mime").args(["default", &ft.desktop_file(), m]).status()?.success();
            if !ok {
                return Err(io::Error::other("xdg-mime default"));
            }
        }
        Ok(())
    }
}

// ─── API ──────────────────────────────────────────────────────────────────────

impl Verb {
    /// Ajoute l'entrée au clic droit de l'explorateur.
    pub fn register(&self, exe: &Path) -> io::Result<()> {
        #[cfg(windows)]
        return imp::register_verb(imp::CLASSES, self, exe);
        #[cfg(not(windows))]
        return imp::register_verb(self, exe);
    }

    pub fn unregister(&self) -> io::Result<()> {
        #[cfg(windows)]
        return imp::unregister_verb(imp::CLASSES, self);
        #[cfg(not(windows))]
        return imp::unregister_verb(self);
    }

    pub fn is_registered(&self) -> bool {
        #[cfg(windows)]
        return imp::verb_registered(imp::CLASSES, self);
        #[cfg(not(windows))]
        return imp::verb_registered(self);
    }
}

impl FileType {
    /// Inscrit l'application pour ces fichiers (« Ouvrir avec », candidate par défaut).
    pub fn register(&self, exe: &Path) -> io::Result<()> {
        #[cfg(windows)]
        return imp::register_file_type(imp::CLASSES, "Software", self, exe);
        #[cfg(not(windows))]
        return imp::register_file_type(self, exe);
    }

    pub fn unregister(&self) -> io::Result<()> {
        #[cfg(windows)]
        return imp::unregister_file_type(imp::CLASSES, "Software", self);
        #[cfg(not(windows))]
        return imp::unregister_file_type(self);
    }

    pub fn is_registered(&self) -> bool {
        #[cfg(windows)]
        return imp::file_type_registered(imp::CLASSES, self);
        #[cfg(not(windows))]
        return imp::file_type_registered(self);
    }

    /// true si l'application est le programme par défaut de la première extension.
    pub fn is_default(&self) -> bool {
        #[cfg(windows)]
        return self.extensions.first().and_then(|e| imp::user_choice(e)).is_some_and(|p| self.is_own_prog_id(&p));
        #[cfg(not(windows))]
        return imp::is_default(self);
    }

    /// Demande à devenir le programme par défaut : inscription, puis association directe
    /// (Linux) ou page des Paramètres à confirmer (Windows).
    pub fn request_default(&self, exe: &Path) -> io::Result<DefaultRequest> {
        self.register(exe)?;
        #[cfg(windows)]
        {
            imp::open_default_settings(self)?;
            Ok(DefaultRequest::SettingsOpened)
        }
        #[cfg(not(windows))]
        {
            imp::make_default(self)?;
            Ok(DefaultRequest::Done)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn verb(exts: &[&str]) -> Verb {
        Verb {
            key: "RustyTestVerb".into(),
            label: "Signer avec Rusty Test".into(),
            args: vec!["--sign".into()],
            extensions: exts.iter().map(|s| s.to_string()).collect(),
            mime_types: vec![],
        }
    }

    fn pdf() -> FileType {
        FileType {
            app_id: "rusty_test".into(),
            app_name: "Rusty Test".into(),
            description: "Document PDF".into(),
            extensions: vec![".pdf".into()],
            mime_types: vec!["application/pdf".into()],
            documents: vec![],
        }
    }

    fn own() -> FileType {
        FileType {
            app_id: "rusty_test".into(),
            app_name: "Rusty Test".into(),
            description: "Rusty Test file".into(),
            extensions: vec![".rtest".into()],
            mime_types: vec!["application/x-rusty-test".into()],
            documents: vec![DocumentType { extension: ".RTEST".into(), mime_type: "application/x-rusty-test".into(), description: "Test <file>".into(), icon_resource: 2, icon_png: b"png" }],
        }
    }

    #[test]
    fn own_documents_have_their_own_ids_and_mime_package() {
        let ft = own();
        assert_eq!(ft.document_prog_id(&ft.documents[0]), "RustySuite.rusty_test.rtest");
        assert_eq!(ft.documents[0].icon_name(), "application-x-rusty-test");
        let x = ft.mime_package();
        assert!(x.contains(r#"<mime-type type="application/x-rusty-test">"#) && x.contains(r#"<glob pattern="*.rtest"/>"#), "{x}");
        assert!(x.contains("<comment>Test &lt;file&gt;</comment>"), "texte échappé");
        assert!(x.contains(r#"<icon name="application-x-rusty-test"/>"#));
        assert_eq!(ft.mime_file(), "rustysuite-rusty_test.xml");
    }

    #[test]
    fn command_line_quotes_paths() {
        let exe = PathBuf::from(r"C:\Program Files\Rusty Seal\rusty_seal.exe");
        assert_eq!(command_line(&exe, &["--sign".into()]), r#""C:\Program Files\Rusty Seal\rusty_seal.exe" --sign "%1""#);
        assert_eq!(command_line(&exe, &[]), r#""C:\Program Files\Rusty Seal\rusty_seal.exe" "%1""#);
    }

    #[test]
    fn linux_files_are_well_formed() {
        let exe = PathBuf::from("/opt/rusty pdf/rusty_pdf");
        let d = desktop_entry(&pdf(), &exe);
        assert!(d.contains("Exec=\"/opt/rusty pdf/rusty_pdf\" %F\n"), "{d}");
        assert!(d.contains("MimeType=application/pdf;\n"));
        let k = kde_service_menu(&verb(&[]), &exe);
        assert!(k.contains("MimeType=all/allfiles;"));
        assert!(k.contains("Exec=\"/opt/rusty pdf/rusty_pdf\" --sign %F"), "{k}");
        let n = nautilus_script(&verb(&[]), &PathBuf::from("/opt/it's/x"));
        assert!(n.contains("exec '/opt/it'\\''s/x' '--sign' \"$@\""), "{n}");
        assert_eq!(pdf().desktop_file(), "rustysuite-rusty_test.desktop");
        assert_eq!(pdf().prog_id(), "RustySuite.rusty_test");
        // Choix fait par « Ouvrir avec » ou par la page des Paramètres : reconnu ; autre programme : non.
        assert!(pdf().is_own_prog_id("RustySuite.rusty_test"));
        assert!(pdf().is_own_prog_id(r"Applications\rusty_test.exe"));
        assert!(!pdf().is_own_prog_id("Acrobat.Document.DC"));
    }

    #[cfg(windows)]
    #[test]
    fn verb_keys_follow_extensions() {
        assert_eq!(imp::verb_keys("C", &verb(&[])), vec![r"C\*\shell\RustyTestVerb".to_string()]);
        assert_eq!(imp::verb_keys("C", &verb(&["PDF", ".txt"])), vec![r"C\SystemFileAssociations\.pdf\shell\RustyTestVerb".to_string(), r"C\SystemFileAssociations\.txt\shell\RustyTestVerb".to_string()]);
    }

    /// Écrit et efface sous une racine de test : la vraie configuration n'est jamais touchée.
    #[cfg(windows)]
    #[test]
    fn registry_round_trip_in_a_test_root() {
        use winreg::enums::HKEY_CURRENT_USER;
        let root = r"Software\RustySuiteTests\shell_round_trip";
        let classes = format!(r"{root}\Classes");
        let exe = PathBuf::from(r"C:\x\rusty_test.exe");
        let v = verb(&[".pdf"]);
        imp::register_verb(&classes, &v, &exe).unwrap();
        assert!(imp::verb_registered(&classes, &v));
        imp::unregister_verb(&classes, &v).unwrap();
        assert!(!imp::verb_registered(&classes, &v));
        imp::register_file_type(&classes, root, &pdf(), &exe).unwrap();
        assert!(imp::file_type_registered(&classes, &pdf()));
        imp::unregister_file_type(&classes, root, &pdf()).unwrap();
        assert!(!imp::file_type_registered(&classes, &pdf()));
        // Fichier propre : ProgID et icône de document, extension revendiquée puis rendue.
        let hk = winreg::RegKey::predef(HKEY_CURRENT_USER);
        let ft = own();
        imp::register_file_type(&classes, root, &ft, &exe).unwrap();
        let icon: String = hk.open_subkey(format!(r"{classes}\RustySuite.rusty_test.rtest\DefaultIcon")).unwrap().get_value("").unwrap();
        assert_eq!(icon, r"C:\x\rusty_test.exe,-2");
        let claim: String = hk.open_subkey(format!(r"{classes}\.rtest")).unwrap().get_value("").unwrap();
        assert_eq!(claim, "RustySuite.rusty_test.rtest");
        imp::unregister_file_type(&classes, root, &ft).unwrap();
        assert!(hk.open_subkey(format!(r"{classes}\RustySuite.rusty_test.rtest")).is_err());
        assert!(hk.open_subkey(format!(r"{classes}\.rtest")).map(|k| k.get_value::<String, _>("").is_err()).unwrap_or(true), "revendication retirée");
        // Extension déjà revendiquée par un autre programme : jamais prise.
        let (other, _) = hk.create_subkey(format!(r"{classes}\.rtest")).unwrap();
        other.set_value("", &"Other.App").unwrap();
        imp::register_file_type(&classes, root, &ft, &exe).unwrap();
        assert_eq!(hk.open_subkey(format!(r"{classes}\.rtest")).unwrap().get_value::<String, _>("").unwrap(), "Other.App");
        imp::unregister_file_type(&classes, root, &ft).unwrap();
        assert_eq!(hk.open_subkey(format!(r"{classes}\.rtest")).unwrap().get_value::<String, _>("").unwrap(), "Other.App", "celle de l'autre programme reste");
        let _ = winreg::RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(r"Software\RustySuiteTests");
    }
}
