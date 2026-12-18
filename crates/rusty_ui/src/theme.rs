//! Thème de la charte Rusty Suite appliqué à egui (charte, sections README et 07).
//!
//! C'est le seul endroit où les valeurs de `tokens.rs` sont traduites en réglages egui :
//! polices embarquées, styles de texte, couleurs et états des contrôles. Une application
//! appelle [`install`] une fois au démarrage, puis n'utilise que les composants.

use crate::tokens as t;
use egui::{
    epaint::Shadow, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Margin, Stroke, TextStyle, Visuals,
};
use std::sync::Arc;

/// Styles de texte de la charte (échelle typographique de `tokens.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    /// Titre de page (22 px, 700).
    Title,
    /// Nom de l'application dans l'en-tête (18 px, 700).
    AppName,
    /// Titre de section ou de fenêtre (16 px, 600).
    Heading,
    /// Texte courant (14 px, 400).
    Body,
    /// Texte courant en gras (14 px, 600) : titres de bannières, noms de fichiers.
    BodyStrong,
    /// Boutons, notifications, menu (13 px, 500).
    Label,
    /// Boutons principaux (13 px, 600).
    LabelStrong,
    /// Aides, métadonnées, barre d'état (12 px).
    Caption,
    /// Titres de groupes en majuscules (12 px, 600).
    Overline,
    /// Chemins, hash, IP, versions (13 px, JetBrains Mono).
    Mono,
    /// Journal détaillé, puces de version (11 px, JetBrains Mono).
    MonoSmall,
}

/// Familles de polices enregistrées : une famille par graisse d'Inter, car egui
/// n'interpole pas les graisses.
const INTER_500: &str = "inter-500";
const INTER_600: &str = "inter-600";
const INTER_700: &str = "inter-700";

fn family_for_weight(weight: u16) -> FontFamily {
    match weight {
        0..=450 => FontFamily::Proportional,
        451..=550 => FontFamily::Name(INTER_500.into()),
        551..=650 => FontFamily::Name(INTER_600.into()),
        _ => FontFamily::Name(INTER_700.into()),
    }
}

impl Text {
    /// Police egui correspondant au style.
    pub fn font(self) -> FontId {
        let (size, weight, mono) = match self {
            Text::Title => (t::FONT_TITLE_SIZE, t::FONT_TITLE_WEIGHT, false),
            // Nom de l'application : style « title » réduit à 18 px (charte, 01).
            Text::AppName => (18.0, t::FONT_TITLE_WEIGHT, false),
            Text::Heading => (t::FONT_HEADING_SIZE, t::FONT_HEADING_WEIGHT, false),
            Text::Body => (t::FONT_BODY_SIZE, t::FONT_BODY_WEIGHT, false),
            Text::BodyStrong => (t::FONT_BODY_SIZE, 600, false),
            Text::Label => (t::FONT_LABEL_SIZE, t::FONT_LABEL_WEIGHT, false),
            Text::LabelStrong => (t::FONT_LABEL_SIZE, 600, false),
            Text::Caption => (t::FONT_CAPTION_SIZE, t::FONT_CAPTION_WEIGHT, false),
            Text::Overline => (t::FONT_OVERLINE_SIZE, t::FONT_OVERLINE_WEIGHT, false),
            Text::Mono => (t::FONT_MONO_SIZE, t::FONT_MONO_WEIGHT, true),
            Text::MonoSmall => (t::FONT_MONO_SMALL_SIZE, t::FONT_MONO_SMALL_WEIGHT, true),
        };
        let family = if mono { FontFamily::Monospace } else { family_for_weight(weight) };
        FontId::new(size, family)
    }

    /// Texte enrichi dans ce style (couleur à préciser par l'appelant si besoin).
    pub fn rich(self, text: impl Into<String>) -> egui::RichText {
        let text: String = text.into();
        // Overline : majuscules (l'interlettrage 0,08 em n'existe pas dans egui).
        let text = if self == Text::Overline { text.to_uppercase() } else { text };
        egui::RichText::new(text).font(self.font())
    }
}

/// Rayon egui depuis un token (en points).
pub fn radius(r: f32) -> CornerRadius {
    CornerRadius::same(r.min(255.0) as u8)
}

/// Marge egui uniforme depuis un token d'espacement.
pub fn margin(m: f32) -> Margin {
    Margin::same(m as i8)
}

/// Marge egui horizontale / verticale.
pub fn margin_xy(x: f32, y: f32) -> Margin {
    Margin::symmetric(x as i8, y as i8)
}

