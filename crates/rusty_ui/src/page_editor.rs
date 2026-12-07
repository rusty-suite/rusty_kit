//! Éditeur de pages (charte, 12 Explorateur et éditeur de pages) : disposition commune aux
//! programmes qui montrent des documents sous forme de feuilles (Rusty PDF, Rusty Checklist…).
//!
//! ```text
//! barre d'outils : titre + badge ............ Enregistrer · Exporter ▾ · …
//! doc_tabs   : onglets des documents ouverts (nature, point « modifié »)            +
//! tools row  : ↶ ↷ │ labeled_slider3 (mode) │ labeled_slider3 (vue) │ zoom_controls │ …
//! ├ side_tabs + outline_entry (plan) ┬ feuilles (paper_sheet) ┬ panneau contextuel ┤
//! ```
//!
//! Comme l'explorateur, les composants ne connaissent pas le document : ils dessinent et
//! renvoient ce qui a été demandé ; l'application applique.

use crate::theme::{margin_xy, radius, Text};
use crate::tokens as t;
use crate::widgets::{icon_button, paint_focus, slider2, slider3, ButtonKind};
use egui::{Align2, Color32, CursorIcon, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::icons::phosphor as ph;

// ── Onglets des documents ───────────────────────────────────────────────────

/// Un onglet : icône de nature (couleur de la nature), titre, point orange si modifié.
#[derive(Clone, Debug)]
pub struct DocTab {
    pub icon: &'static str,
    pub icon_color: Color32,
    pub title: String,
    pub dirty: bool,
    /// Infobulle (chemin complet, serveur…).
    pub hover: String,
}

/// Ce qu'a fait l'utilisateur dans la rangée d'onglets.
#[derive(Debug, Default)]
pub struct TabEvents {
    pub select: Option<usize>,
    /// × ou clic du milieu.
    pub close: Option<usize>,
    /// Bouton + (l'application ouvre son menu ou crée un document).
    pub add: Option<Response>,
}

/// Textes de la rangée d'onglets (traduits par l'application).
pub struct TabTexts<'a> {
    pub close: &'a str,
    pub add: &'a str,
}

/// Rangée d'onglets (fiche DocTabs) : onglets de 30 de haut ; actif `bg-raised` + contour
/// `accent-rust`. `menu` remplit le menu du clic droit de l'onglet `i`.
pub fn doc_tabs(ui: &mut Ui, tabs: &[DocTab], active: usize, texts: &TabTexts, mut menu: impl FnMut(&mut Ui, usize)) -> TabEvents {
    let mut ev = TabEvents::default();
    egui::ScrollArea::horizontal().id_salt("rusty_ui::doc_tabs").max_height(t::TABS_ROW).show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = t::SPACE_2 - 2.0;
            for (i, tab) in tabs.iter().enumerate() {
                let on = i == active;
                let fill = if on { t::BG_RAISED } else { t::BG_WINDOW };
                let stroke = Stroke::new(1.0, if on { t::ACCENT_RUST } else { t::BORDER });
                egui::Frame::new().fill(fill).stroke(stroke).corner_radius(radius(t::RADIUS_LG)).inner_margin(margin_xy(t::SPACE_2 + 2.0, 4.0)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = t::SPACE_2;
                        ui.label(crate::icons::rich(tab.icon, 15.0).color(tab.icon_color));
                        let color = if on { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY };
                        let g = crate::fields::elided(ui, &tab.title, Text::Label.font(), 220.0);
                        let (r, resp) = ui.allocate_exact_size(g.size(), Sense::click());
                        ui.painter().galley_with_override_text_color(r.min, g, color);
                        let resp = resp.on_hover_text(&tab.hover).on_hover_cursor(CursorIcon::PointingHand);
                        if resp.clicked() {
                            ev.select = Some(i);
                        }
                        if resp.middle_clicked() {
                            ev.close = Some(i);
                        }
                        resp.context_menu(|ui| menu(ui, i));
                        if tab.dirty {
                            let (d, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                            ui.painter().circle_filled(d.center(), 3.0, t::ACCENT_RUST);
                        }
                        if crate::widgets::icon_button_sized(ui, ph::X, texts.close, 12.0).clicked() {
                            ev.close = Some(i);
                        }
                    });
                });
            }
            ev.add = Some(icon_button(ui, ph::PLUS, texts.add));
        });
    });
    ev
}

