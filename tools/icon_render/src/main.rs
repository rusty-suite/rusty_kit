//! Rendu des icônes d'application (charte, section 10).
//!
//! Usage : `icon_render <app.svg> <app-small.svg> <dossier_sortie>`
//! Aperçu : `icon_render --sheet <planche.svg> <sortie.png>`.
//! Icône de document (fichiers d'un programme) :
//! `icon_render --document <pictogramme.svg> <LIBELLÉ> <dossier_sortie> <nom>` →
//! `doc-<nom>-{16..256}.png` et `doc-<nom>.ico`. Feuille sombre à coin plié (charte),
//! pictogramme du type au centre, libellé de l'extension en bas (32 px et plus) : on
//! reconnaît un fichier et non le programme, tout en voyant à quel programme il revient.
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

/// Pictogramme d'un SVG 48 × 48 : son contenu sans la balise `<svg>` ni le carré de
/// fond (premier `<rect>` pleine taille) des logos d'application.
fn pictogram(svg: &str) -> String {
    let start = svg.find('>').map_or(0, |i| i + 1);
    let end = svg.rfind("</svg>").unwrap_or(svg.len());
    let inner = &svg[start..end];
    match (inner.find("<rect"), inner.find("/>")) {
        (Some(r), Some(e)) if inner[r..].starts_with("<rect x=\"0.5\"") => format!("{}{}", &inner[..r], &inner[e + 2..]),
        _ => inner.to_string(),
    }
}

/// Couleur du trait du pictogramme (pour le libellé), sinon l'accent de la charte.
fn stroke_color(svg: &str) -> String {
    svg.match_indices("stroke=\"#")
        .map(|(i, _)| svg[i + 8..i + 15].to_string())
        .find(|c| c != "#263042")
        .unwrap_or_else(|| "#14b8a6".into())
}

/// SVG complet d'une icône de document. `small` : sans libellé, pictogramme plus grand.
fn document_svg(picto: &str, color: &str, label: &str, small: bool) -> String {
    let sheet = "<path d=\"M11 2.5h19l9.5 9.5v32a1.5 1.5 0 0 1-1.5 1.5H11a1.5 1.5 0 0 1-1.5-1.5V4A1.5 1.5 0 0 1 11 2.5z\" fill=\"#111827\" stroke=\"#263042\" stroke-width=\"1\"/>\
                 <path d=\"M30 2.5v8a1.5 1.5 0 0 0 1.5 1.5h8\" fill=\"#1a2333\" stroke=\"#263042\" stroke-width=\"1\"/>";
    let (tr, text) = if small {
        ("translate(10.5 12) scale(0.56)", String::new())
    } else {
        // Taille du libellé adaptée à sa longueur (la feuille fait ~29 unités de large).
        let font = (26.0 / (0.62 * label.chars().count().max(1) as f32)).min(6.6);
        (
            "translate(13 11) scale(0.46)",
            format!("<text x=\"24.5\" y=\"41.5\" font-size=\"{font:.2}\" font-weight=\"700\" font-family=\"Segoe UI, DejaVu Sans, Arial, sans-serif\" text-anchor=\"middle\" fill=\"{color}\">{label}</text>"),
        )
    };
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 48 48\">{sheet}<g transform=\"{tr}\">{picto}</g>{text}</svg>")
}

fn document(picto_path: &str, label: &str, out: &Path, name: &str) {
    let svg = std::fs::read_to_string(picto_path).unwrap_or_else(|e| panic!("lecture de {picto_path} : {e}"));
    let (picto, color) = (pictogram(&svg), stroke_color(&svg));
    let mut opt = usvg::Options::default();
    // Libellé : polices du système (Segoe UI sous Windows, DejaVu sous Linux).
    opt.fontdb_mut().load_system_fonts();
    std::fs::create_dir_all(out).expect("création du dossier de sortie");
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16u32, 24, 32, 48, 64, 128, 256] {
        let text = document_svg(&picto, &color, label, size < 32);
        let tree = usvg::Tree::from_str(&text, &opt).expect("SVG de document");
        let pixmap = render(&tree, size);
        pixmap.save_png(out.join(format!("doc-{name}-{size}.png"))).expect("écriture PNG");
        let rgba: Vec<u8> = pixmap.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
        icon_dir.add_entry(ico::IconDirEntry::encode(&ico::IconImage::from_rgba_data(size, size, rgba)).expect("encodage ICO"));
    }
    let mut file = std::fs::File::create(out.join(format!("doc-{name}.ico"))).expect("création de l'ICO");
    icon_dir.write(&mut file).expect("écriture de l'ICO");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 6 && args[1] == "--document" {
        document(&args[2], &args[3], Path::new(&args[4]), &args[5]);
        return;
    }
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