/// Couleur noire avec l'opacité donnée (ombres, voile des dialogues).
pub fn black(alpha: f32) -> Color32 {
    Color32::from_black_alpha((alpha.clamp(0.0, 1.0) * 255.0) as u8)
}

fn shadow(y: f32, blur: f32, alpha: f32) -> Shadow {
    Shadow { offset: [0, y as i8], blur: blur.min(255.0) as u8, spread: 0, color: black(alpha) }
}

/// Enregistre les polices embarquées (Inter, JetBrains Mono, icônes Phosphor).
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add("inter-400", include_bytes!("../fonts/Inter-Regular.ttf"));
    add(INTER_500, include_bytes!("../fonts/Inter-Medium.ttf"));
    add(INTER_600, include_bytes!("../fonts/Inter-SemiBold.ttf"));
    add(INTER_700, include_bytes!("../fonts/Inter-Bold.ttf"));
    add("jetbrains-mono", include_bytes!("../fonts/JetBrainsMono-Regular.ttf"));

    // Icônes Phosphor (charte : style Phosphor Regular), en repli des familles.
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    let phosphor = "phosphor".to_owned();
    let egui_fallbacks: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|f| f != "inter-400")
        .collect();

    let chain = |primary: &str| {
        let mut v = vec![primary.to_owned()];
        // Les polices par défaut d'egui (dont Phosphor et les emoji) restent en repli
        // pour les caractères absents d'Inter.
        v.extend(egui_fallbacks.iter().cloned());
        if !v.contains(&phosphor) {
            v.push(phosphor.clone());
        }
        v
    };
    fonts.families.insert(FontFamily::Proportional, chain("inter-400"));
    for name in [INTER_500, INTER_600, INTER_700] {
        fonts.families.insert(FontFamily::Name(name.into()), chain(name));
    }
    fonts.families.insert(FontFamily::Monospace, chain("jetbrains-mono"));
    fonts.families.insert(FontFamily::Name(crate::icons::ICON_FAMILY.into()), vec![phosphor]);
    fonts
}

/// Applique la charte au contexte egui : polices, styles de texte, couleurs, espacements.
/// Polices de l'interface, pour les programmes qui dessinent du texte eux-mêmes (calques
/// de texte de rusty_photo) : même rendu que l'interface, sans dépendre des polices du
/// système.
pub const FONT_REGULAR: &[u8] = include_bytes!("../fonts/Inter-Regular.ttf");
pub const FONT_BOLD: &[u8] = include_bytes!("../fonts/Inter-Bold.ttf");

pub fn install(ctx: &Context) {
    ctx.set_fonts(fonts());
    // Thème unique sombre (charte) : on ne suit pas le thème clair du système.
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.visuals = visuals();
        use TextStyle::*;
        style.text_styles = [
            (Heading, Text::Heading.font()),
            (Body, Text::Body.font()),
            (Button, Text::Label.font()),
            (Small, Text::Caption.font()),
            (Monospace, Text::Mono.font()),
        ]
        .into();
        let s = &mut style.spacing;
        s.item_spacing = egui::vec2(t::SPACE_2, t::SPACE_2);
        s.button_padding = egui::vec2(t::SPACE_3, (t::CONTROL_HEIGHT - t::FONT_LABEL_LINE) / 2.0);
        s.interact_size = egui::vec2(t::BUTTON_MIN_WIDTH, t::CONTROL_HEIGHT);
        s.window_margin = margin(t::SPACE_4);
        s.menu_margin = margin(t::SPACE_2);
        s.indent = t::SPACE_4;
        // Transitions de contrôles : 0,18 à 0,2 s (charte, 04).
        style.animation_time = 0.18;
    });
}

