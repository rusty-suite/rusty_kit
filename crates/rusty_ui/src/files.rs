//! Fichiers : zone de dépôt et carte du fichier chargé (fiches DropZone, FileCard).

use crate::texts::texts;
use crate::theme::{margin, radius, Text};
use crate::tokens as t;
use egui::{Align2, CursorIcon, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::path::PathBuf;

/// Résultat d'une zone de dépôt.
#[derive(Debug, PartialEq, Eq)]
pub enum DropResult {
    None,
    /// Un ou plusieurs fichiers ont été déposés sur la fenêtre.
    Dropped(Vec<PathBuf>),
    /// Clic (ou `Entrée`) : l'application ouvre son sélecteur de fichiers.
    Browse,
}

/// Zone de dépôt cliquable (fiche DropZone) : bordure pointillée ; quand un fichier est
/// survolé, fond orange sombre et « Relâcher pour charger ».
pub fn drop_zone(ui: &mut Ui, height: f32) -> DropResult {
    let kit = texts(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
    let hovering_file = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
    let (fill, border, text, label) = if hovering_file {
        (t::ACCENT_RUST.gamma_multiply(0.12), t::ACCENT_RUST, t::TEXT_PRIMARY, kit.drop_release.as_str())
    } else {
        let hot = response.hovered() || response.has_focus();
        (t::BG_PANEL, if hot { t::TEXT_MUTED } else { t::BORDER_STRONG }, t::TEXT_SECONDARY, kit.drop_here.as_str())
    };
    let painter = ui.painter();
    painter.rect_filled(rect, radius(t::RADIUS_LG), fill);
    dashed_rect(painter, rect.shrink(0.5), Stroke::new(1.5, border));
    painter.text(rect.center() - Vec2::new(0.0, 14.0), Align2::CENTER_CENTER, crate::icons::FILE, crate::icons::font(26.0), text);
    painter.text(rect.center() + Vec2::new(0.0, 16.0), Align2::CENTER_CENTER, label, Text::Body.font(), text);
    if response.has_focus() {
        crate::widgets::paint_focus(ui, rect, t::RADIUS_LG);
    }
    let dropped: Vec<PathBuf> = ui.ctx().input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
    if !dropped.is_empty() {
        return DropResult::Dropped(dropped);
    }
    if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        return DropResult::Browse;
    }
    DropResult::None
}

/// Contour en pointillés (egui n'a pas de bordure pointillée native).
fn dashed_rect(painter: &egui::Painter, r: egui::Rect, stroke: Stroke) {
    let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    for w in pts.windows(2) {
        painter.extend(egui::Shape::dashed_line(&[w[0], w[1]], stroke, 6.0, 4.0));
    }
}

/// Carte du fichier chargé (fiche FileCard) : icône, nom, métadonnées, chemin, bouton
/// retirer, puis détails sous un séparateur. Renvoie `true` si l'utilisateur retire le fichier.
pub fn file_card(ui: &mut Ui, name: &str, meta: &str, path: &str, details: impl FnOnce(&mut Ui)) -> bool {
    let kit = texts(ui.ctx());
    let mut removed = false;
    egui::Frame::new()
        .fill(t::BG_PANEL)
        .stroke(Stroke::new(1.0, t::BORDER))
        .corner_radius(radius(t::RADIUS_LG))
        .inner_margin(margin(t::SPACE_4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(crate::icons::rich(crate::icons::FILE, 26.0).color(t::TEXT_SECONDARY));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(Text::BodyStrong.rich(name).color(t::TEXT_PRIMARY));
                    ui.label(Text::Caption.rich(meta).color(t::TEXT_SECONDARY));
                    let w = ui.available_width() - t::ICON_BUTTON - t::SPACE_2;
                    let g = crate::fields::elided(ui, path, Text::MonoSmall.font(), w.max(40.0));
                    let (rect, r) = ui.allocate_exact_size(g.size(), Sense::hover());
                    ui.painter().galley_with_override_text_color(rect.min, g, t::ACCENT_TEAL_TEXT);
                    r.on_hover_text(path);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if crate::widgets::icon_button(ui, crate::icons::CLOSE, &kit.remove).clicked() {
                        removed = true;
                    }
                });
            });
            ui.add_space(t::SPACE_3);
            let (sep, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_stroke(sep, radius(0.0), Stroke::new(1.0, t::BORDER), StrokeKind::Inside);
            ui.add_space(t::SPACE_3);
            details(ui);
        });
    removed
}
