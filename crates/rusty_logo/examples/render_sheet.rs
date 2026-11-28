//! Rend des planches PNG des animations, image par image, pour vérifier visuellement
//! que le calcul correspond à la charte (même `Frame` que le rendu egui).
//!
//! cargo run --example render_sheet -- <dossier_de_sortie>

use rusty_logo::anim::Frame;
use rusty_logo::{Logo, LogoAnim};
use tiny_skia::*;

const S: f32 = 120.0; // taille du logo en pixels
const CELL_W: f32 = 150.0;
const CELL_H: f32 = 200.0;

#[path = "shared/raster.rs"]
mod raster;

fn draw(pm: &mut Pixmap, ox: f32, oy: f32, f: &Frame) {
    raster::draw(pm, ox, oy, S, f);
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
