//! Rendu des icônes d'application (charte, section 10).
//!
//! Usage : `icon_render <app.svg> <app-small.svg> <dossier_sortie>`
//! Aperçu : `icon_render --sheet <planche.svg> <sortie.png>`.
//! Produit `logo-app-{16,24,32,48,64,128,256,512}.png` et `icon.ico` (16 à 256 px).
//! 16 et 24 px viennent de la version simplifiée : réduire la grande version
//! ferait fondre les détails fins (un trait de 3/48 fait 1 px à 16 px).

use resvg::{tiny_skia, usvg};
use std::path::Path;

const SMALL: [u32; 2] = [16, 24];
const FULL: [u32; 6] = [32, 48, 64, 128, 256, 512];
const ICO_MAX: u32 = 256;

fn load(path: &str) -> usvg::Tree {
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("lecture de {path} : {e}"));
    usvg::Tree::from_data(&data, &usvg::Options::default()).unwrap_or_else(|e| panic!("SVG invalide {path} : {e}"))
}

fn render(tree: &usvg::Tree, size: u32) -> tiny_skia::Pixmap {
    let mut pixmap = tiny_skia::Pixmap::new(size, size).expect("taille de rendu");
    let scale = size as f32 / tree.size().width();
    resvg::render(tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // Planche d'aperçu : `icon_render --sheet <planche.svg> <sortie.png>`, rendu à taille réelle.
    if args.len() == 4 && args[1] == "--sheet" {
        let tree = load(&args[2]);
        let (w, h) = (tree.size().width().ceil() as u32, tree.size().height().ceil() as u32);
        let mut pixmap = tiny_skia::Pixmap::new(w, h).expect("taille de planche");
        resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());
        pixmap.save_png(&args[3]).expect("écriture de la planche");
        return;
    }
    if args.len() != 4 {
        eprintln!("usage : icon_render <app.svg> <app-small.svg> <dossier_sortie>");
        std::process::exit(2);
    }
    let (full, small, out) = (load(&args[1]), load(&args[2]), Path::new(&args[3]));
    std::fs::create_dir_all(out).expect("création du dossier de sortie");

    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for (tree, sizes) in [(&small, &SMALL[..]), (&full, &FULL[..])] {
        for &size in sizes {
            let pixmap = render(tree, size);
            pixmap.save_png(out.join(format!("logo-app-{size}.png"))).expect("écriture PNG");
            if size <= ICO_MAX {
                // tiny-skia travaille en alpha prémultiplié ; l'ICO attend du RGBA droit.
                let rgba: Vec<u8> = pixmap.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
                let image = ico::IconImage::from_rgba_data(size, size, rgba);
                icon_dir.add_entry(ico::IconDirEntry::encode(&image).expect("encodage ICO"));
            }
        }
    }
    let mut file = std::fs::File::create(out.join("icon.ico")).expect("création de icon.ico");
    icon_dir.write(&mut file).expect("écriture de icon.ico");
}
