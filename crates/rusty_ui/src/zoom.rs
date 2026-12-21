//! Vue d'image zoomable (charte) : molette pour zoomer autour du pointeur, glisser pour se
//! déplacer, double-clic pour ajuster l'image à la vue. Sert aux visionneuses (enquête,
//! vidéo) ; le rectangle où l'image est affichée est rendu pour y dessiner des repères.

use crate::tokens as t;
use egui::{pos2, vec2, Color32, Rect, Response, Sense, TextureId, Ui, Vec2};

/// Zoom et décalage d'une vue (gardés par l'appelant d'une image à l'autre).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomState {
    /// 1 = image ajustée à la vue ; 2 = deux fois plus grande, etc.
    pub zoom: f32,
    /// Décalage du centre de l'image (pixels d'écran).
    pub pan: Vec2,
}

impl Default for ZoomState {
    fn default() -> Self {
        ZoomState { zoom: 1.0, pan: Vec2::ZERO }
    }
}

/// Zoom maximal par rapport à l'image ajustée.
pub const MAX_ZOOM: f32 = 64.0;

/// Rectangle de l'image dans la vue `view` pour une image de `size` pixels.
pub fn image_rect(view: Rect, size: Vec2, s: &ZoomState) -> Rect {
    let fit = (view.width() / size.x).min(view.height() / size.y).max(1e-6);
    Rect::from_center_size(view.center() + s.pan, size * fit * s.zoom)
}

/// Affiche `texture` (de `size` pixels) dans une vue de `height` pixels de haut, sur un fond
/// `backdrop`. Renvoie la réponse de la vue et le rectangle où l'image est dessinée.
pub fn zoomable_image(ui: &mut Ui, texture: TextureId, size: Vec2, height: f32, state: &mut ZoomState, backdrop: impl FnOnce(&egui::Painter, Rect)) -> (Response, Rect) {
    let (view, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click_and_drag());
    // Molette : zoom autour du pointeur (le point sous le pointeur reste en place).
    let scroll = ui.input(|i| i.raw_scroll_delta.y + i.zoom_delta().ln() * 200.0);
    if resp.hovered() && scroll != 0.0 {
        let old = state.zoom;
        let new = (old * (1.0 + scroll * 0.0015)).clamp(1.0, MAX_ZOOM);
        if let Some(p) = resp.hover_pos() {
            let rel = p - view.center() - state.pan;
            state.pan -= rel * (new / old - 1.0);
        }
        state.zoom = new;
    }
    if resp.dragged() {
        state.pan += resp.drag_delta();
    }
    if resp.double_clicked() {
        *state = ZoomState::default();
    }
    // L'image ne quitte jamais complètement la vue.
    let img = image_rect(view, size, state);
    let max_pan = ((img.size() + view.size()) / 2.0 - vec2(40.0, 40.0)).max(Vec2::ZERO);
    state.pan = state.pan.clamp(-max_pan, max_pan);
    let img = image_rect(view, size, state);
    let painter = ui.painter_at(view);
    painter.rect_filled(view, 0.0, t::BG_PANEL);
    backdrop(&painter, img.intersect(view));
    painter.image(texture, img, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    if state.zoom > 1.01 {
        painter.text(view.right_bottom() - vec2(6.0, 6.0), egui::Align2::RIGHT_BOTTOM, format!("{:.0} %", state.zoom * 100.0), egui::FontId::proportional(11.0), t::TEXT_MUTED);
    }
    (resp, img)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fitted_image_keeps_its_ratio_and_zoom_scales_it() {
        let view = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 200.0));
        let s = ZoomState::default();
        let r = image_rect(view, vec2(800.0, 800.0), &s);
        assert_eq!(r.size(), vec2(200.0, 200.0), "ajustée en hauteur, carrée");
        assert_eq!(r.center(), view.center());
        let z = ZoomState { zoom: 2.0, pan: vec2(10.0, 0.0) };
        let r2 = image_rect(view, vec2(800.0, 800.0), &z);
        assert_eq!(r2.size(), vec2(400.0, 400.0));
        assert_eq!(r2.center(), view.center() + vec2(10.0, 0.0));
    }
}