/// Couleurs et états des contrôles, définis une seule fois (charte, 07).
pub fn visuals() -> Visuals {
    let mut v = Visuals::dark();
    v.override_text_color = None;
    v.panel_fill = t::BG_WINDOW;
    v.window_fill = t::BG_PANEL;
    v.window_stroke = Stroke::new(1.0, t::BORDER);
    v.window_corner_radius = radius(t::RADIUS_XL);
    v.window_shadow = shadow(t::SHADOW_DIALOG_Y, t::SHADOW_DIALOG_BLUR, t::SHADOW_DIALOG_ALPHA);
    v.popup_shadow = shadow(t::SHADOW_TOAST_Y, t::SHADOW_TOAST_BLUR, t::SHADOW_TOAST_ALPHA);
    v.menu_corner_radius = radius(t::RADIUS_MD);
    v.extreme_bg_color = t::BG_INPUT;
    v.faint_bg_color = t::BG_PANEL;
    v.code_bg_color = t::BG_INPUT;
    v.hyperlink_color = t::ACCENT_TEAL_TEXT;
    v.warn_fg_color = t::WARNING;
    v.error_fg_color = t::DANGER_TEXT;
    v.selection.bg_fill = t::ACCENT_TEAL.gamma_multiply(0.35);
    // Anneau de focus et bordure des champs actifs : accent-teal (charte, Accessibilité).
    v.selection.stroke = Stroke::new(2.0, t::ACCENT_TEAL);
    v.text_cursor.stroke = Stroke::new(2.0, t::ACCENT_TEAL_TEXT);

    let r = radius(t::RADIUS_MD);
    let w = &mut v.widgets;
    // Non interactif (libellés, séparateurs).
    w.noninteractive.bg_fill = t::BG_PANEL;
    w.noninteractive.weak_bg_fill = t::BG_PANEL;
    w.noninteractive.bg_stroke = Stroke::new(1.0, t::BORDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0, t::TEXT_SECONDARY);
    w.noninteractive.corner_radius = r;
    // Repos : bouton secondaire.
    w.inactive.bg_fill = t::BG_RAISED;
    w.inactive.weak_bg_fill = t::BG_RAISED;
    w.inactive.bg_stroke = Stroke::new(1.0, t::BORDER_STRONG);
    w.inactive.fg_stroke = Stroke::new(1.0, t::TEXT_PRIMARY);
    w.inactive.corner_radius = r;
    w.inactive.expansion = 0.0;
    // Survol.
    w.hovered.bg_fill = t::BG_RAISED;
    w.hovered.weak_bg_fill = t::BG_RAISED;
    w.hovered.bg_stroke = Stroke::new(1.0, t::TEXT_MUTED);
    w.hovered.fg_stroke = Stroke::new(1.0, t::TEXT_PRIMARY);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;
    // Pressé.
    w.active.bg_fill = t::BORDER_STRONG;
    w.active.weak_bg_fill = t::BORDER_STRONG;
    w.active.bg_stroke = Stroke::new(1.0, t::ACCENT_TEAL);
    w.active.fg_stroke = Stroke::new(1.0, t::TEXT_PRIMARY);
    w.active.corner_radius = r;
    w.active.expansion = 0.0;
    // Ouvert (listes déroulantes).
    w.open.bg_fill = t::BG_INPUT;
    w.open.weak_bg_fill = t::BG_INPUT;
    w.open.bg_stroke = Stroke::new(1.0, t::ACCENT_TEAL);
    w.open.fg_stroke = Stroke::new(1.0, t::TEXT_PRIMARY);
    w.open.corner_radius = r;
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tokens.rs` doit refléter exactement `docs/charte/tokens.json`
    /// (sinon lancer `python tools/gen_tokens.py`).
    #[test]
    fn tokens_match_charter_json() {
        let json: serde_json::Value =
            serde_json::from_str(include_str!("../../../docs/charte/tokens.json")).unwrap();
        let generated = include_str!("tokens.rs");
        for tok in json["color"]["tokens"].as_array().unwrap() {
            let name = tok["name"].as_str().unwrap().to_uppercase().replace('-', "_");
            let hex = tok["value"].as_str().unwrap().trim_start_matches('#');
            let rgb: Vec<u8> = (0..3).map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap()).collect();
            let expected = format!("pub const {name}: Color32 = Color32::from_rgb({}, {}, {});", rgb[0], rgb[1], rgb[2]);
            assert!(generated.contains(&expected), "token {name} désynchronisé");
        }
        for section in ["spacing", "radius", "size"] {
            for tok in json[section]["tokens"].as_array().unwrap() {
                let name = tok["name"].as_str().unwrap().to_uppercase().replace('-', "_");
                let value: f32 = tok["value"].as_str().unwrap().trim_end_matches("px").parse().unwrap();
                assert!(generated.contains(&format!("pub const {name}: f32 = {value:?};")), "token {name} désynchronisé");
            }
        }
    }

    #[test]
    fn weights_map_to_registered_families() {
        assert_eq!(Text::Body.font().family, FontFamily::Proportional);
        assert_eq!(Text::LabelStrong.font().family, FontFamily::Name(INTER_600.into()));
        assert_eq!(Text::Mono.font().family, FontFamily::Monospace);
        assert_eq!(Text::Overline.rich("abc").text(), "ABC");
    }
}
