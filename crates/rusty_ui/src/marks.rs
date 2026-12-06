//! Petites marques d'état (charte, 12 Explorateur et éditeur de pages) : badges de nature,
//! barres de progression compactes ou segmentées, puces de filtre, boutons d'état colorés et
//! indicateur d'étapes d'un assistant.
//!
//! Toujours un texte avec la couleur (jamais la couleur seule : accessibilité, charte 02).

use crate::theme::{radius, Text};
use crate::tokens as t;
use crate::widgets::paint_focus;
use egui::{Align2, Color32, CursorIcon, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

/// Teinte d'un badge : fond, bordure et texte viennent des jetons `*-bg`, `*-border`, `*-text`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeKind {
    /// Teal : modèle, information.
    Info,
    /// Orange : copie personnelle, élément à soi.
    Accent,
    /// Vert : partagé, réussi.
    Success,
    /// Jaune : brouillon, à terminer.
    Warning,
    /// Rouge : erreur, refusé.
    Danger,
    /// Neutre : local, format de fichier.
    Neutral,
}

impl BadgeKind {
    /// (fond, bordure, texte).
    pub fn colors(self) -> (Color32, Color32, Color32) {
        match self {
            BadgeKind::Info => (t::INFO_BG, t::INFO_BORDER, t::ACCENT_TEAL_TEXT),
            BadgeKind::Accent => (t::ACCENT_RUST_BG, t::ACCENT_RUST_BORDER, t::ACCENT_RUST_TEXT),
            BadgeKind::Success => (t::SUCCESS_BG, t::SUCCESS_BORDER, t::SUCCESS_TEXT),
            BadgeKind::Warning => (t::WARNING_BG, t::WARNING_BORDER, t::WARNING_TEXT),
            BadgeKind::Danger => (t::DANGER_BG, t::DANGER_BORDER, t::DANGER_TEXT),
            BadgeKind::Neutral => (t::BG_RAISED, t::BORDER_STRONG, t::TEXT_SECONDARY),
        }
    }
}

/// Badge de nature (fiche Badge) : pilule de `badge-height`, texte 11 px gras en majuscules.
pub fn badge(ui: &mut Ui, text: &str, kind: BadgeKind) -> Response {
    let (fill, border, color) = kind.colors();
    let font = egui::FontId { size: 11.0, family: Text::LabelStrong.font().family };
    let galley = ui.painter().layout_no_wrap(text.to_uppercase(), font, color);
    let size = Vec2::new(galley.size().x + 2.0 * t::SPACE_2, t::BADGE_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect(rect, radius(t::BADGE_HEIGHT / 2.0), fill, Stroke::new(1.0, border), StrokeKind::Inside);
        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    }
    response
}

/// Petite barre de progression (52 × 6 par défaut) remplie en `success`, suivie de
/// `fait/total` en mono. Pour les rangées d'un tableau.
pub fn mini_progress(ui: &mut Ui, done: usize, total: usize, width: f32) -> Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = t::SPACE_2;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 6.0), Sense::hover());
        let f = if total == 0 { 0.0 } else { done as f32 / total as f32 };
        ui.painter().rect_filled(rect, radius(3.0), t::BG_INPUT);
        ui.painter().rect_filled(rect.with_max_x(rect.left() + rect.width() * f.clamp(0.0, 1.0)), radius(3.0), t::SUCCESS);
        ui.label(Text::MonoSmall.rich(format!("{done}/{total}")).color(t::TEXT_MUTED));
    })
    .response
}

/// Barre segmentée : chaque segment occupe sa part (`fraction` de 0 à 1) dans sa couleur,
/// sur fond `bg-input`. Progression par état (fait, en cours, refusé…).
pub fn segmented_bar(ui: &mut Ui, height: f32, segments: &[(f32, Color32)]) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    paint_segments(ui.painter(), rect, segments);
    response
}

/// Dessine une barre segmentée dans `rect` (aussi utilisée par les entrées du plan).
pub fn paint_segments(painter: &egui::Painter, rect: Rect, segments: &[(f32, Color32)]) {
    let r = radius(rect.height() / 2.0);
    painter.rect_filled(rect, r, t::BG_INPUT);
    let mut x = rect.left();
    for &(f, color) in segments {
        let w = rect.width() * f.clamp(0.0, 1.0);
        if w <= 0.0 {
            continue;
        }
        let seg = Rect::from_min_max(Pos2::new(x, rect.top()), Pos2::new((x + w).min(rect.right()), rect.bottom()));
        painter.rect_filled(seg, r, color);
        x += w;
    }
}

