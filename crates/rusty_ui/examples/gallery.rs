//! Galerie des composants de la charte : `cargo run -p rusty_ui --example gallery`.
//! `--tools` affiche la page « plusieurs outils » au lieu de la page « une tâche ».
//! Les textes sont ici en dur car c'est un banc d'essai, jamais une application.

use eframe::egui;
use rusty_ui::{self as ui, rusty_logo::{Logo, LogoAnim}, ActionButton, ActionLabels, ButtonKind, ChromeAction, Tone};

struct Gallery {
    tools: bool,
    logo: Logo,
    action: ActionButton,
    toasts: ui::Toasts,
    zones: ui::Zones,
    on: bool,
    tri: u8,
    choice: usize,
    text: String,
    password: String,
    path: String,
    dialog: bool,
    section: usize,
    collapsed: bool,
    started: Option<f64>,
}

impl Gallery {
    fn new(cc: &eframe::CreationContext<'_>, tools: bool) -> Self {
        ui::install(&cc.egui_ctx);
        let mut logo = Logo::new(LogoAnim::Orbit);
        logo.play_launch(0.0);
        Self {
            tools,
            logo,
            action: ActionButton::default(),
            toasts: ui::Toasts::default(),
            zones: ui::Zones::default(),
            on: true,
            tri: 1,
            choice: 0,
            text: String::new(),
            password: "secret".into(),
            path: "C:/Users/demo/Documents/rapport-annuel-2026.pdf".into(),
            dialog: false,
            section: 0,
            collapsed: false,
            started: None,
        }
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let now = ui.input(|i| i.time);
        ui::drop_zone(ui, 110.0);
        ui::card(ui, |ui| {
            ui.label(ui::Text::Overline.rich("Réglages").color(ui::tokens::TEXT_MUTED));
            ui::setting_row(ui, "Mode rapide", Some("Slider 2 positions"), |ui| { let l = if self.on { "Activé" } else { "Désactivé" }; ui::slider2(ui, &mut self.on, l); });
            ui::row_separator(ui);
            ui::setting_row(ui, "Niveau", Some("Slider 3 positions"), |ui| { let l = ["Bas", "Moyen", "Haut"][self.tri as usize]; ui::slider3(ui, &mut self.tri, l); });
            ui::row_separator(ui);
            ui::setting_row(ui, "Algorithme", None, |ui| {
                ui::select(ui, "algo", &mut self.choice, &["SHA-256".into(), "SHA-512".into(), "MD5".into(), "CRC32".into()]);
            });
        });
        ui::TextField { label: Some("Nom"), help: Some("Aide sous le champ"), hint: Some("Saisir un nom"), ..Default::default() }.show(ui, &mut self.text);
        ui::password_field(ui, &mut self.password, Some("Mot de passe"), None);
        ui::path_field(ui, "path", &mut self.path, false);
        ui::copy_value(ui, "hash", "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08");
        ui.horizontal(|ui| {
            if ui::button(ui, "Notification", ButtonKind::Secondary).clicked() {
                self.toasts.push(Tone::Success, "Fichier vérifié", "Le hash correspond.");
            }
            if ui::button(ui, "Erreur", ButtonKind::Destructive).clicked() {
                self.toasts.push(Tone::Error, "Échec", "Le fichier est introuvable ou n'est plus accessible sur le disque.");
            }
            if ui::button(ui, "Dialogue", ButtonKind::Link).clicked() {
                self.dialog = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let labels = ActionLabels { idle: "Vérifier", working: "Vérification...", success: "Vérifié", error: "Échec" };
                if self.action.show(ui, &labels) {
                    self.started = Some(now);
                    self.logo.start(now);
                }
            });
        });
        if let Some(s) = self.started {
            let f = ((now - s) / 2.0) as f32;
            let steps = vec![
                ui::Step { label: "Lecture du fichier".into(), time: Some("10:41:02".into()), state: ui::StepState::Done },
                ui::Step { label: "Calcul SHA-256".into(), time: Some("10:41:03".into()), state: ui::StepState::Current },
                ui::Step { label: "Comparaison".into(), time: None, state: ui::StepState::Pending },
            ];
            ui::progress_bar(ui, "progress", f, "Calcul du hash", &format!("{:.0} %", f.min(1.0) * 100.0), &steps);
            if f >= 1.0 {
                self.action.finish(true, now);
                self.logo.finish(true, now);
                self.started = None;
            }
            ui.ctx().request_repaint();
        }
        // Travail de durée inconnue (BusyBar) et fenêtre de mise à jour pendant l'installation.
        ui::working(ui, "Téléchargement, vérification et installation…");
        let mut open = true;
        let tr = |k: &str| match k {
            "kit.update_title" => "Mise à jour disponible".to_string(),
            "kit.update_text" => "La version {version} est disponible.".to_string(),
            "kit.update_installing" => "Installation…".to_string(),
            "kit.update_working" => "Téléchargement, vérification et installation…".to_string(),
            "kit.update_working_help" => "Le programme redémarre tout seul dans la nouvelle version. Ne le fermez pas.".to_string(),
            other => other.to_string(),
        };
        ui::update_window(ui.ctx(), &mut open, &tr, "0.2.0", true);
        ui::banner(ui, Tone::Success, "Le fichier est intègre", Some("Le hash calculé correspond au hash attendu."));
        ui::banner(ui, Tone::Warning, "Hash non trouvé", None);
    }
}

impl eframe::App for Gallery {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.zones.begin_frame(ctx);
        let info = ui::AppInfo { name: "Galerie".into(), description: "Composants de la charte Rusty Suite".into(), version: env!("CARGO_PKG_VERSION").into() };
        let status = ui::StatusInfo { online: Some(true), languages: "7 langues", update: Some("0.2.0"), version: &info.version };
        let mut action = ui::status_bar(ctx, &status);
        if self.tools {
            let items = [
                ui::SidebarItem { icon: ui::icons::NETWORK, label: "Tableau de bord" },
                ui::SidebarItem { icon: ui::icons::SEARCH, label: "Scan" },
                ui::SidebarItem { icon: ui::icons::LOG, label: "Historique" },
            ];
            let a = ui::sidebar(ctx, &mut self.logo, &info, &items, &mut self.section, &mut self.collapsed);
            if a != ChromeAction::None { action = a; }
            let a = ui::toolbar(ctx, items[self.section].label, |ui| { ui::icon_button(ui, ui::icons::REFRESH, "Actualiser"); });
            if a != ChromeAction::None { action = a; }
            ui::content(ctx, false, |ui| self.body(ui));
        } else {
            let a = ui::app_header(ctx, &mut self.logo, &info, "FR");
            if a != ChromeAction::None { action = a; }
            ui::content(ctx, true, |ui| self.body(ui));
        }
        if action != ChromeAction::None {
            self.toasts.push(Tone::Info, format!("{action:?}"), "");
        }
        ui::dialog(ctx, "demo", ui::icons::INFO, "À propos", &mut self.dialog, |ui| {
            ui.label(ui::Text::Body.rich("Fenêtre de dialogue de la charte.").color(ui::tokens::TEXT_SECONDARY));
        }, |ui| {
            ui::button(ui, "Fermer", ButtonKind::Secondary);
        });
        self.toasts.show(ctx);
        self.zones.end_frame(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let tools = std::env::args().any(|a| a == "--tools");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 860.0]).with_title("Galerie rusty_ui"),
        ..Default::default()
    };
    eframe::run_native("Galerie rusty_ui", options, Box::new(move |cc| Ok(Box::new(Gallery::new(cc, tools)))))
}
