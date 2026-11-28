//! Dessin d'une image du logo avec tiny-skia (même logique que `rusty_logo::ui::paint_frame`),
//! partagé par les exemples `render_sheet` et `render_icons`.

use rusty_logo::anim::{eye_outline, r_outline_prefix, transform, Frame};
use rusty_logo::colors;
use rusty_logo::geometry::*;
use tiny_skia::*;


fn paint(c: [u8; 4], a: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c[0], c[1], c[2], (c[3] as f32 * a.clamp(0.0, 1.0)) as u8);
    p.anti_alias = true;
    p
}

fn poly(pts: &[[f32; 2]], close: bool, map: &dyn Fn([f32; 2]) -> (f32, f32)) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    for (i, p) in pts.iter().enumerate() {
        let (x, y) = map(*p);
        if i == 0 { pb.move_to(x, y) } else { pb.line_to(x, y) }
    }
    if close { pb.close(); }
    pb.finish()
}

fn rounded_rect(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> tiny_skia::Path {
    let mut pb = PathBuilder::new();
    pb.move_to(x0 + r, y0);
    pb.line_to(x1 - r, y0);
    pb.quad_to(x1, y0, x1, y0 + r);
    pb.line_to(x1, y1 - r);
    pb.quad_to(x1, y1, x1 - r, y1);
    pb.line_to(x0 + r, y1);
    pb.quad_to(x0, y1, x0, y1 - r);
    pb.line_to(x0, y0 + r);
    pb.quad_to(x0, y0, x0 + r, y0);
    pb.close();
    pb.finish().unwrap()
}

/// Même logique de dessin que `rusty_logo::ui::paint_frame`.
pub fn draw(pm: &mut Pixmap, ox: f32, oy: f32, size: f32, f: &Frame) {
    let k = size / 96.0;
    let map = |p: [f32; 2]| {
        let q = transform(f, p);
        (ox + q[0] * k, oy + q[1] * k)
    };
    let id = Transform::identity();
    let op = f.opacity;
    if let Some(s) = f.shadow {
        let (rx, ry) = (28.0 * k * s.scale_x, 4.0 * k);
        let cx = ox + 48.0 * k;
        let cy = oy + size + 6.0 * k;
        if let Some(r) = Rect::from_xywh(cx - rx, cy - ry, 2.0 * rx, 2.0 * ry) {
            let p = PathBuilder::from_oval(r).unwrap();
            pm.fill_path(&p, &paint(colors::SHADOW, s.alpha * op), FillRule::Winding, id, None);
        }
    }
    let (x0, y0) = map([0.0, 0.0]);
    let (x1, y1) = map([96.0, 96.0]);
    let r = BG_RADIUS * k * f.body_scale[0].min(f.body_scale[1]);
    pm.fill_path(&rounded_rect(x0, y0, x1, y1, r), &paint(colors::BG_PANEL, op), FillRule::Winding, id, None);
    if f.r_fill > 0.0 {
        let p = poly(&R_OUTLINE, true, &map).unwrap();
        pm.fill_path(&p, &paint(colors::ACCENT_RUST, f.r_fill * op), FillRule::Winding, id, None);
    }
    if let Some(frac) = f.r_stroke {
        if let Some(p) = poly(&r_outline_prefix(frac), false, &map) {
            let st = Stroke { width: 2.0 * k, line_join: LineJoin::Round, line_cap: LineCap::Round, ..Default::default() };
            pm.stroke_path(&p, &paint(colors::ACCENT_RUST, op), &st, id, None);
        }
    }
    if f.eye_alpha > 0.0 {
        let eye = eye_outline(f.eye_open);
        let ep = poly(&eye, true, &map).unwrap();
        pm.fill_path(&ep, &paint(colors::STATUS_IDLE, f.eye_alpha * op), FillRule::Winding, id, None);
        if let (Some(off), true) = (f.pupil, f.eye_open > 0.3) {
            let mut mask = Mask::new(pm.width(), pm.height()).unwrap();
            mask.fill_path(&ep, FillRule::Winding, true, id);
            let (cx, cy) = map([EYE_CENTER[0] + off[0], EYE_CENTER[1] + off[1] * f.eye_open]);
            let c = PathBuilder::from_circle(cx, cy, PUPIL_RADIUS * k * f.body_scale[0]).unwrap();
            pm.fill_path(&c, &paint(colors::PUPIL, f.eye_alpha * op), FillRule::Winding, id, Some(&mask));
        }
    }
    if let Some(d) = f.dot {
        let (cx, cy) = map(d.center);
        if let Some((r, a)) = d.halo {
            let c = PathBuilder::from_circle(cx, cy, r * k).unwrap();
            pm.fill_path(&c, &paint(d.color, a * op), FillRule::Winding, id, None);
        }
        let c = PathBuilder::from_circle(cx, cy, d.radius * k).unwrap();
        pm.fill_path(&c, &paint(d.color, op), FillRule::Winding, id, None);
    }
}