// ── Rangée d'outils ─────────────────────────────────────────────────────────

/// Slider 3 positions précédé d'une légende (« Mode », « Vue ») et suivi de la valeur en
/// gras, dans une largeur fixe pour que la barre ne bouge pas quand la valeur change.
pub fn labeled_slider3(ui: &mut Ui, caption: &str, value: &mut u8, value_label: &str, value_width: f32) -> bool {
    let before = *value;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = t::SPACE_2;
        slider3(ui, value, caption);
        value_text(ui, value_label, value_width);
    });
    *value != before
}

/// Même chose pour 2 positions.
pub fn labeled_slider2(ui: &mut Ui, caption: &str, on: &mut bool, value_label: &str, value_width: f32) -> bool {
    let before = *on;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = t::SPACE_2;
        slider2(ui, on, caption);
        value_text(ui, value_label, value_width);
    });
    *on != before
}

fn value_text(ui: &mut Ui, text: &str, width: f32) {
    let g = crate::fields::elided(ui, text, Text::LabelStrong.font(), width);
    let (r, _) = ui.allocate_exact_size(Vec2::new(width.max(g.size().x), 20.0), Sense::hover());
    ui.painter().galley_with_override_text_color(Pos2::new(r.left(), r.center().y - g.size().y / 2.0), g, t::TEXT_PRIMARY);
}

/// Zoom d'une vue de pages : ajusté à la largeur, ou échelle libre.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Zoom {
    #[default]
    FitWidth,
    Scale(f32),
}

impl Zoom {
    pub const MIN: f32 = 0.25;
    pub const MAX: f32 = 4.0;
    /// Pas des boutons − et + (comme Rusty PDF).
    pub const STEP: f32 = 1.25;

    /// Échelle effective ; `fit` : échelle qui fait tenir la feuille dans la largeur.
    pub fn scale(self, fit: f32) -> f32 {
        match self {
            Zoom::FitWidth => fit,
            Zoom::Scale(s) => s,
        }
        .clamp(Self::MIN, Self::MAX)
    }

    pub fn zoomed_in(self, fit: f32) -> Self {
        Zoom::Scale((self.scale(fit) * Self::STEP).min(Self::MAX))
    }

    pub fn zoomed_out(self, fit: f32) -> Self {
        Zoom::Scale((self.scale(fit) / Self::STEP).max(Self::MIN))
    }

    /// `Ctrl` + molette au-dessus de `rect` : nouvelle échelle ; `Ctrl+0` : ajusté à la largeur.
    pub fn from_input(self, ui: &Ui, rect: Rect, fit: f32) -> Self {
        let (delta, reset) = ui.input(|i| (i.zoom_delta(), i.modifiers.command && i.key_pressed(egui::Key::Num0)));
        if reset {
            return Zoom::FitWidth;
        }
        if delta != 1.0 && ui.rect_contains_pointer(rect) {
            return Zoom::Scale((self.scale(fit) * delta).clamp(Self::MIN, Self::MAX));
        }
        self
    }
}

/// Textes du zoom.
pub struct ZoomTexts<'a> {
    pub zoom_in: &'a str,
    pub zoom_out: &'a str,
    pub fit_width: &'a str,
}

/// Boutons du zoom (fiche Zoom) : −, pourcentage, +, ajuster à la largeur (bascule).
/// `actual` : échelle qui correspond à 100 %. Renvoie `true` si le zoom change.
pub fn zoom_controls(ui: &mut Ui, zoom: &mut Zoom, fit: f32, actual: f32, texts: &ZoomTexts) -> bool {
    let before = *zoom;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = t::SPACE_1;
        if icon_button(ui, ph::MAGNIFYING_GLASS_MINUS, texts.zoom_out).clicked() {
            *zoom = zoom.zoomed_out(fit);
        }
        let pct = format!("{:.0} %", zoom.scale(fit) / actual.max(0.01) * 100.0);
        let (r, _) = ui.allocate_exact_size(Vec2::new(48.0, 20.0), Sense::hover());
        ui.painter().text(r.center(), Align2::CENTER_CENTER, pct, Text::Label.font(), t::TEXT_SECONDARY);
        if icon_button(ui, ph::MAGNIFYING_GLASS_PLUS, texts.zoom_in).clicked() {
            *zoom = zoom.zoomed_in(fit);
        }
        if toggle_icon(ui, *zoom == Zoom::FitWidth, ph::ARROWS_OUT_LINE_HORIZONTAL, texts.fit_width).clicked() {
            *zoom = Zoom::FitWidth;
        }
    });
    *zoom != before
}

