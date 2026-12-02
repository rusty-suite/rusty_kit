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
/// Signature de l'exécutable, montrée dans À propos (voir `rusty_core::signature`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignatureBadge {
    /// Vérification en cours.
    Checking,
    /// Signé par Rusty Suite : titulaire du certificat, horodaté ou non.
    Signed { signer: String, timestamped: bool },
    /// Non signé, ou signé par un autre certificat (version de développement…).
    NotSigned,
    /// Pas de signature sur ce système (Linux).
    Unsupported,
}

/// Ce que l'utilisateur a demandé dans À propos.
#[derive(Debug, PartialEq, Eq)]
pub enum AboutAction {
    None,
    /// « Exporter le journal » : l'application choisit le fichier et appelle
    /// `rusty_core::journal::export`.
    ExportLog,
}

/// Fenêtre À propos : nom, description, version, licence, dépôt, auteurs.
pub fn about_window(ctx: &Context, open: &mut bool, tr: &dyn Fn(&str) -> String, info: &AppInfo, license: &str, repository: &str, authors: &str) {
    about_window_with(ctx, open, tr, info, license, repository, authors, None);
}

/// Fenêtre À propos complète : en plus, la signature du programme (sceau officiel de la
/// suite quand il est signé) et le bouton « Exporter le journal ».
#[allow(clippy::too_many_arguments)]
pub fn about_window_with(
    ctx: &Context,
    open: &mut bool,
    tr: &dyn Fn(&str) -> String,
    info: &AppInfo,
    license: &str,
    repository: &str,
    authors: &str,
    signature: Option<&SignatureBadge>,
) -> AboutAction {
    let mut action = AboutAction::None;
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
            if let Some(sig) = signature {
                ui.add_space(t::SPACE_3);
                crate::chrome::row_separator(ui);
                ui.add_space(t::SPACE_3);
                if signature_section(ui, tr, sig) {
                    action = AboutAction::ExportLog;
                }
            }
        },
        |_| {},
    );
    action
}

/// Bloc « signature du programme » et bouton « Exporter le journal », pour les
/// applications qui ont leur propre page À propos (dans leurs paramètres). Renvoie `true`
/// si l'export du journal est demandé.
pub fn signature_section(ui: &mut egui::Ui, tr: &dyn Fn(&str) -> String, sig: &SignatureBadge) -> bool {
    signature_row(ui, tr, sig);
    ui.add_space(t::SPACE_2);
    button(ui, &tr("kit.about_export_log"), ButtonKind::Secondary).clicked()
}

/// Ligne « signature » : sceau officiel (ressources/signature du kit de style) et texte.
fn signature_row(ui: &mut egui::Ui, tr: &dyn Fn(&str) -> String, sig: &SignatureBadge) {
    ui.horizontal(|ui| {
        match sig {
            SignatureBadge::Signed { signer, timestamped } => {
                if let Some(tex) = seal_texture(ui.ctx()) {
                    ui.add(egui::Image::new(&tex).fit_to_exact_size(egui::vec2(44.0, 44.0)));
                }
                ui.vertical(|ui| {
                    ui.label(Text::LabelStrong.rich(tr("kit.about_signed")).color(t::SUCCESS));
                    ui.label(Text::Caption.rich(tr("kit.about_signed_by").replace("{signer}", signer)).color(t::TEXT_SECONDARY));
                    if !*timestamped {
                        ui.label(Text::Caption.rich(tr("kit.about_no_timestamp")).color(t::WARNING));
                    }
                });
            }
            SignatureBadge::Checking => crate::feedback::working(ui, &tr("kit.about_signature_checking")),
            SignatureBadge::NotSigned => {
                ui.label(Text::Label.rich(tr("kit.about_not_signed")).color(t::WARNING));
            }
            SignatureBadge::Unsupported => {
                ui.label(Text::Caption.rich(tr("kit.about_signature_unsupported")).color(t::TEXT_MUTED));
            }
        }
    });
}

/// Sceau officiel de signature, décodé une fois et gardé par egui.
fn seal_texture(ctx: &Context) -> Option<egui::TextureHandle> {
    const SEAL_PNG: &[u8] = include_bytes!("../assets/sceau-signature.png");
    let id = egui::Id::new("rusty_ui::seal_texture");
    if let Some(tex) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(tex);
    }
    let img = image::load_from_memory_with_format(SEAL_PNG, image::ImageFormat::Png).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let tex = ctx.load_texture("rusty_ui_seal", egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()), egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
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
