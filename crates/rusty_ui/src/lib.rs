//! # rusty_ui
//!
//! Thème et composants communs de la charte Rusty Suite pour egui 0.31.
//! Toutes les valeurs viennent de `docs/charte/tokens.json` (module [`tokens`] généré) ;
//! aucune couleur ni taille n'est écrite en dur dans une application.

pub mod calendar;
pub mod canvas;
pub mod chrome;
pub mod explorer;
pub mod feedback;
pub mod fields;
pub mod help;
pub mod files;
pub mod icons;
pub mod keyboard;
pub mod marks;
pub mod notify;
pub mod page_editor;
pub mod panes;
pub mod range;
pub mod service;
pub mod texts;
pub mod tiles;
pub mod theme;
pub mod tokens;
pub mod widgets;
pub mod zoom;
pub mod windows;

pub use rusty_logo;
pub use calendar::{calendar_button, Date};
pub use chrome::*;
pub use feedback::*;
pub use fields::*;
pub use files::*;
pub use help::{help_window, shortcut_hint, KeyHelp};
pub use keyboard::{Zone, Zones};
pub use marks::{badge, filter_chip, mini_progress, segmented_bar, state_button, steps_indicator, BadgeKind};
pub use range::{range_slider, RangeChange};
pub use zoom::{image_rect, zoomable_image, ZoomState};
pub use notify::{bell_button, drop_button, DropButton, RING_SECS};
pub use service::{service_panel, ServiceAction, ServiceLabels, ServiceView};
pub use texts::{set_texts, texts, KitTexts};
pub use theme::{install, Text};
pub use tiles::{choice_tiles, choice_tiles_with, Tile};
pub use widgets::*;
pub use windows::*;

/// Ouvre un fichier ou un dossier avec le programme par défaut du système
/// (Explorateur sous Windows, gestionnaire de fichiers sous Linux, Finder sous macOS).
/// Windows : `ShellExecuteW` (« open »), comme un double-clic, sans lancer `explorer.exe`
/// en ligne de commande.
pub fn open_path(path: &str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
        let (verb, file) = (wide("open"), wide(path));
        // SAFETY : chaînes terminées par un zéro, vivantes pendant l'appel.
        let code = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
        // Valeur > 32 : réussite (convention de ShellExecute).
        if code as isize <= 32 {
            eprintln!("open_path: code {}", code as isize);
        }
    }
    #[cfg(not(windows))]
    {
        let program = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
        if let Err(e) = std::process::Command::new(program).arg(path).spawn() {
            eprintln!("open_path: {e}");
        }
    }
}