/// Bouton icône à bascule : fond `bg-raised` quand il est actif.
pub fn toggle_icon(ui: &mut Ui, on: bool, icon: &str, tooltip: &str) -> Response {
    let size = Vec2::splat(t::ICON_BUTTON);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let hot = response.hovered() || response.has_focus();
        if on || hot {
            ui.painter().rect_filled(rect, radius(t::RADIUS_MD), t::BG_RAISED);
        }
        if on {
            ui.painter().rect_stroke(rect, radius(t::RADIUS_MD), Stroke::new(1.0, t::BORDER_STRONG), StrokeKind::Inside);
        }
        let color = if on || hot { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, crate::icons::font(16.0), color);
        if response.has_focus() {
            paint_focus(ui, rect, t::RADIUS_MD);
        }
    }
    response.on_hover_text(tooltip).on_hover_cursor(CursorIcon::PointingHand)
}

// ── Colonne Plan / Pages et panneau contextuel ──────────────────────────────

/// Deux (ou trois) onglets en tête d'une colonne (« Plan », « Pages ») : 26 de haut, actif
/// `bg-raised` en gras. Renvoie `true` si l'onglet change.
pub fn side_tabs(ui: &mut Ui, selected: &mut usize, tabs: &[(&str, &str)]) -> bool {
    let before = *selected;
    let w = (ui.available_width() - t::SPACE_1 * (tabs.len().saturating_sub(1)) as f32) / tabs.len().max(1) as f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = t::SPACE_1;
        for (i, (icon, label)) in tabs.iter().enumerate() {
            let (rect, r) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
            let on = *selected == i;
            let hot = r.hovered() || r.has_focus();
            if on || hot {
                ui.painter().rect_filled(rect, radius(t::RADIUS_MD), t::BG_RAISED);
            }
            let font = if on { Text::LabelStrong.font() } else { Text::Label.font() };
            let color = if on { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY };
            let g = ui.painter().layout_no_wrap(label.to_string(), font, color);
            let x = rect.center().x - (g.size().x + 20.0) / 2.0;
            ui.painter().text(Pos2::new(x + 7.0, rect.center().y), Align2::CENTER_CENTER, *icon, crate::icons::font(14.0), color);
            ui.painter().galley(Pos2::new(x + 20.0, rect.center().y - g.size().y / 2.0), g, color);
            if r.has_focus() {
                paint_focus(ui, rect, t::RADIUS_MD);
            }
            if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                *selected = i;
            }
        }
    });
    *selected != before
}

/// Une entrée du plan.
#[derive(Clone, Debug)]
pub struct OutlineEntry<'a> {
    pub label: &'a str,
    /// Compteur à droite en mono (« 2/4 », « 4 », « champ »).
    pub counter: &'a str,
    /// Barre de progression segmentée sous le libellé (vide : pas de barre).
    pub segments: &'a [(f32, Color32)],
    pub active: bool,
    /// Poignée « ⋯ » à gauche (mode édition : l'entrée se glisse).
    pub handle: bool,
}

