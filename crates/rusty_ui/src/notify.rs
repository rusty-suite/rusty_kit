//! Notifications et dépôt de fichier, côté interface egui (mêmes concepts que la vue web,
//! `rusty_server::notify` et `rusty_server::profile`) :
//!
//! - [`bell_button`] : cloche des notifications — pastille rouge du nombre de non lues,
//!   petite oscillation pendant 5 s quand une notification arrive (l'application tient
//!   l'instant de fin, voir [`RING_SECS`]) ;
//! - [`drop_button`] : bouton de la charte qui sait recevoir un fichier — il change d'aspect
//!   dès qu'un fichier est glissé sur la fenêtre (« on peut le déposer ici »), puis encore
//!   quand le fichier passe au-dessus de lui, et renvoie les fichiers lâchés dessus.

use crate::theme::{radius, Text};
use crate::tokens as t;
use egui::{Align2, CursorIcon, Pos2, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::path::PathBuf;

/// Durée de l'animation de la cloche à l'arrivée d'une notification (secondes), comme la vue web.
pub const RING_SECS: f64 = 5.0;

/// Cloche des notifications : `unread` non lues (pastille rouge, « 99+ » au-delà), `ringing` :
/// oscillation (l'application la demande pendant [`RING_SECS`] après une nouvelle
/// notification). Clic : ouvrir la liste ; clic droit : à brancher par l'application
/// (« Tout marquer comme lu », réglages).
pub fn bell_button(ui: &mut Ui, unread: usize, ringing: bool, tooltip: &str) -> Response {
    let size = Vec2::splat(t::ICON_BUTTON);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let hot = response.hovered() || response.has_focus();
        if hot {
            painter.rect_filled(rect, radius(t::RADIUS_MD), t::BG_RAISED);
        }
        // Oscillation : décalage horizontal amorti, sans rotation (texte d'icône).
        let now = ui.input(|i| i.time);
        let dx = if ringing { ((now * 18.0).sin() * 2.5) as f32 } else { 0.0 };
        let icon = if unread > 0 { crate::icons::phosphor::BELL_RINGING } else { crate::icons::phosphor::BELL };
        let color = if unread > 0 { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY };
        painter.text(rect.center() + Vec2::new(dx, 0.0), Align2::CENTER_CENTER, icon, crate::icons::font(18.0), color);
        if unread > 0 {
            let text = if unread > 99 { "99+".to_string() } else { unread.to_string() };
            let galley = painter.layout_no_wrap(text, Text::Caption.font(), egui::Color32::WHITE);
            let w = (galley.size().x + 8.0).max(16.0);
            let badge = egui::Rect::from_min_size(Pos2::new(rect.right() - w + 4.0, rect.top() - 4.0), Vec2::new(w, 16.0));
            painter.rect_filled(badge, radius(8.0), t::DANGER);
            painter.galley(badge.center() - galley.size() / 2.0, galley, egui::Color32::WHITE);
        }
        if response.has_focus() {
            crate::widgets::paint_focus(ui, rect, t::RADIUS_MD);
        }
        if ringing {
            ui.ctx().request_repaint();
        }
    }
    response.on_hover_text(tooltip).on_hover_cursor(CursorIcon::PointingHand)
}

/// Résultat d'un [`drop_button`].
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DropButton {
    /// Clic (ou `Entrée`) : l'application ouvre son sélecteur de fichiers.
    pub clicked: bool,
    /// Fichiers lâchés sur le bouton.
    pub dropped: Vec<PathBuf>,
}

/// Bouton qui reçoit des fichiers. Repos : bouton secondaire de la charte. Fichier glissé sur
/// la fenêtre : bordure pointillée `accent-teal` et `hint` (où le lâcher). Fichier au-dessus
/// du bouton : fond orange sombre, bordure `accent-rust`, texte « Relâcher pour charger ».
pub fn drop_button(ui: &mut Ui, icon: &str, label: &str, hint: &str) -> DropButton {
    let kit = crate::texts::texts(ui.ctx());
    let dragging = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
    let pointer = ui.ctx().input(|i| i.pointer.hover_pos().or(i.pointer.latest_pos()));
    let shown = if dragging { hint } else { label };
    let font = Text::Label.font();
    let galley = ui.painter().layout_no_wrap(format!("{icon}  {shown}"), font, t::TEXT_PRIMARY);
    let size = Vec2::new(galley.size().x + 2.0 * t::SPACE_4, t::CONTROL_HEIGHT.max(galley.size().y + 12.0));
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let over = dragging && pointer.is_some_and(|p| rect.contains(p));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let (fill, border, text, dashed) = if over {
            (t::ACCENT_RUST.gamma_multiply(0.18), t::ACCENT_RUST, t::TEXT_PRIMARY, true)
        } else if dragging {
            (t::ACCENT_TEAL.gamma_multiply(0.10), t::ACCENT_TEAL, t::TEXT_PRIMARY, true)
        } else {
            let hot = response.hovered() || response.has_focus();
            (if hot { t::BG_INPUT } else { t::BG_RAISED }, t::BORDER_STRONG, t::TEXT_PRIMARY, false)
        };
        painter.rect_filled(rect, radius(t::RADIUS_MD), fill);
        if dashed {
            let r = rect.shrink(0.75);
            let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
            for w in pts.windows(2) {
                painter.extend(egui::Shape::dashed_line(&[w[0], w[1]], Stroke::new(1.5, border), 5.0, 3.0));
            }
        } else {
            painter.rect_stroke(rect, radius(t::RADIUS_MD), Stroke::new(1.0, border), StrokeKind::Inside);
        }
        let label_text = if over { format!("{icon}  {}", kit.drop_release) } else { format!("{icon}  {shown}") };
        painter.text(rect.center(), Align2::CENTER_CENTER, label_text, Text::Label.font(), text);
        if response.has_focus() {
            crate::widgets::paint_focus(ui, rect, t::RADIUS_MD);
        }
    }
    // Fichiers lâchés pendant que le pointeur est sur le bouton.
    let dropped: Vec<PathBuf> = ui.ctx().input(|i| {
        let at = i.pointer.hover_pos().or(i.pointer.latest_pos());
        if !i.raw.dropped_files.is_empty() && at.is_some_and(|p| rect.contains(p)) {
            i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect()
        } else {
            Vec::new()
        }
    });
    DropButton { clicked: response.on_hover_cursor(CursorIcon::PointingHand).clicked(), dropped }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rendu sans écran : les deux composants se dessinent dans tous leurs états sans erreur.
    #[test]
    fn components_render_in_every_state() {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        for (dragging, unread, ringing) in [(false, 0, false), (true, 3, true), (true, 150, false)] {
            let mut input = egui::RawInput::default();
            if dragging {
                input.hovered_files.push(egui::HoveredFile { path: Some("a.png".into()), ..Default::default() });
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let _ = bell_button(ui, unread, ringing, "Notifications");
                    let r = drop_button(ui, crate::icons::FILE, "Choisir une image", "Déposez l'image ici");
                    assert!(!r.clicked && r.dropped.is_empty());
                });
            });
        }
    }
}
