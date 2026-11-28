//! Génère les icônes PNG du logo (fond transparent) pour les applications et le site :
//! `logo-official-<taille>.png` (point teal) et `logo-app-<taille>.png` (point blanc).
//!
//! cargo run -p rusty_logo --example render_icons -- <dossier_de_sortie>

use rusty_logo::{colors, Logo, LogoAnim};
use tiny_skia::Pixmap;

#[path = "shared/raster.rs"]
mod raster;

/// Tailles usuelles : icônes Windows (16 à 256), barre des tâches Linux, site (512).
const SIZES: [u32; 9] = [16, 24, 32, 48, 64, 128, 256, 512, 1024];

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "icons".into()));
    std::fs::create_dir_all(&out).unwrap();
    for (name, dot) in [("logo-official", colors::ACCENT_TEAL), ("logo-app", colors::STATUS_IDLE)] {
        // Logo fixe au repos ; le logo officiel a le point teal (charte, Logo).
        let mut frame = Logo::new(LogoAnim::Static).frame(0.0);
        if let Some(d) = frame.dot.as_mut() {
            d.color = dot;
        }
        for size in SIZES {
            let mut pm = Pixmap::new(size, size).unwrap();
            raster::draw(&mut pm, 0.0, 0.0, size as f32, &frame);
            let path = out.join(format!("{name}-{size}.png"));
            pm.save_png(&path).unwrap();
        }
        println!("{name} : {} tailles", SIZES.len());
    }
}