/// Entrée du plan (fiche Outline) : libellé, compteur, barre segmentée de 4 ; active :
/// `bg-raised` et trait orange de 3. Renvoie la réponse (clic, glisser).
pub fn outline_entry(ui: &mut Ui, e: &OutlineEntry) -> Response {
    let h = if e.segments.is_empty() { 30.0 } else { 40.0 };
    let sense = if e.handle { Sense::click_and_drag() } else { Sense::click() };
    let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), sense);
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let hot = r.hovered() || r.has_focus();
        if e.active || hot {
            p.rect_filled(rect, radius(t::RADIUS_MD), t::BG_RAISED);
        }
        if e.active {
            p.rect_filled(Rect::from_min_size(rect.left_top(), Vec2::new(3.0, rect.height())), radius(1.5), t::ACCENT_RUST);
        }
        let mut x = rect.left() + t::SPACE_2 + 2.0;
        if e.handle {
            p.text(Pos2::new(x + 5.0, rect.top() + 15.0), Align2::CENTER_CENTER, ph::DOTS_THREE, crate::icons::font(12.0), t::TEXT_MUTED);
            x += 16.0;
        }
        let counter = p.layout_no_wrap(e.counter.to_string(), Text::MonoSmall.font(), t::TEXT_MUTED);
        let font = if e.active { Text::LabelStrong.font() } else { Text::Label.font() };
        let color = if e.active || hot { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY };
        let g = crate::fields::elided(ui, e.label, font, (rect.right() - x - counter.size().x - t::SPACE_3).max(10.0));
        let p = ui.painter();
        p.galley_with_override_text_color(Pos2::new(x, rect.top() + 15.0 - g.size().y / 2.0), g, color);
        p.galley(Pos2::new(rect.right() - t::SPACE_2 - counter.size().x, rect.top() + 15.0 - counter.size().y / 2.0), counter, t::TEXT_MUTED);
        if !e.segments.is_empty() {
            let bar = Rect::from_min_size(Pos2::new(x, rect.top() + 28.0), Vec2::new(rect.right() - t::SPACE_2 - x, 4.0));
            crate::marks::paint_segments(p, bar, e.segments);
        }
        if r.has_focus() {
            paint_focus(ui, rect, t::RADIUS_MD);
        }
    }
    r.on_hover_cursor(if e.handle { CursorIcon::Grab } else { CursorIcon::PointingHand })
}

/// Titre d'un bloc de panneau (« PROGRESSION », « LIGNE SÉLECTIONNÉE »…) : surtitre.
pub fn panel_title(ui: &mut Ui, text: &str) {
    ui.label(Text::Overline.rich(text.to_uppercase()).color(t::TEXT_MUTED));
}

/// Aide clavier en bas d'une colonne : légende discrète qui passe à la ligne.
pub fn keys_hint(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(Text::Caption.rich(text).color(t::TEXT_MUTED)).wrap());
}

/// Largeur maximale du texte d'une pastille d'aide.
pub const HELP_WIDTH: f32 = 320.0;

/// Pastille d'aide « ? » (fiche HelpBadge) : petit rond discret (`text-muted`, 16) à côté
/// d'un réglage. Au survol, le texte en infobulle ; au clic, le même texte reste affiché
/// dans une bulle jusqu'à un clic ailleurs. Pour une explication qui ne mérite pas une
/// ligne permanente dans le panneau.
pub fn help_badge(ui: &mut Ui, id: egui::Id, title: &str, text: &str) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
    let hot = r.hovered() || r.has_focus();
    if ui.is_rect_visible(rect) {
        let color = if hot { t::ACCENT_TEAL_TEXT } else { t::TEXT_MUTED };
        ui.painter().circle_stroke(rect.center(), 7.0, Stroke::new(1.2, color));
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, ph::QUESTION_MARK, crate::icons::font(10.0), color);
        if r.has_focus() {
            paint_focus(ui, rect, 8.0);
        }
    }
    let body = |ui: &mut Ui| {
        ui.set_max_width(HELP_WIDTH);
        if !title.is_empty() {
            ui.label(Text::LabelStrong.rich(title).color(t::TEXT_PRIMARY));
        }
        ui.add(egui::Label::new(Text::Caption.rich(text).color(t::TEXT_SECONDARY)).wrap());
    };
    let popup = id.with("help_badge");
    if r.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let open = ui.memory(|m| m.is_popup_open(popup));
    egui::popup::popup_below_widget(ui, popup, &r, egui::PopupCloseBehavior::CloseOnClickOutside, body);
    let r = r.on_hover_cursor(CursorIcon::Help);
    if open { r } else { r.on_hover_ui(body) }
}

