//! Rend des planches PNG des animations, image par image, pour vérifier visuellement
//! que le calcul correspond à la charte (même `Frame` que le rendu egui).
//!
//! cargo run --example render_sheet -- <dossier_de_sortie>

use rusty_logo::anim::{eye_outline, r_outline_prefix, transform, Frame};
use rusty_logo::geometry::*;
use rusty_logo::{colors, Logo, LogoAnim};
use tiny_skia::*;

const S: f32 = 120.0; // taille du logo en pixels
const CELL_W: f32 = 150.0;
const CELL_H: f32 = 200.0;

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
fn draw(pm: &mut Pixmap, ox: f32, oy: f32, f: &Frame) {
    let k = S / 96.0;
    let map = |p: [f32; 2]| {
        let q = transform(f, p);
        (ox + q[0] * k, oy + q[1] * k)
    };
    let id = Transform::identity();
    let op = f.opacity;
    if let Some(s) = f.shadow {
        let (rx, ry) = (28.0 * k * s.scale_x, 4.0 * k);
        let cx = ox + 48.0 * k;
        let cy = oy + S + 6.0 * k;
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

fn sheet(name: &str, frames: &[(String, Frame)], out: &std::path::Path) {
    let cols = frames.len() as u32;
    let mut pm = Pixmap::new((CELL_W * cols as f32) as u32, CELL_H as u32).unwrap();
    pm.fill(Color::from_rgba8(0x0b, 0x11, 0x20, 0xff));
    for (i, (_, f)) in frames.iter().enumerate() {
        let ox = i as f32 * CELL_W + (CELL_W - S) / 2.0;
        let oy = CELL_H - S - 28.0;
        draw(&mut pm, ox, oy, f);
    }
    pm.save_png(out.join(format!("{name}.png"))).unwrap();
    let labels: Vec<&str> = frames.iter().map(|(l, _)| l.as_str()).collect();
    println!("{name}: {}", labels.join(" | "));
}

/// Images successives d'une grille animée (toutes les animations en cours), pour un GIF d'aperçu.
fn grid_frames(out: &std::path::Path) {
    let anims = [LogoAnim::Orbit, LogoAnim::Launch, LogoAnim::UpdatePending, LogoAnim::OpenFile, LogoAnim::Encrypt, LogoAnim::Decrypt, LogoAnim::Loading, LogoAnim::Scan];
    let mut logos: Vec<Logo> = anims.iter().map(|a| {
        let mut l = Logo::new(*a);
        if *a == LogoAnim::Launch { l.loop_launch = true; l.play_launch(0.0); }
        else if *a != LogoAnim::UpdatePending { l.start(0.0); }
        l
    }).collect();
    let fps = 25.0;
    for i in 0..(7.2 * fps) as usize {
        let t = i as f64 / fps;
        let mut pm = Pixmap::new((CELL_W * 4.0) as u32, (CELL_H * 2.0) as u32).unwrap();
        pm.fill(Color::from_rgba8(0x0b, 0x11, 0x20, 0xff));
        for (j, l) in logos.iter_mut().enumerate() {
            let ox = (j % 4) as f32 * CELL_W + (CELL_W - S) / 2.0;
            let oy = (j / 4) as f32 * CELL_H + CELL_H - S - 28.0;
            draw(&mut pm, ox, oy, &l.frame(t));
        }
        pm.save_png(out.join(format!("f{i:04}.png"))).unwrap();
    }
}

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "sheets".into()));
    std::fs::create_dir_all(&out).unwrap();
    if std::env::args().nth(2).as_deref() == Some("frames") {
        grid_frames(&out);
        return;
    }

    // Animations pendant un traitement (statut En cours), 8 instants répartis sur un cycle.
    let cases: [(LogoAnim, f64, &str); 7] = [
        (LogoAnim::Orbit, 1.4, "A_orbite"),
        (LogoAnim::OpenFile, 0.9, "D_ouverture_fichier"),
        (LogoAnim::Encrypt, 0.9, "E1_chiffrement"),
        (LogoAnim::Decrypt, 3.6, "E2_dechiffrement"),
        (LogoAnim::Loading, 2.4, "F_chargement"),
        (LogoAnim::Scan, 1.6, "G_scan"),
        (LogoAnim::UpdatePending, 7.2, "C_maj_en_attente"),
    ];
    for (anim, period, name) in cases {
        let mut logo = Logo::new(anim);
        if anim != LogoAnim::UpdatePending {
            logo.start(0.0);
        }
        let frames: Vec<(String, Frame)> = (0..8)
            .map(|i| {
                let t = period * i as f64 / 8.0;
                (format!("t={t:.2}s"), logo.frame(t))
            })
            .collect();
        sheet(name, &frames, &out);
    }

    // B : ouverture du logiciel, jouée une fois sur 3 s.
    let mut logo = Logo::new(LogoAnim::Static);
    logo.play_launch(0.0);
    let frames: Vec<(String, Frame)> = [0.3, 0.9, 1.5, 1.8, 2.1, 2.3, 2.5, 3.2]
        .iter()
        .map(|t| (format!("t={t:.1}s"), logo.frame(*t)))
        .collect();
    sheet("B_ouverture_logiciel", &frames, &out);

    // Statuts du point : repos, en cours, réussi, erreur, puis E1 qui ouvre l'œil à la fin.
    let mut frames = Vec::new();
    let mut l = Logo::new(LogoAnim::Static);
    frames.push(("repos".to_string(), l.frame(0.0)));
    l.start(0.0);
    frames.push(("en cours".to_string(), l.frame(0.8)));
    l.finish(true, 1.0);
    frames.push(("reussi (pop)".to_string(), l.frame(1.3)));
    frames.push(("reussi".to_string(), l.frame(2.0)));
    let mut e = Logo::new(LogoAnim::Static);
    e.finish(false, 0.0);
    frames.push(("erreur (tremble)".to_string(), e.frame(0.06)));
    frames.push(("erreur".to_string(), e.frame(1.0)));
    let mut c = Logo::new(LogoAnim::Encrypt);
    c.start(0.0);
    c.finish(true, 2.0);
    frames.push(("E1 fin 0.1s".to_string(), c.frame(2.1)));
    frames.push(("E1 ouvert".to_string(), c.frame(2.4)));
    sheet("statuts", &frames, &out);
}
