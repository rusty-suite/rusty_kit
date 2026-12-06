//! Contrôles de base : boutons, bouton icône, bouton d'action avec état, sliders, liste.
//! Fiches de la charte : Button, IconButton, ActionButton, Slider, Select.

use crate::theme::{radius, Text};
use crate::tokens as t;
use egui::{
    Align2, Color32, CursorIcon, Response, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
    WidgetType,
};

/// Anneau de focus clavier : accent-teal 2 px, décalé de 2 px (charte, Accessibilité).
pub fn paint_focus(ui: &Ui, rect: egui::Rect, r: f32) {
    ui.painter().rect_stroke(
        rect.expand(2.0),
        radius(r + 2.0),
        Stroke::new(2.0, t::ACCENT_TEAL),
        StrokeKind::Outside,
    );
}

/// Variantes du bouton standard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    /// Action principale (une seule par vue) : accent-rust.
    Primary,
    /// Bouton secondaire : bg-raised, bordure border-strong.
    Secondary,
    /// Lien discret : sans fond, texte accent-teal-text.
    Link,
    /// Discret neutre (ex. « Plus tard ») : sans fond, texte text-secondary.
    Quiet,
    /// Destructif : danger-bg / danger-border / danger-text, suivi d'une confirmation.
    Destructive,
}

struct Palette {
    fill: Color32,
    stroke: Stroke,
    text: Color32,
}

fn palette(kind: ButtonKind, hovered: bool, pressed: bool, enabled: bool) -> Palette {
    let p = match kind {
        ButtonKind::Primary => Palette {
            fill: if pressed { t::ACCENT_RUST_ACTIVE } else if hovered { t::ACCENT_RUST_HOVER } else { t::ACCENT_RUST },
            stroke: Stroke::NONE,
            text: t::ON_ACCENT,
        },
        ButtonKind::Secondary => Palette {
            fill: if pressed { t::BORDER_STRONG } else { t::BG_RAISED },
            stroke: Stroke::new(1.0, if hovered { t::TEXT_MUTED } else { t::BORDER_STRONG }),
            text: t::TEXT_PRIMARY,
        },
        ButtonKind::Link => Palette {
            fill: if hovered { t::BG_RAISED } else { Color32::TRANSPARENT },
            stroke: Stroke::NONE,
            text: t::ACCENT_TEAL_TEXT,
        },
        ButtonKind::Quiet => Palette {
            fill: if hovered { t::BG_RAISED } else { Color32::TRANSPARENT },
            stroke: Stroke::NONE,
            text: if hovered { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY },
        },
        ButtonKind::Destructive => Palette {
            fill: t::DANGER_BG,
            stroke: Stroke::new(1.0, if hovered { t::DANGER } else { t::DANGER_BORDER }),
            text: t::DANGER_TEXT,
        },
    };
    if enabled {
        p
    } else {
        // Désactivé : couleurs atténuées.
        Palette { fill: p.fill.gamma_multiply(0.45), stroke: Stroke::new(p.stroke.width, p.stroke.color.gamma_multiply(0.45)), text: p.text.gamma_multiply(0.5) }
    }
}

/// Dessine un bouton dont la largeur suit le texte (padding 12 px, minimum 64 px, hauteur 30 px).
fn draw_button(ui: &mut Ui, icon: Option<&str>, label: &str, kind: ButtonKind, enabled: bool, fill_override: Option<Color32>, text_override: Option<Color32>) -> Response {
    draw_button_full(ui, icon, label, None, kind, enabled, fill_override, text_override, 0.0)
}