/// Palette d'insertion (fiche InsertPalette) : grille de 2 colonnes de boutons secondaires
/// (icône + libellé) alignés à gauche. Renvoie l'élément cliqué.
pub fn insert_palette(ui: &mut Ui, items: &[(&str, &str)]) -> Option<usize> {
    let mut out = None;
    let gap = t::SPACE_1 + 2.0;
    // Deux colonnes si chaque libellé y tient en entier, sinon une seule (jamais de « … »).
    let half = ((ui.available_width() - gap) / 2.0).max(60.0);
    let widest = items.iter().map(|(_, l)| ui.painter().layout_no_wrap(l.to_string(), Text::Label.font(), t::TEXT_PRIMARY).size().x).fold(0.0, f32::max);
    let cols = if widest + 2.0 * t::SPACE_3 + 22.0 <= half { 2 } else { 1 };
    let w = if cols == 2 { half } else { ui.available_width() };
    for (row, pair) in items.chunks(cols).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (k, (icon, label)) in pair.iter().enumerate() {
                let (rect, r) = ui.allocate_exact_size(Vec2::new(w, t::CONTROL_HEIGHT), Sense::click());
                let hot = r.hovered() || r.has_focus();
                ui.painter().rect(rect, radius(t::RADIUS_MD), if hot { t::BG_INPUT } else { t::BG_RAISED }, Stroke::new(1.0, t::BORDER_STRONG), StrokeKind::Inside);
                // Icône dans la police des icônes, libellé dans celle du texte (coupé au besoin).
                ui.painter().text(Pos2::new(rect.left() + t::SPACE_3 + 7.0, rect.center().y), Align2::CENTER_CENTER, *icon, crate::icons::font(14.0), t::TEXT_PRIMARY);
                let g = crate::fields::elided(ui, label, Text::Label.font(), w - 2.0 * t::SPACE_3 - 22.0);
                ui.painter().galley_with_override_text_color(Pos2::new(rect.left() + t::SPACE_3 + 22.0, rect.center().y - g.size().y / 2.0), g, t::TEXT_PRIMARY);
                if r.has_focus() {
                    paint_focus(ui, rect, t::RADIUS_MD);
                }
                if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    out = Some(row * cols + k);
                }
            }
        });
    }
    out
}

/// Rangée d'actions sur l'élément choisi : icônes (monter, descendre, dupliquer…) puis, à
/// droite, un bouton destructif. Renvoie l'indice de l'icône cliquée, ou `icons.len()` pour
/// le bouton destructif.
pub fn item_actions(ui: &mut Ui, icons: &[(&str, &str, bool)], destructive: (&str, &str)) -> Option<usize> {
    let mut out = None;
    ui.horizontal(|ui| {
        for (i, (icon, tip, enabled)) in icons.iter().enumerate() {
            ui.add_enabled_ui(*enabled, |ui| {
                if icon_button(ui, icon, tip).clicked() {
                    out = Some(i);
                }
            });
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if crate::widgets::button_icon(ui, destructive.0, destructive.1, ButtonKind::Destructive).clicked() {
                out = Some(icons.len());
            }
        });
    });
    out
}

// ── Feuilles ────────────────────────────────────────────────────────────────

/// Dessine une feuille blanche (`paper`) avec son ombre dans `rect`.
pub fn paper_sheet(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect.translate(Vec2::new(2.0, 3.0)), radius(2.0), crate::theme::black(0.35));
    painter.rect_filled(rect, radius(2.0), t::PAPER);
}

/// Anneau de sélection d'un élément sur la feuille (2, `accent-teal`), débordant de `out`
/// à gauche et à droite.
pub fn paper_selection(painter: &Painter, rect: Rect, out: f32) {
    painter.rect_stroke(rect.expand2(Vec2::new(out, 2.0)), radius(t::RADIUS_MD), Stroke::new(2.0, t::ACCENT_TEAL), StrokeKind::Outside);
}

/// Barre d'insertion entre deux lignes (trait teal de 2 et rond « + » de 14 à droite).
/// Renvoie la réponse du rond (clic : insérer à cet endroit).
pub fn insert_bar(ui: &mut Ui, id: egui::Id, left: f32, right: f32, y: f32) -> Response {
    let p = ui.painter();
    p.line_segment([Pos2::new(left, y), Pos2::new(right - 12.0, y)], Stroke::new(2.0, t::ACCENT_TEAL));
    let c = Pos2::new(right, y);
    let r = ui.interact(Rect::from_center_size(c, Vec2::splat(18.0)), id, Sense::click());
    let p = ui.painter();
    p.circle_filled(c, 7.0, t::ACCENT_TEAL);
    p.text(c, Align2::CENTER_CENTER, ph::PLUS, crate::icons::font(10.0), t::PAPER);
    r.on_hover_cursor(CursorIcon::PointingHand)
}

