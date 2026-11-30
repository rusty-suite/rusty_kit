//! Fenêtres communes à toutes les applications (charte, 01) : Langue, À propos, Mise à jour.
//! Les libellés viennent du pack de langue (section `[kit]`) via la fonction `tr`
//! (ex. `|k| lang.t(k)`), pour que rusty_ui reste indépendant du système de langues.

use crate::chrome::{dialog, AppInfo};
use crate::theme::Text;
use crate::tokens as t;
use crate::widgets::{button, ButtonKind};
use egui::Context;

/// Fenêtre Langue : liste des langues `(stem, nom)` ; renvoie le stem choisi.
/// `folder` : dossier local des langues, affiché et ouvrable.
pub fn language_window(ctx: &Context, open: &mut bool, tr: &dyn Fn(&str) -> String, current: &str, languages: &[(String, String)], folder: &str) -> Option<String> {
    let mut chosen = None;
    let mut open_folder = false;
    dialog(
        ctx,
        "language",
        crate::icons::GLOBE,
        &tr("kit.lang_title"),
        open,
        |ui| {
            for (stem, name) in languages {
                let active = stem == current;
                ui.horizontal(|ui| {
                    let kind = if active { ButtonKind::Secondary } else { ButtonKind::Quiet };
                    if button(ui, name, kind).clicked() && !active {
                        chosen = Some(stem.clone());
                    }
                    if active {
                        ui.label(crate::icons::rich(crate::icons::CHECK, 16.0).color(t::SUCCESS));
                        ui.label(Text::Caption.rich(tr("kit.lang_active")).color(t::TEXT_SECONDARY));
                    }
                });
            }
            ui.add_space(t::SPACE_2);
            ui.label(Text::Caption.rich(tr("kit.lang_folder")).color(t::TEXT_MUTED));
            ui.label(Text::MonoSmall.rich(folder).color(t::ACCENT_TEAL_TEXT));
        },
        |ui| {
            if button(ui, &tr("kit.lang_open_folder"), ButtonKind::Secondary).clicked() {
                open_folder = true;
            }
        },
    );
    if open_folder {
        crate::open_path(folder);
    }
    if chosen.is_some() {
        *open = false;
    }
    chosen
}

/// Fenêtre À propos standard : version, licence, dépôt GitHub, auteurs (version et
/// licence lues par l'application depuis `Cargo.toml`).
pub fn about_window(ctx: &Context, open: &mut bool, tr: &dyn Fn(&str) -> String, info: &AppInfo, license: &str, repository: &str, authors: &str) {
    dialog(
        ctx,
        "about",
        crate::icons::INFO,
        &tr("kit.about"),
        open,
        |ui| {
            ui.label(Text::Heading.rich(&info.name).color(t::TEXT_PRIMARY));
            ui.label(Text::Body.rich(&info.description).color(t::TEXT_SECONDARY));
            ui.add_space(t::SPACE_2);
            egui::Grid::new("rusty_ui::about").num_columns(2).spacing([t::SPACE_4, t::SPACE_2]).show(ui, |ui| {
                ui.label(Text::Label.rich(tr("kit.about_version")).color(t::TEXT_SECONDARY));
                ui.label(Text::Mono.rich(format!("v{}", info.version)).color(t::TEXT_PRIMARY));
                ui.end_row();
                ui.label(Text::Label.rich(tr("kit.about_license")).color(t::TEXT_SECONDARY));
                ui.label(Text::Mono.rich(license).color(t::TEXT_PRIMARY));
                ui.end_row();
                ui.label(Text::Label.rich(tr("kit.about_repository")).color(t::TEXT_SECONDARY));
                ui.hyperlink_to(Text::Mono.rich(repository.trim_start_matches("https://")), repository);
                ui.end_row();
                ui.label(Text::Label.rich(tr("kit.about_authors")).color(t::TEXT_SECONDARY));
                ui.label(Text::Body.rich(authors).color(t::TEXT_PRIMARY));
                ui.end_row();
            });
        },
        |_| {},
    );
}

/// Réponse de la fenêtre de mise à jour.
#[derive(Debug, PartialEq, Eq)]
pub enum UpdateChoice {
    None,
    Install,
    Later,
}

/// Fenêtre Mise à jour : version disponible, « Installer et redémarrer » / « Plus tard ».
pub fn update_window(ctx: &Context, open: &mut bool, tr: &dyn Fn(&str) -> String, version: &str, installing: bool) -> UpdateChoice {
    let mut choice = UpdateChoice::None;
    dialog(
        ctx,
        "update",
        crate::icons::UPDATE,
        &tr("kit.update_title"),
        open,
        |ui| {
            ui.label(Text::Body.rich(tr("kit.update_text").replace("{version}", version)).color(t::TEXT_SECONDARY));
            // Installation en cours : animation de travail (charte 09). Le téléchargement et
            // la vérification peuvent prendre un moment ; sans elle, le programme semble figé.
            if installing {
                ui.add_space(t::SPACE_2);
                crate::feedback::working(ui, &tr("kit.update_working"));
                ui.label(Text::Caption.rich(tr("kit.update_working_help")).color(t::TEXT_MUTED));
            }
        },
        |ui| {
            let label = if installing { tr("kit.update_installing") } else { tr("kit.update_install") };
            if crate::widgets::button_enabled(ui, !installing, &label, ButtonKind::Primary).clicked() {
                choice = UpdateChoice::Install;
            }
            // Pendant l'installation, « Plus tard » est retiré : l'opération va jusqu'au bout.
            if !installing && button(ui, &tr("kit.update_later"), ButtonKind::Quiet).clicked() {
                choice = UpdateChoice::Later;
            }
        },
    );
    // La fenêtre reste ouverte jusqu'au redémarrage (la croix est sans effet pendant l'installation).
    if installing {
        *open = true;
    }
    if choice == UpdateChoice::Later {
        *open = false;
    }
    choice
}
