//! Édition directe sur la feuille (charte, 13 Retouche, aperçu et installation, § 8) :
//! déplacer un élément à la souris sur une **grille** visible pendant le geste, le
//! redimensionner par des **poignées aux coins**, y **déposer un fichier** (cible mise en
//! évidence) et changer son **apparence** au clic droit (couleur, opacité).
//!
//! Comme le reste de `page_editor`, ces composants ne connaissent pas le document : ils
//! dessinent, lisent la souris et renvoient ce qui a été demandé ; l'application applique.

use crate::theme::{radius, Text};
use crate::tokens as t;
use egui::{Color32, CursorIcon, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

/// Côté d'une poignée (px écran).
pub const HANDLE: f32 = 8.0;

// ── Grille ──────────────────────────────────────────────────────────────────

/// Valeur calée sur une grille de pas `step` (au plus proche).
pub fn snap(v: f32, step: f32) -> f32 {
    if step <= 0.0 {
        return v;
    }
    (v / step).round() * step
}

/// Grille de placement sur la feuille : traits fins tous les `step` px écran, traits plus
/// marqués toutes les `major` cases. À dessiner seulement pendant un geste (déplacement,
/// redimensionnement) : au repos, la feuille reste nette.
pub fn snap_grid(painter: &Painter, rect: Rect, origin: Pos2, step: f32, major: u32) {
    if step < 3.0 {
        return;
    }
    let minor = Stroke::new(1.0, t::PAPER_RULE.gamma_multiply(0.55));
    let strong = Stroke::new(1.0, t::ACCENT_TEAL.gamma_multiply(0.35));
    let major = major.max(1) as i64;
    let first = |from: f32, o: f32| ((from - o) / step).ceil() as i64;
    let mut i = first(rect.left(), origin.x);
    loop {
        let x = origin.x + i as f32 * step;
        if x > rect.right() {
            break;
        }
        painter.vline(x, rect.y_range(), if i.rem_euclid(major) == 0 { strong } else { minor });
        i += 1;
    }
    let mut j = first(rect.top(), origin.y);
    loop {
        let y = origin.y + j as f32 * step;
        if y > rect.bottom() {
            break;
        }
        painter.hline(rect.x_range(), y, if j.rem_euclid(major) == 0 { strong } else { minor });
        j += 1;
    }
}

// ── Poignées de redimensionnement ───────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub const ALL: [Corner; 4] = [Corner::TopLeft, Corner::TopRight, Corner::BottomLeft, Corner::BottomRight];

    pub fn pos(self, r: Rect) -> Pos2 {
        match self {
            Corner::TopLeft => r.left_top(),
            Corner::TopRight => r.right_top(),
            Corner::BottomLeft => r.left_bottom(),
            Corner::BottomRight => r.right_bottom(),
        }
    }

    /// Sens d'agrandissement : (+1, +1) pour le coin bas droit, (-1, -1) pour le haut gauche…
    pub fn sign(self) -> Vec2 {
        match self {
            Corner::TopLeft => Vec2::new(-1.0, -1.0),
            Corner::TopRight => Vec2::new(1.0, -1.0),
            Corner::BottomLeft => Vec2::new(-1.0, 1.0),
            Corner::BottomRight => Vec2::new(1.0, 1.0),
        }
    }

    pub fn cursor(self) -> CursorIcon {
        match self {
            Corner::TopLeft | Corner::BottomRight => CursorIcon::ResizeNwSe,
            Corner::TopRight | Corner::BottomLeft => CursorIcon::ResizeNeSw,
        }
    }

    /// Le coin bouge l'origine de l'élément (gauche ou haut) : à reporter sur sa position.
    pub fn moves_origin(self) -> (bool, bool) {
        (matches!(self, Corner::TopLeft | Corner::BottomLeft), matches!(self, Corner::TopLeft | Corner::TopRight))
    }
}

/// Geste en cours sur une poignée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resize {
    pub corner: Corner,
    /// Déplacement de la souris pendant cette image (px écran).
    pub delta: Vec2,
    /// Le bouton vient d'être relâché (fin du geste : l'application peut caler sur la grille).
    pub released: bool,
}

/// Poignées aux quatre coins de `rect` (carrés de [`HANDLE`], fond `paper`, contour teal).
/// Renvoie le geste en cours sur l'une d'elles.
pub fn resize_handles(ui: &mut Ui, id: egui::Id, rect: Rect) -> Option<Resize> {
    let mut out = None;
    for corner in Corner::ALL {
        let c = corner.pos(rect);
        let r = ui.interact(Rect::from_center_size(c, Vec2::splat(HANDLE + 6.0)), id.with(corner), Sense::drag());
        let hot = r.hovered() || r.dragged();
        let p = ui.painter();
        let square = Rect::from_center_size(c, Vec2::splat(if hot { HANDLE + 2.0 } else { HANDLE }));
        p.rect(square, radius(1.5), t::PAPER, Stroke::new(1.5, t::ACCENT_TEAL), StrokeKind::Inside);
        let r = r.on_hover_cursor(corner.cursor());
        if r.dragged() || r.drag_stopped() {
            ui.ctx().set_cursor_icon(corner.cursor());
            out = Some(Resize { corner, delta: r.drag_delta(), released: r.drag_stopped() });
        }
    }
    out
}