/// Poignée de déplacement d'une ligne dans la marge de la feuille (⋮⋮, `paper-handle`).
pub fn paper_handle(ui: &mut Ui, id: egui::Id, center: Pos2, size: f32) -> Response {
    let r = ui.interact(Rect::from_center_size(center, Vec2::new(size, size * 1.4)), id, Sense::click_and_drag());
    let color = if r.hovered() || r.dragged() { t::INK_MUTED } else { t::PAPER_HANDLE };
    ui.painter().text(center, Align2::CENTER_CENTER, ph::DOTS_SIX_VERTICAL, crate::icons::font(size), color);
    r.on_hover_cursor(CursorIcon::Grab)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_badge_opens_its_bubble_on_click() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let id = egui::Id::new("aide");
        // Une image : renvoie la zone de la pastille.
        let frame = |events: Vec<egui::Event>| {
            let mut rect = Rect::NOTHING;
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    rect = help_badge(ui, id, "Titre", "Texte d'aide").rect;
                });
            });
            rect
        };
        let p = frame(vec![]).center();
        frame(vec![egui::Event::PointerMoved(p), egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }]);
        frame(vec![egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }]);
        assert!(ctx.memory(|m| m.is_popup_open(id.with("help_badge"))));
    }

    #[test]
    fn zoom_steps_and_bounds() {
        let fit = 1.0;
        assert_eq!(Zoom::FitWidth.scale(fit), 1.0);
        assert_eq!(Zoom::FitWidth.zoomed_in(fit), Zoom::Scale(1.25));
        assert_eq!(Zoom::Scale(Zoom::MAX).zoomed_in(fit), Zoom::Scale(Zoom::MAX));
        assert_eq!(Zoom::Scale(Zoom::MIN).zoomed_out(fit), Zoom::Scale(Zoom::MIN));
        assert_eq!(Zoom::Scale(100.0).scale(fit), Zoom::MAX);
    }

    /// Rendu sans écran de tous les composants de l'éditeur.
    #[test]
    fn editor_components_render() {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let tabs = vec![
                    DocTab { icon: ph::LIST_CHECKS, icon_color: t::ACCENT_RUST, title: "Audit".into(), dirty: true, hover: "a.md".into() },
                    DocTab { icon: ph::USERS, icon_color: t::SUCCESS, title: "Inventaire très long nom d'onglet qui sera coupé".into(), dirty: false, hover: String::new() },
                ];
                let ev = doc_tabs(ui, &tabs, 0, &TabTexts { close: "Fermer", add: "Nouveau" }, |_, _| {});
                assert!(ev.select.is_none() && ev.close.is_none() && ev.add.is_some());
                let mut mode = 1u8;
                assert!(!labeled_slider3(ui, "Mode", &mut mode, "Éditer", 56.0));
                let mut on = true;
                labeled_slider2(ui, "Aperçu", &mut on, "À côté", 56.0);
                let mut z = Zoom::FitWidth;
                assert!(!zoom_controls(ui, &mut z, 0.9, 0.72, &ZoomTexts { zoom_in: "+", zoom_out: "-", fit_width: "=" }));
                let mut tab = 0;
                side_tabs(ui, &mut tab, &[(ph::LIST, "Plan"), (ph::SQUARES_FOUR, "Pages")]);
                for active in [false, true] {
                    outline_entry(ui, &OutlineEntry { label: "1. Accès", counter: "2/4", segments: &[(0.5, t::SUCCESS), (0.25, t::WARNING)], active, handle: !active });
                }
                panel_title(ui, "Progression");
                keys_hint(ui, "Espace : état suivant");
                assert_eq!(insert_palette(ui, &[(ph::LIST, "Section"), (ph::CHECK_SQUARE, "Tâche"), (ph::MINUS, "Séparateur")]), None);
                assert_eq!(item_actions(ui, &[(ph::ARROW_UP, "Monter", true), (ph::ARROW_DOWN, "Descendre", false)], (ph::TRASH, "Supprimer")), None);
                let rect = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(200.0, 280.0));
                paper_sheet(ui.painter(), rect);
                paper_selection(ui.painter(), rect.shrink(20.0), 6.0);
                insert_bar(ui, egui::Id::new("bar"), 20.0, 200.0, 100.0);
                paper_handle(ui, egui::Id::new("h"), Pos2::new(15.0, 50.0), 12.0);
            });
        });
    }
}
