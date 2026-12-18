//! Champs : texte, mot de passe, chemin, valeur copiable.
//! Fiches de la charte : TextField, PasswordField, PathField, CopyValue ; règles de copie
//! et d'édition de la section 02 (double-clic copie, appui long 0,5 s édite).

use crate::texts::texts;
use crate::theme::{margin_xy, radius, Text};
use crate::tokens as t;
use crate::widgets::{button, ButtonKind};
use egui::{Align2, Color32, CursorIcon, Id, Key, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

/// Durée du retour visuel « copié » (charte, 02).
pub const COPY_FEEDBACK_SECS: f64 = 1.6;
/// Durée de l'appui long qui passe un chemin en édition (charte, 02).
pub const LONG_PRESS_SECS: f64 = 0.5;

/// Copie `text` dans le presse-papiers et mémorise l'instant pour le retour visuel.
fn copy_with_feedback(ui: &Ui, id: Id, text: &str) {
    ui.ctx().copy_text(text.to_owned());
    let now = ui.input(|i| i.time);
    ui.ctx().data_mut(|d| d.insert_temp(id.with("copied_at"), now));
}

/// `true` pendant les 1,6 s qui suivent une copie.
fn recently_copied(ui: &Ui, id: Id) -> bool {
    let now = ui.input(|i| i.time);
    let at: Option<f64> = ui.ctx().data(|d| d.get_temp(id.with("copied_at")));
    match at {
        Some(at) if now - at < COPY_FEEDBACK_SECS => {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
            true
        }
        _ => false,
    }
}

// ── TextField ────────────────────────────────────────────────────────────────

/// Champ de saisie : libellé au-dessus, aide ou erreur en dessous (fiche TextField).
#[derive(Default)]
pub struct TextField<'a> {
    pub label: Option<&'a str>,
    pub help: Option<&'a str>,
    pub error: Option<&'a str>,
    pub hint: Option<&'a str>,
    /// Valeurs techniques (hash, chemin, IP) en police mono.
    pub mono: bool,
    pub width: Option<f32>,
}

fn field_frame(ui: &mut Ui, focused_color: Option<Color32>, error: bool, add: impl FnOnce(&mut Ui) -> Response) -> Response {
    let inner = egui::Frame::new()
        .fill(t::BG_INPUT)
        .corner_radius(radius(t::RADIUS_MD))
        .inner_margin(margin_xy(t::SPACE_2, 0.0))
        .show(ui, |ui| {
            // Hauteur fixe : `horizontal_centered` prendrait toute la hauteur disponible,
            // immense dans une zone défilante (le champ devenait un grand rectangle).
            let size = egui::vec2(ui.available_width(), t::FIELD_HEIGHT);
            ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), add).inner
        });
    let response = inner.inner;
    let color = if error {
        t::DANGER
    } else if let Some(c) = focused_color {
        c
    } else if response.has_focus() {
        t::ACCENT_TEAL
    } else {
        t::BORDER
    };
    ui.painter().rect_stroke(inner.response.rect, radius(t::RADIUS_MD), Stroke::new(1.0, color), StrokeKind::Inside);
    response
}

impl TextField<'_> {
    pub fn show(&self, ui: &mut Ui, value: &mut String) -> Response {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = t::SPACE_1;
            if let Some(label) = self.label {
                ui.label(Text::Label.rich(label).color(t::TEXT_SECONDARY));
            }
            let font = if self.mono { Text::Mono.font() } else { Text::Body.font() };
            let width = self.width.unwrap_or(ui.available_width());
            let response = field_frame(ui, None, self.error.is_some(), |ui| {
                let mut edit = egui::TextEdit::singleline(value)
                    .font(font)
                    .frame(false)
                    .text_color(t::TEXT_PRIMARY)
                    .desired_width(width - 2.0 * t::SPACE_2);
                if let Some(h) = self.hint {
                    edit = edit.hint_text(Text::Body.rich(h).color(t::TEXT_MUTED));
                }
                ui.add(edit)
            });
            if let Some(err) = self.error {
                ui.label(Text::Caption.rich(err).color(t::DANGER_TEXT));
            } else if let Some(help) = self.help {
                ui.label(Text::Caption.rich(help).color(t::TEXT_MUTED));
            }
            response
        })
        .inner
    }
}