/// Bouton complet : icône à gauche, libellé, icône à droite (flèche d'un menu).
#[allow(clippy::too_many_arguments)]
fn draw_button_full(ui: &mut Ui, icon: Option<&str>, label: &str, trailing: Option<&str>, kind: ButtonKind, enabled: bool, fill_override: Option<Color32>, text_override: Option<Color32>, min_width: f32) -> Response {
    let font = if kind == ButtonKind::Primary { Text::LabelStrong.font() } else { Text::Label.font() };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE);
    // Icône 14 px à gauche, écart 6 px (fiche Button).
    let icon_galley = icon.map(|i| ui.painter().layout_no_wrap(i.to_owned(), crate::icons::font(14.0), Color32::WHITE));
    let icon_w = icon_galley.as_ref().map_or(0.0, |g| g.size().x + 6.0);
    let trail_galley = trailing.map(|i| ui.painter().layout_no_wrap(i.to_owned(), crate::icons::font(12.0), Color32::WHITE));
    let trail_w = trail_galley.as_ref().map_or(0.0, |g| g.size().x + 6.0);
    let width = (galley.size().x + icon_w + trail_w + 2.0 * t::SPACE_3).max(t::BUTTON_MIN_WIDTH).max(min_width);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, t::CONTROL_HEIGHT), sense);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));

    if ui.is_rect_visible(rect) {
        let pressed = response.is_pointer_button_down_on();
        let mut p = palette(kind, response.hovered(), pressed, enabled);
        if let Some(f) = fill_override { p.fill = f; }
        if let Some(c) = text_override { p.text = c; }
        ui.painter().rect(rect, radius(t::RADIUS_MD), p.fill, p.stroke, StrokeKind::Inside);
        let content_w = galley.size().x + icon_w + trail_w;
        let mut x = rect.center().x - content_w / 2.0;
        if let Some(g) = icon_galley {
            let y = rect.center().y - g.size().y / 2.0;
            ui.painter().galley_with_override_text_color(egui::pos2(x, y), g.clone(), p.text);
            x += g.size().x + 6.0;
        }
        let y = rect.center().y - galley.size().y / 2.0;
        let label_w = galley.size().x;
        ui.painter().galley_with_override_text_color(egui::pos2(x, y), galley, p.text);
        if let Some(g) = trail_galley {
            let y = rect.center().y - g.size().y / 2.0;
            ui.painter().galley_with_override_text_color(egui::pos2(x + label_w + 6.0, y), g, p.text);
        }
        if response.has_focus() {
            paint_focus(ui, rect, t::RADIUS_MD);
        }
    }
    if !enabled {
        return response.on_hover_cursor(CursorIcon::NotAllowed);
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Bouton standard. `Entrée` et `Espace` l'activent quand il a le focus.
pub fn button(ui: &mut Ui, label: &str, kind: ButtonKind) -> Response {
    draw_button(ui, None, label, kind, true, None, None)
}

/// Bouton avec icône (constante de [`crate::icons`]) à gauche du texte.
pub fn button_icon(ui: &mut Ui, icon: &str, label: &str, kind: ButtonKind) -> Response {
    draw_button(ui, Some(icon), label, kind, true, None, None)
}

/// Bouton qui ouvre un menu (« Exporter ▾ ») : icône, libellé, flèche vers le bas.
pub fn button_menu(ui: &mut Ui, icon: &str, label: &str, kind: ButtonKind) -> Response {
    draw_button_full(ui, Some(icon), label, Some(crate::icons::phosphor::CARET_DOWN), kind, true, None, None, 0.0)
}

/// Bouton avec icône de largeur donnée (au moins celle du texte) : boutons pleine largeur
/// d'un panneau (aperçu d'un explorateur…). `enabled` faux : grisé.
pub fn button_wide(ui: &mut Ui, icon: &str, label: &str, kind: ButtonKind, width: f32, enabled: bool) -> Response {
    draw_button_full(ui, Some(icon), label, None, kind, enabled, None, None, width)
}

/// Bouton désactivable.
pub fn button_enabled(ui: &mut Ui, enabled: bool, label: &str, kind: ButtonKind) -> Response {
    draw_button(ui, None, label, kind, enabled, None, None)
}

/// Bouton icône seule (28 px, icône 16 px) avec infobulle traduite obligatoire.
pub fn icon_button(ui: &mut Ui, icon: &str, tooltip: &str) -> Response {
    icon_button_sized(ui, icon, tooltip, 16.0)
}

/// Variante d'en-tête : icône 18 px.
pub fn icon_button_sized(ui: &mut Ui, icon: &str, tooltip: &str, icon_size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(t::ICON_BUTTON), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, tooltip));
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered() || response.has_focus();
        if hovered {
            ui.painter().rect_filled(rect, radius(t::RADIUS_MD), t::BG_RAISED);
        }
        let color = if hovered { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, crate::icons::font(icon_size), color);
        if response.has_focus() {
            paint_focus(ui, rect, t::RADIUS_MD);
        }
    }
    response.on_hover_text(tooltip).on_hover_cursor(CursorIcon::PointingHand)
}

