//! Rendu egui du logo animé (fonctionnalité `egui`).

use crate::anim::{eye_outline, r_outline_prefix, transform, Frame};
use crate::geometry::*;
use crate::{colors, Logo};
use egui::{epaint::Mesh, Color32, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

/// Hauteur réservée au-dessus du logo pour le saut, en unités du logo.
const JUMP_SPACE: f32 = 40.0;
/// Hauteur réservée sous le logo pour l'ombre, en unités du logo.
const SHADOW_SPACE: f32 = 12.0;

fn col(c: [u8; 4], alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (c[3] as f32 * alpha.clamp(0.0, 1.0)) as u8)
}

/// Affiche le logo animé de `size` points de côté et met à jour son état.
///
/// Les animations qui rebondissent réservent de la place au-dessus (saut) et en dessous (ombre).
pub fn logo(ui: &mut Ui, logo: &mut Logo, size: f32) -> Response {
    let now = ui.input(|i| i.time);
    logo.tick(now);
    let k = size / 96.0;
    let (top, bottom) = if logo.anim().bounces() { (JUMP_SPACE * k, SHADOW_SPACE * k) } else { (0.0, 0.0) };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(size, size + top + bottom), Sense::hover());
    if ui.is_rect_visible(rect) {
        let base = Rect::from_min_size(rect.min + Vec2::new(0.0, top), Vec2::splat(size));
        let frame = logo.frame(now);
        paint_frame(ui.painter(), base, &frame);
        if frame.needs_repaint {
            ui.ctx().request_repaint();
        }
    }
    response
}

/// Dessine une image du logo dans `base` (carré du logo, sans la place du saut et de l'ombre).
pub fn paint_frame(painter: &egui::Painter, base: Rect, f: &Frame) {
    let k = base.width() / 96.0;
    let to_screen = |p: [f32; 2]| -> Pos2 {
        let q = transform(f, p);
        Pos2::new(base.min.x + q[0] * k, base.min.y + q[1] * k)
    };
    let op = f.opacity;

    // Ombre au sol.
    if let Some(s) = f.shadow {
        let c = Pos2::new(base.center().x, base.max.y + 6.0 * k);
        let (rx, ry) = (28.0 * k * s.scale_x, 4.0 * k);
        let pts: Vec<Pos2> = (0..32)
            .map(|i| {
                let a = i as f32 / 32.0 * std::f32::consts::TAU;
                Pos2::new(c.x + rx * a.cos(), c.y + ry * a.sin())
            })
            .collect();
        painter.add(Shape::convex_polygon(pts, col(colors::SHADOW, s.alpha * op), Stroke::NONE));
    }

    // Fond arrondi.
    let bg = Rect::from_two_pos(to_screen([0.0, 0.0]), to_screen([BG_SIZE, BG_SIZE]));
    let radius = (BG_RADIUS * k * f.body_scale[0].min(f.body_scale[1])).round().clamp(0.0, 255.0) as u8;
    painter.rect_filled(bg, egui::CornerRadius::same(radius), col(colors::BG_PANEL, op));

    // Remplissage du R (maillage précalculé).
    if f.r_fill > 0.0 {
        let c = col(colors::ACCENT_RUST, f.r_fill * op);
        let mut mesh = Mesh::default();
        for p in R_OUTLINE.iter() {
            mesh.colored_vertex(to_screen(*p), c);
        }
        for t in R_TRIANGLES.iter() {
            mesh.add_triangle(t[0] as u32, t[1] as u32, t[2] as u32);
        }
        painter.add(Shape::mesh(mesh));
    }

    // Tracé progressif du contour du R.
    if let Some(frac) = f.r_stroke {
        let pts: Vec<Pos2> = r_outline_prefix(frac).into_iter().map(to_screen).collect();
        painter.add(Shape::line(pts, Stroke::new(2.0 * k, col(colors::ACCENT_RUST, op))));
    }

    // Œil (partie blanche du R) et pupille.
    if f.eye_alpha > 0.0 {
        let eye: Vec<Pos2> = eye_outline(f.eye_open).into_iter().map(to_screen).collect();
        let eye_rect = Rect::from_points(&eye);
        painter.add(Shape::convex_polygon(eye, col(colors::STATUS_IDLE, f.eye_alpha * op), Stroke::NONE));
        if let Some(off) = f.pupil
            && f.eye_open > 0.3 {
                let c = to_screen([EYE_CENTER[0] + off[0], EYE_CENTER[1] + off[1] * f.eye_open]);
                painter.with_clip_rect(eye_rect).circle_filled(c, PUPIL_RADIUS * k * f.body_scale[0], col(colors::PUPIL, f.eye_alpha * op));
            }
    }

    // Point de statut et halo.
    if let Some(d) = f.dot {
        let c = to_screen(d.center);
        if let Some((r, a)) = d.halo {
            painter.circle_filled(c, r * k, col(d.color, a * op));
        }
        painter.circle_filled(c, d.radius * k, col(d.color, op));
    }
}