// ── PasswordField ────────────────────────────────────────────────────────────

/// Champ mot de passe avec œil à maintenir (fiche PasswordField) : le texte n'est visible
/// que pendant l'appui (souris ou `Espace` maintenu sur l'œil), jamais en permanence.
pub fn password_field(ui: &mut Ui, value: &mut String, label: Option<&str>, hint: Option<&str>) -> Response {
    let id = ui.next_auto_id();
    // État de l'œil au rendu précédent (pour l'animation et la bordure orange).
    let held_prev: bool = ui.ctx().data(|d| d.get_temp(id.with("held")).unwrap_or(false));
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = t::SPACE_1;
        if let Some(label) = label {
            ui.label(Text::Label.rich(label).color(t::TEXT_SECONDARY));
        }
        let border = held_prev.then_some(t::ACCENT_RUST);
        let mut held_now = false;
        let response = field_frame(ui, border, false, |ui| {
            let eye_w = t::ICON_BUTTON;
            let mut edit = egui::TextEdit::singleline(value)
                .password(!held_prev)
                .font(Text::Body.font())
                .frame(false)
                .text_color(t::TEXT_PRIMARY)
                .desired_width(ui.available_width() - eye_w - 3.0 * t::SPACE_2);
            if let Some(h) = hint {
                edit = edit.hint_text(Text::Body.rich(h).color(t::TEXT_MUTED));
            }
            let r = ui.add(edit);

            // Bouton œil.
            let (rect, eye) = ui.allocate_exact_size(Vec2::splat(eye_w), Sense::click_and_drag());
            let space_held = eye.has_focus() && ui.input(|i| i.key_down(Key::Space));
            let pointer_held = eye.is_pointer_button_down_on();
            held_now = space_held || pointer_held;
            let now = ui.input(|i| i.time);
            let pressed_at: f64 = if held_now && !held_prev {
                ui.ctx().data_mut(|d| d.insert_temp(id.with("pressed_at"), now));
                now
            } else {
                ui.ctx().data(|d| d.get_temp(id.with("pressed_at")).unwrap_or(0.0))
            };
            // Appui : clignement 140 ms (EYE_CLOSED), puis œil maintenu orange (EYE_RIGHT).
            let (icon, color) = if !held_now {
                (crate::icons::EYE, t::TEXT_SECONDARY)
            } else if now - pressed_at < 0.14 {
                ui.ctx().request_repaint();
                (crate::icons::EYE_CLOSED, t::TEXT_SECONDARY)
            } else {
                (crate::icons::EYE_RIGHT, t::ACCENT_RUST)
            };
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, crate::icons::font(16.0), color);
            if eye.has_focus() {
                crate::widgets::paint_focus(ui, rect, t::RADIUS_MD);
            }
            eye.on_hover_text(texts(ui.ctx()).show_password.clone());
            r
        });
        ui.ctx().data_mut(|d| d.insert_temp(id.with("held"), held_now));
        if held_now != held_prev {
            ui.ctx().request_repaint();
        }
        response
    })
    .inner
}

// ── PathField ────────────────────────────────────────────────────────────────

/// Résultat d'une interaction avec un champ chemin.
#[derive(Debug, PartialEq, Eq)]
pub enum PathAction {
    None,
    /// L'utilisateur a demandé « Parcourir... » : l'application ouvre son sélecteur.
    Browse,
    /// Le chemin a été modifié en édition (valeur déjà écrite dans `path`).
    Edited,
}

