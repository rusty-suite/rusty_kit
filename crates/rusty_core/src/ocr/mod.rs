//! Reconnaissance de texte (OCR) dans une image : mots et lignes, positions en fractions
//! de l'image (origine en haut à gauche).
//!
//! Partagé par les programmes de la suite (rusty_pdf : PDF numérisés ; rusty_photo : texte
//! des images et injections de prompt). Le moteur dépend du système : sous Windows, l'OCR
//! intégré (Windows.Media.Ocr, aucune installation, aucun programme lancé) ; ailleurs,
//! `recognize` répond `UNAVAILABLE` tant qu'aucun moteur n'y est branché (point
//! d'extension : un module par système). L'image arrive en octets RGBA bruts : le kit ne
//! dépend d'aucune bibliothèque d'images.

#[cfg(windows)]
mod winrt;

/// Message renvoyé quand aucun moteur n'est disponible sur ce système.
pub const UNAVAILABLE: &str = "ocr_unavailable";

/// Mot reconnu ; `rect` = [x, y, largeur, hauteur] en fractions de l'image.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub rect: [f32; 4],
}

/// Ligne reconnue : ses mots, dans l'ordre de lecture.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub words: Vec<Word>,
}

impl Line {
    /// Texte de la ligne, mots séparés par une espace.
    pub fn text(&self) -> String {
        self.words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ")
    }

    /// Rectangle englobant (fractions de l'image).
    pub fn rect(&self) -> [f32; 4] {
        bounds(self.words.iter().map(|w| w.rect))
    }
}

/// Rectangle englobant d'une suite de rectangles [x, y, l, h] (vide : tout à zéro).
pub fn bounds(rects: impl Iterator<Item = [f32; 4]>) -> [f32; 4] {
    let mut b: Option<[f32; 4]> = None;
    for r in rects {
        b = Some(match b {
            None => r,
            Some(a) => {
                let (x0, y0) = (a[0].min(r[0]), a[1].min(r[1]));
                let (x1, y1) = ((a[0] + a[2]).max(r[0] + r[2]), (a[1] + a[3]).max(r[1] + r[3]));
                [x0, y0, x1 - x0, y1 - y0]
            }
        });
    }
    b.unwrap_or_default()
}

/// Un moteur d'OCR est-il disponible sur ce système ?
pub fn available() -> bool {
    #[cfg(windows)]
    {
        winrt::available()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Plus grand côté d'image accepté par le moteur (au-delà, l'image est à réduire avant).
pub fn max_dimension() -> u32 {
    #[cfg(windows)]
    {
        winrt::max_dimension()
    }
    #[cfg(not(windows))]
    {
        4096
    }
}

/// Reconnaît le texte d'une image `w` × `h` en RGBA (4 octets par pixel). Appel
/// bloquant : à faire hors du fil d'affichage.
pub fn recognize(w: u32, h: u32, rgba: &[u8]) -> Result<Vec<Line>, String> {
    if w == 0 || h == 0 || rgba.len() < (w as usize) * (h as usize) * 4 {
        return Ok(vec![]);
    }
    #[cfg(windows)]
    {
        winrt::recognize(w, h, rgba)
    }
    #[cfg(not(windows))]
    {
        Err(UNAVAILABLE.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_text_and_bounds() {
        let l = Line { words: vec![Word { text: "Hello".into(), rect: [0.1, 0.2, 0.1, 0.05] }, Word { text: "world".into(), rect: [0.25, 0.19, 0.1, 0.06] }] };
        assert_eq!(l.text(), "Hello world");
        let r = l.rect();
        assert!((r[0] - 0.1).abs() < 1e-6 && (r[1] - 0.19).abs() < 1e-6);
        assert_eq!(bounds(std::iter::empty()), [0.0; 4]);
    }

    #[test]
    fn empty_or_short_buffers_give_nothing() {
        assert_eq!(recognize(0, 0, &[]).unwrap(), vec![]);
        assert_eq!(recognize(10, 10, &[0; 8]).unwrap(), vec![]);
    }
}