/// Bulle de mesure à côté du pointeur pendant un geste (« 120 × 60 », « x 16 · y 48 »).
pub fn measure_tip(painter: &Painter, at: Pos2, text: &str) {
    let g = painter.layout_no_wrap(text.to_string(), Text::MonoSmall.font(), t::TEXT_PRIMARY);
    let r = Rect::from_min_size(at + Vec2::new(14.0, 14.0), g.size() + Vec2::new(12.0, 6.0));
    painter.rect_filled(r, radius(t::RADIUS_MD), t::BG_RAISED);
    painter.galley(r.min + Vec2::new(6.0, 3.0), g, t::TEXT_PRIMARY);
}

// ── Dépôt de fichiers ───────────────────────────────────────────────────────

/// Cible d'un fichier glissé au-dessus de la feuille : fond teal léger et contour teal.
pub fn drop_target(painter: &Painter, rect: Rect) {
    painter.rect(rect.expand(3.0), radius(t::RADIUS_MD), t::ACCENT_TEAL.gamma_multiply(0.12), Stroke::new(2.0, t::ACCENT_TEAL), StrokeKind::Outside);
}

/// Des fichiers sont glissés au-dessus de la fenêtre.
pub fn files_hovered(ctx: &egui::Context) -> bool {
    ctx.input(|i| !i.raw.hovered_files.is_empty())
}

/// Position du pointeur pendant un glisser-déposer de fichiers depuis le système, en
/// points de la fenêtre. Sous Windows, la fenêtre ne reçoit pas les mouvements de la
/// souris pendant ce geste : la position est lue au système (curseur, puis coin de la zone
/// cliente). Ailleurs, dernière position connue.
pub fn file_drag_pointer(ctx: &egui::Context) -> Option<Pos2> {
    #[cfg(windows)]
    {
        let inner = ctx.input(|i| i.viewport().inner_rect)?;
        let mut pt = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
        // SAFETY : lecture de la position du curseur dans une structure locale.
        if unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut pt) } != 0 {
            let ppp = ctx.pixels_per_point();
            return Some(Pos2::new(pt.x as f32 / ppp - inner.min.x, pt.y as f32 / ppp - inner.min.y));
        }
    }
    ctx.input(|i| i.pointer.latest_pos())
}

// ── Apparence (clic droit) ──────────────────────────────────────────────────

/// Textes du menu d'apparence (traduits par l'application).
pub struct AppearanceTexts<'a> {
    pub color: &'a str,
    pub reset: &'a str,
    pub opacity: &'a str,
}

/// Contenu d'un menu « Apparence » : couleur (avec retour à la couleur par défaut quand
/// `color` peut être vide) et opacité de 10 à 100 %. Renvoie `true` si quelque chose a
/// changé. `default` : couleur affichée quand aucune n'est choisie.
pub fn appearance_menu(ui: &mut Ui, color: &mut Option<[u8; 3]>, default: [u8; 3], opacity: &mut u8, texts: &AppearanceTexts) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(Text::Label.rich(texts.color).color(t::TEXT_SECONDARY));
        let mut c = color.unwrap_or(default);
        if egui::color_picker::color_edit_button_srgb(ui, &mut c).changed() {
            *color = Some(c);
            changed = true;
        }
        if color.is_some() && crate::widgets::icon_button(ui, crate::icons::phosphor::ARROW_COUNTER_CLOCKWISE, texts.reset).clicked() {
            *color = None;
            changed = true;
        }
    });
    ui.horizontal(|ui| {
        ui.label(Text::Label.rich(texts.opacity).color(t::TEXT_SECONDARY));
        changed |= ui.add(egui::Slider::new(opacity, 10..=100).suffix(" %")).changed();
    });
    changed
}

/// Pastille de couleur (aperçu dans une liste ou un menu).
pub fn swatch(ui: &mut Ui, color: Color32) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
    ui.painter().rect(rect, radius(3.0), color, Stroke::new(1.0, t::BORDER_STRONG), StrokeKind::Inside);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_rounds_to_the_nearest_step() {
        assert_eq!(snap(13.0, 8.0), 16.0);
        assert_eq!(snap(11.9, 8.0), 8.0);
        assert_eq!(snap(-3.0, 8.0), 0.0);
        assert_eq!(snap(5.0, 0.0), 5.0);
    }

    #[test]
    fn corners_know_their_direction() {
        let r = Rect::from_min_max(Pos2::new(10.0, 20.0), Pos2::new(110.0, 70.0));
        assert_eq!(Corner::BottomRight.pos(r), Pos2::new(110.0, 70.0));
        assert_eq!(Corner::TopLeft.sign(), Vec2::new(-1.0, -1.0));
        assert_eq!(Corner::TopRight.moves_origin(), (false, true));
        assert_eq!(Corner::BottomLeft.cursor(), CursorIcon::ResizeNeSw);
    }

    #[test]
    fn handles_report_a_drag_on_the_grabbed_corner() {
        // Simulation : appui sur le coin bas droit puis glissé de (12, 5).
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let rect = Rect::from_min_max(Pos2::new(40.0, 40.0), Pos2::new(140.0, 90.0));
        let mut seen = None;
        let frames: [(Pos2, bool); 4] = [(Pos2::new(140.0, 90.0), false), (Pos2::new(140.0, 90.0), true), (Pos2::new(146.0, 93.0), true), (Pos2::new(152.0, 95.0), true)];
        for (pos, down) in frames {
            let mut input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), ..Default::default() };
            input.events.push(egui::Event::PointerMoved(pos));
            if down {
                input.events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    if let Some(r) = resize_handles(ui, egui::Id::new("h"), rect) {
                        seen = Some(r.corner);
                    }
                });
            });
        }
        assert_eq!(seen, Some(Corner::BottomRight));
    }
}