/// Sélecteur de chemin (fiche PathField) : mono, coupé avec « … » (complet en infobulle),
/// double-clic ou `Ctrl+C` copie, appui long 0,5 s ou `F2` édite, bouton « Parcourir... ».
pub fn path_field(ui: &mut Ui, id_salt: impl std::hash::Hash, path: &mut String, is_dir: bool) -> PathAction {
    let id = ui.make_persistent_id(id_salt);
    let editing: Option<String> = ui.ctx().data(|d| d.get_temp(id.with("edit")));
    let kit = texts(ui.ctx());
    let mut action = PathAction::None;

    ui.horizontal(|ui| {
        let browse_w = t::BUTTON_MIN_WIDTH.max(ui.painter().layout_no_wrap(kit.browse.clone(), Text::Label.font(), Color32::WHITE).size().x + 2.0 * t::SPACE_3);
        let width = (ui.available_width() - browse_w - t::SPACE_2).max(120.0);

        if let Some(mut buffer) = editing {
            // Mode édition : bordure accent-teal, Entrée valide, Échap annule, perte du focus valide.
            let r = field_frame(ui, Some(t::ACCENT_TEAL), false, |ui| {
                ui.add(egui::TextEdit::singleline(&mut buffer).font(Text::Mono.font()).frame(false).desired_width(width - 2.0 * t::SPACE_2))
            });
            // Le focus n'est demandé qu'au premier affichage de l'édition : le redemander à
            // chaque image empêchait de cliquer dans un autre champ (le focus revenait ici).
            if ui.ctx().data_mut(|d| d.remove_temp::<bool>(id.with("focus"))).is_some() {
                r.request_focus();
            }
            let (enter, esc) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
            if esc {
                ui.ctx().data_mut(|d| d.remove::<String>(id.with("edit")));
            } else if enter || r.lost_focus() {
                *path = buffer;
                ui.ctx().data_mut(|d| d.remove::<String>(id.with("edit")));
                action = PathAction::Edited;
            } else {
                ui.ctx().data_mut(|d| d.insert_temp(id.with("edit"), buffer));
            }
        } else {
            let copied = recently_copied(ui, id);
            let (rect, response) = ui.allocate_exact_size(Vec2::new(width, t::FIELD_HEIGHT), Sense::click_and_drag());
            let border = if copied { t::SUCCESS } else if response.has_focus() { t::ACCENT_TEAL } else { t::BORDER };
            ui.painter().rect(rect, radius(t::RADIUS_MD), t::BG_INPUT, Stroke::new(1.0, border), StrokeKind::Inside);
            let icon = if is_dir { crate::icons::FOLDER } else { crate::icons::FILE };
            ui.painter().text(rect.left_center() + Vec2::new(t::SPACE_3, 0.0), Align2::LEFT_CENTER, icon, crate::icons::font(16.0), t::TEXT_SECONDARY);
            let shown = if copied { kit.path_copied.clone() } else { path.clone() };
            let color = if copied { t::SUCCESS } else { t::ACCENT_TEAL_TEXT };
            let text_rect = rect.shrink2(Vec2::new(t::SPACE_3, 0.0)).with_min_x(rect.left() + t::SPACE_3 + 22.0);
            let galley = elided(ui, &shown, Text::Mono.font(), text_rect.width());
            ui.painter().galley_with_override_text_color(egui::pos2(text_rect.left(), rect.center().y - galley.size().y / 2.0), galley, color);

            let now = ui.input(|i| i.time);
            let long_press = response.is_pointer_button_down_on()
                && ui.input(|i| i.pointer.press_start_time().is_some_and(|s| now - s > LONG_PRESS_SECS));
            let f2 = response.has_focus() && ui.input(|i| i.key_pressed(Key::F2));
            let ctrl_c = response.has_focus() && ui.input(|i| i.modifiers.command && i.key_pressed(Key::C));
            if response.double_clicked() || ctrl_c {
                copy_with_feedback(ui, id, path);
            } else if long_press || f2 {
                ui.ctx().data_mut(|d| {
                    d.insert_temp(id.with("edit"), path.clone());
                    d.insert_temp(id.with("focus"), true);
                });
            }
            if response.is_pointer_button_down_on() {
                ui.ctx().request_repaint();
            }
            if response.has_focus() {
                crate::widgets::paint_focus(ui, rect, t::RADIUS_MD);
            }
            response.on_hover_text(path.clone()).on_hover_cursor(CursorIcon::Text);
        }
        if button(ui, &kit.browse, ButtonKind::Secondary).clicked() {
            action = PathAction::Browse;
        }
    });
    action
}