/// Puce de filtre (24 de haut) : carré de couleur facultatif, libellé, nombre en mono.
/// Active : `bg-raised`, bordure `border-strong`, texte en gras.
pub fn filter_chip(ui: &mut Ui, active: bool, color: Option<Color32>, label: &str, count: usize) -> Response {
    let font = if active { Text::LabelStrong.font() } else { Text::Label.font() };
    let text_color = if active { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, text_color);
    let count_g = ui.painter().layout_no_wrap(count.to_string(), Text::MonoSmall.font(), t::TEXT_SECONDARY);
    let dot = if color.is_some() { 8.0 + t::SPACE_1 + 2.0 } else { 0.0 };
    let w = t::SPACE_2 + dot + galley.size().x + t::SPACE_1 + 2.0 + count_g.size().x + t::SPACE_2;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hot = response.hovered() || response.has_focus();
        let (fill, border) = if active { (t::BG_RAISED, t::BORDER_STRONG) } else if hot { (t::BG_RAISED, t::BORDER) } else { (t::BG_PANEL, t::BORDER) };
        let p = ui.painter();
        p.rect(rect, radius(t::RADIUS_MD), fill, Stroke::new(1.0, border), StrokeKind::Inside);
        let mut x = rect.left() + t::SPACE_2;
        if let Some(c) = color {
            p.rect_filled(Rect::from_center_size(Pos2::new(x + 4.0, rect.center().y), Vec2::splat(8.0)), radius(2.0), c);
            x += dot;
        }
        p.galley(Pos2::new(x, rect.center().y - galley.size().y / 2.0), galley.clone(), text_color);
        x += galley.size().x + t::SPACE_1 + 2.0;
        p.galley(Pos2::new(x, rect.center().y - count_g.size().y / 2.0), count_g, t::TEXT_SECONDARY);
        if response.has_focus() {
            paint_focus(ui, rect, t::RADIUS_MD);
        }
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Bouton d'état coloré (28 de haut, largeur donnée) : carré de la couleur de l'état et
/// libellé. Choisi : bordure de la couleur, fond teinté, texte gras.
pub fn state_button(ui: &mut Ui, selected: bool, color: Color32, label: &str, width: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hot = response.hovered() || response.has_focus();
        let (fill, border) = if selected { (color.gamma_multiply(0.16), color) } else if hot { (t::BG_RAISED, t::BORDER_STRONG) } else { (t::BG_PANEL, t::BORDER) };
        let p = ui.painter();
        p.rect(rect, radius(t::RADIUS_MD), fill, Stroke::new(1.0, border), StrokeKind::Inside);
        let sq = Rect::from_center_size(Pos2::new(rect.left() + t::SPACE_3 + 4.0, rect.center().y), Vec2::splat(10.0));
        p.rect_filled(sq, radius(2.0), color);
        let font = if selected { Text::LabelStrong.font() } else { Text::Label.font() };
        let g = crate::fields::elided(ui, label, font, rect.width() - 2.0 * t::SPACE_3 - 14.0);
        p.galley_with_override_text_color(Pos2::new(sq.right() + t::SPACE_2, rect.center().y - g.size().y / 2.0), g, t::TEXT_PRIMARY);
        if response.has_focus() {
            paint_focus(ui, rect, t::RADIUS_MD);
        }
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Indicateur d'étapes d'un assistant (fiche Steps) : cercles de 22 reliés par un trait.
/// Étapes avant `current` : réussies (vert, coche) ; `current` : orange avec son numéro ;
/// après : contour gris.
pub fn steps_indicator(ui: &mut Ui, labels: &[&str], current: usize) -> Response {
    let d = 22.0;
    let gap = t::SPACE_2;
    let galleys: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let font = if i == current { Text::LabelStrong.font() } else { Text::Label.font() };
            let color = if i <= current { t::TEXT_PRIMARY } else { t::TEXT_MUTED };
            (ui.painter().layout_no_wrap(l.to_string(), font, color), color)
        })
        .collect();
    let link = 28.0;
    let width: f32 = galleys.iter().map(|(g, _)| d + gap + g.size().x).sum::<f32>() + link * labels.len().saturating_sub(1) as f32 + gap * 2.0 * labels.len().saturating_sub(1) as f32;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width.min(ui.available_width().max(width)), d), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let p = ui.painter();
    let mut x = rect.left();
    for (i, (g, color)) in galleys.into_iter().enumerate() {
        let c = Pos2::new(x + d / 2.0, rect.center().y);
        if i < current {
            p.circle_filled(c, d / 2.0, t::SUCCESS);
            p.text(c, Align2::CENTER_CENTER, crate::icons::phosphor::CHECK, crate::icons::font(12.0), t::ON_ACCENT);
        } else if i == current {
            p.circle_filled(c, d / 2.0, t::ACCENT_RUST);
            p.text(c, Align2::CENTER_CENTER, (i + 1).to_string(), Text::LabelStrong.font(), t::ON_ACCENT);
        } else {
            p.circle_stroke(c, d / 2.0 - 0.75, Stroke::new(1.5, t::BORDER_STRONG));
            p.text(c, Align2::CENTER_CENTER, (i + 1).to_string(), Text::Label.font(), t::TEXT_MUTED);
        }
        x += d + gap;
        p.galley(Pos2::new(x, rect.center().y - g.size().y / 2.0), g.clone(), color);
        x += g.size().x;
        if i + 1 < labels.len() {
            let y = rect.center().y;
            let line_color = if i < current { t::BORDER_STRONG } else { t::BORDER };
            p.line_segment([Pos2::new(x + gap, y), Pos2::new(x + gap + link, y)], Stroke::new(1.0, line_color));
            x += link + 2.0 * gap;
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rendu sans écran de toutes les marques, dans tous leurs états.
    #[test]
    fn marks_render_in_every_state() {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for k in [BadgeKind::Info, BadgeKind::Accent, BadgeKind::Success, BadgeKind::Warning, BadgeKind::Danger, BadgeKind::Neutral] {
                    badge(ui, "Modèle", k);
                }
                mini_progress(ui, 3, 10, 52.0);
                mini_progress(ui, 0, 0, 52.0);
                segmented_bar(ui, 10.0, &[(0.4, t::SUCCESS), (0.1, t::WARNING), (0.05, t::DANGER)]);
                for active in [false, true] {
                    filter_chip(ui, active, Some(t::SUCCESS), "Validé", 4);
                    filter_chip(ui, active, None, "Tout", 12);
                    state_button(ui, active, t::WARNING, "En cours", 120.0);
                }
                for current in 0..3 {
                    steps_indicator(ui, &["Fichiers", "Destination", "Vérifier"], current);
                }
            });
        });
    }
}