// ── Bouton d'action avec état ────────────────────────────────────────────────

/// Les quatre statuts de la suite, communs au bouton d'action et au point du logo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Idle,
    Working,
    Success,
    Error,
}

/// Libellés des quatre états, fournis par l'application depuis son pack de langue.
pub struct ActionLabels<'a> {
    pub idle: &'a str,
    pub working: &'a str,
    pub success: &'a str,
    pub error: &'a str,
}

/// Bouton d'action principal avec état (fiche ActionButton) :
/// repos → en cours (jaune, non cliquable) → réussi / erreur → repos après 2,5 s.
#[derive(Clone, Debug)]
pub struct ActionButton {
    status: Status,
    finished_at: f64,
}

/// Délai de retour au repos après la fin (charte, 02).
pub const RESULT_HOLD_SECS: f64 = 2.5;

impl Default for ActionButton {
    fn default() -> Self {
        Self { status: Status::Idle, finished_at: 0.0 }
    }
}

impl ActionButton {
    pub fn status(&self) -> Status {
        self.status
    }

    /// Début du traitement (à appeler quand le clic a été accepté).
    pub fn start(&mut self) {
        self.status = Status::Working;
    }

    /// Fin du traitement : réussi ou erreur.
    pub fn finish(&mut self, ok: bool, now: f64) {
        self.status = if ok { Status::Success } else { Status::Error };
        self.finished_at = now;
    }

    /// Affiche le bouton. Renvoie `true` quand l'utilisateur lance l'action
    /// (le bouton passe alors en « en cours »). `Ctrl+Entrée` déclenche aussi l'action
    /// principale de la page (charte, 03).
    pub fn show(&mut self, ui: &mut Ui, labels: &ActionLabels<'_>) -> bool {
        let now = ui.input(|i| i.time);
        if matches!(self.status, Status::Success | Status::Error) && now - self.finished_at > RESULT_HOLD_SECS {
            self.status = Status::Idle;
        }
        let (fill, label, icon) = match self.status {
            Status::Idle => (t::ACCENT_RUST, labels.idle, None),
            Status::Working => (t::WARNING, labels.working, None),
            Status::Success => (t::SUCCESS, labels.success, Some(crate::icons::CHECK)),
            Status::Error => (t::DANGER, labels.error, Some(crate::icons::CLOSE)),
        };
        let clickable = self.status == Status::Idle;
        let response = draw_button(ui, icon, label, ButtonKind::Primary, true, Some(fill), Some(t::ON_ACCENT));
        if matches!(self.status, Status::Success | Status::Error) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        let shortcut = ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter));
        if clickable && (response.clicked() || shortcut) {
            self.start();
            return true;
        }
        false
    }
}

// ── Sliders ──────────────────────────────────────────────────────────────────

/// Slider 2 positions (34 × 20 px) avec sa valeur traduite à gauche (fiche Slider).
/// Remplace les cases à cocher. Clic n'importe où ou `Espace` : inverse.
pub fn slider2(ui: &mut Ui, on: &mut bool, value_text: &str) -> Response {
    ui.horizontal(|ui| {
        ui.label(Text::Body.rich(value_text).color(t::TEXT_SECONDARY));
        switch(ui, on, value_text)
    })
    .inner
}