/// Texte sur une ligne, coupé avec « … » s'il dépasse `max_width` (charte, 05 : jamais réduit).
pub fn elided(ui: &Ui, text: &str, font: egui::FontId, max_width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), egui::TextFormat::simple(font, Color32::WHITE));
    job.wrap = egui::text::TextWrapping { max_width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    ui.painter().layout_job(job)
}

// ── CopyValue ────────────────────────────────────────────────────────────────

/// Valeur copiable en lecture seule (hash, adresse, identifiant), fiche CopyValue :
/// double-clic, `Ctrl+C` ou bouton copier ; la coche et « copié » s'affichent 1,6 s.
pub fn copy_value(ui: &mut Ui, id_salt: impl std::hash::Hash, value: &str) -> Response {
    let id = ui.make_persistent_id(id_salt);
    let kit = texts(ui.ctx());
    let copied = recently_copied(ui, id);
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, t::FIELD_HEIGHT), Sense::click());
    // Valeur complète annoncée aux lecteurs d'écran (le texte dessiné peut être élidé).
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), value));
    let border = if copied { t::SUCCESS } else { t::BORDER };
    ui.painter().rect(rect, radius(t::RADIUS_MD), t::BG_PANEL, Stroke::new(1.0, border), StrokeKind::Inside);
    let icon_rect = egui::Rect::from_center_size(rect.right_center() - Vec2::new(t::ICON_BUTTON / 2.0 + 2.0, 0.0), Vec2::splat(t::ICON_BUTTON));
    let text_w = rect.width() - t::ICON_BUTTON - 2.0 * t::SPACE_3;
    let galley = elided(ui, value, Text::Mono.font(), text_w);
    ui.painter().galley_with_override_text_color(egui::pos2(rect.left() + t::SPACE_3, rect.center().y - galley.size().y / 2.0), galley, t::ACCENT_TEAL_TEXT);
    let (icon, color) = if copied { (crate::icons::CHECK, t::SUCCESS) } else { (crate::icons::COPY, t::TEXT_SECONDARY) };
    ui.painter().text(icon_rect.center(), Align2::CENTER_CENTER, icon, crate::icons::font(16.0), color);
    let icon_hit = response.interact_pointer_pos().is_some_and(|p| icon_rect.contains(p));
    let ctrl_c = response.has_focus() && ui.input(|i| i.modifiers.command && i.key_pressed(Key::C));
    if response.double_clicked() || (response.clicked() && icon_hit) || ctrl_c {
        copy_with_feedback(ui, id, value);
    }
    if response.has_focus() {
        crate::widgets::paint_focus(ui, rect, t::RADIUS_MD);
    }
    let tip = if copied { kit.copied.clone() } else { kit.copy.clone() };
    response.on_hover_text(tip)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hauteur occupée par un champ avec libellé, dessiné dans une zone défilante.
    fn field_height_in_scroll_area() -> f32 {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut height = 0.0;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(440.0).auto_shrink([false, true]).show(ui, |ui| {
                    let mut value = String::from("Profil");
                    let r = ui.scope(|ui| TextField { label: Some("Nom"), ..Default::default() }.show(ui, &mut value)).response.rect;
                    height = r.height();
                });
            });
        });
        height
    }

    /// Un champ garde sa hauteur normale dans une zone défilante (il prenait toute la
    /// hauteur disponible : un très grand rectangle dans les fenêtres d'édition).
    #[test]
    fn field_keeps_its_height_in_a_scroll_area() {
        let h = field_height_in_scroll_area();
        assert!(h > t::FIELD_HEIGHT && h < t::FIELD_HEIGHT + 40.0, "hauteur du champ et de son libellé : {h}");
    }
}