/// Piste seule du slider 2 positions (34 × 20 px), sans libellé : pour les composants qui
/// posent leurs propres libellés de part et d'autre (sélecteur Local ⇄ Serveur…).
/// `name` sert à l'accessibilité.
pub fn switch(ui: &mut Ui, on: &mut bool, name: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(34.0, 20.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *on, name));
    let keys = response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowRight));
    if response.clicked() || keys {
        *on = !*on;
        response.mark_changed();
    }
    let k = ui.ctx().animate_bool_with_time(response.id, *on, 0.18);
    let bg = lerp_color(t::SLIDER_OFF, t::ACCENT_RUST, k);
    ui.painter().rect_filled(rect, radius(t::RADIUS_LG), bg);
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, k);
    ui.painter().circle_filled(egui::pos2(x, rect.center().y), 7.0, t::STATUS_IDLE);
    if response.has_focus() {
        paint_focus(ui, rect, t::RADIUS_LG);
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Slider 3 positions (52 × 20 px) : `value` vaut 0, 1 ou 2.
/// Gauche tout gris, centre pastille orange autour du curseur, droite tout orange.
pub fn slider3(ui: &mut Ui, value: &mut u8, value_text: &str) -> Response {
    ui.horizontal(|ui| {
        ui.label(Text::Body.rich(value_text).color(t::TEXT_SECONDARY));
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(52.0, 20.0), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Slider, true, value_text));
        if response.clicked() {
            if let Some(p) = response.interact_pointer_pos() {
                *value = (((p.x - rect.left()) / rect.width() * 3.0).floor().clamp(0.0, 2.0)) as u8;
                response.mark_changed();
            }
        }
        if response.has_focus() {
            let (l, r) = ui.input(|i| (i.key_pressed(egui::Key::ArrowLeft), i.key_pressed(egui::Key::ArrowRight)));
            if l && *value > 0 { *value -= 1; response.mark_changed(); }
            if r && *value < 2 { *value += 1; response.mark_changed(); }
        }
        let pos = ui.ctx().animate_value_with_time(response.id, *value as f32, 0.18);
        let painter = ui.painter();
        let full = (pos - 1.0).clamp(0.0, 1.0);
        painter.rect_filled(rect, radius(t::RADIUS_LG), lerp_color(t::SLIDER_OFF, t::ACCENT_RUST, full));
        let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, pos / 2.0);
        // Position centrale : pastille orange arrondie de 30 px autour du curseur.
        let mid = 1.0 - (pos - 1.0).abs();
        if mid > 0.0 && full < 1.0 {
            let pill = egui::Rect::from_center_size(egui::pos2(x, rect.center().y), Vec2::new(30.0, 20.0));
            painter.rect_filled(pill, radius(t::RADIUS_LG), t::ACCENT_RUST.gamma_multiply(mid));
        }
        painter.circle_filled(egui::pos2(x, rect.center().y), 7.0, t::STATUS_IDLE);
        if response.has_focus() {
            paint_focus(ui, rect, t::RADIUS_LG);
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    })
    .inner
}

fn lerp_color(a: Color32, b: Color32, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Liste déroulante (4 choix ou plus), gabarit d'un champ (fiche Select).
/// `labels` sont les textes traduits des choix ; renvoie `true` si la sélection change.
pub fn select(ui: &mut Ui, id_salt: impl std::hash::Hash, selected: &mut usize, labels: &[String]) -> bool {
    let before = *selected;
    let current = labels.get(*selected).cloned().unwrap_or_default();
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(Text::Body.rich(current))
        .height(t::FIELD_HEIGHT * 8.0)
        .show_ui(ui, |ui| {
            for (i, l) in labels.iter().enumerate() {
                ui.selectable_value(selected, i, Text::Body.rich(l.clone()));
            }
        });
    *selected != before
}
