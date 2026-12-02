//! Aide clavier par la touche F1 (charte, section 03) :
//!
//! - au repos : rien ;
//! - **appui court** : la fenêtre d'aide s'ouvre (ou se ferme), avec les raccourcis du
//!   programme puis ceux communs à la suite ;
//! - **F1 maintenue** : tant qu'elle reste enfoncée, l'élément survolé affiche son
//!   raccourci dans une petite étiquette.
//!
//! Utilisation : `KeyHelp::begin_frame` au début de chaque image, `shortcut_hint` sur
//! chaque bouton qui a un raccourci, `help_window` pour la fenêtre.

use crate::theme::{radius, Text};
use crate::tokens as t;
use egui::{Context, Id, Key, Order, Response, Stroke, Vec2};

/// Durée au-delà de laquelle l'appui sur F1 est « maintenu » (secondes).
const HOLD_SECS: f64 = 0.35;

fn hold_id() -> Id {
    Id::new("rusty_ui::help::hold")
}

/// État de la touche F1. Un seul par fenêtre.
#[derive(Default)]
pub struct KeyHelp {
    pressed_at: Option<f64>,
    hold: bool,
    /// Fenêtre d'aide ouverte (à passer à `help_window`).
    pub open: bool,
}

impl KeyHelp {
    /// À appeler au début de chaque image, avant de dessiner les éléments.
    pub fn begin_frame(&mut self, ctx: &Context) {
        let (down, now) = ctx.input(|i| (i.key_down(Key::F1), i.time));
        if down {
            let since = *self.pressed_at.get_or_insert(now);
            if !self.hold && now - since >= HOLD_SECS {
                self.hold = true;
            }
            // Redessin pendant l'appui : bascule en mode maintenu sans attendre la souris.
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        } else if self.pressed_at.take().is_some() {
            if !self.hold {
                self.open = !self.open;
            }
            self.hold = false;
        }
        let hold = self.hold;
        ctx.data_mut(|d| d.insert_temp(hold_id(), hold));
    }

    /// F1 est-elle maintenue (étiquettes de raccourci affichées) ?
    pub fn holding(&self) -> bool {
        self.hold
    }
}

/// Associe un raccourci (ex. « Ctrl+S ») à un élément : affiché sur l'élément survolé
/// tant que F1 est maintenue. Renvoie la réponse pour l'enchaînement.
pub fn shortcut_hint(response: Response, keys: &str) -> Response {
    let ctx = response.ctx.clone();
    let holding = ctx.data(|d| d.get_temp::<bool>(hold_id())).unwrap_or(false);
    if holding && response.hovered() && !keys.is_empty() {
        let layer = egui::LayerId::new(Order::Tooltip, Id::new("rusty_ui::help::hint"));
        let painter = ctx.layer_painter(layer);
        let font = Text::Mono.font();
        let galley = painter.layout_no_wrap(keys.to_owned(), font, t::TEXT_PRIMARY);
        let size = galley.size() + Vec2::new(t::SPACE_2 * 2.0, t::SPACE_1 * 2.0);
        // Au-dessus de l'élément, centrée ; en dessous s'il touche le haut de la fenêtre.
        let mut pos = response.rect.center_top() - Vec2::new(size.x / 2.0, size.y + t::SPACE_1);
        if pos.y < ctx.screen_rect().top() {
            pos.y = response.rect.bottom() + t::SPACE_1;
        }
        let rect = egui::Rect::from_min_size(pos, size);
        painter.rect(rect, radius(t::RADIUS_SM), t::BG_RAISED, Stroke::new(1.0, t::ACCENT_RUST), egui::StrokeKind::Inside);
        painter.galley(rect.min + Vec2::new(t::SPACE_2, t::SPACE_1), galley, t::TEXT_PRIMARY);
    }
    response
}

/// Clés communes de la suite (`kit.help.<clé>` et `kit.help.<clé>_keys`).
const COMMON: [&str; 11] = ["help", "zones", "tab", "escape", "enter", "space", "main", "settings", "copy", "edit", "refresh"];

/// Fenêtre d'aide : raccourcis du programme (`(touches, action)`), puis ceux de la suite.
pub fn help_window(ctx: &Context, help: &mut KeyHelp, tr: &dyn Fn(&str) -> String, app_shortcuts: &[(String, String)]) {
    let mut open = help.open;
    crate::chrome::dialog(
        ctx,
        "keyboard_help",
        crate::icons::phosphor::KEYBOARD,
        &tr("kit.keyboard_help"),
        &mut open,
        |ui| {
            egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                let rows = |ui: &mut egui::Ui, id: &str, list: Vec<(String, String)>| {
                    egui::Grid::new(("rusty_ui::help", id)).num_columns(2).spacing([t::SPACE_4, t::SPACE_2]).show(ui, |ui| {
                        for (keys, action) in list {
                            ui.label(Text::Mono.rich(keys).color(t::ACCENT_TEAL_TEXT));
                            ui.label(Text::Body.rich(action).color(t::TEXT_PRIMARY));
                            ui.end_row();
                        }
                    });
                };
                if !app_shortcuts.is_empty() {
                    rows(ui, "app", app_shortcuts.to_vec());
                    ui.add_space(t::SPACE_3);
                    crate::chrome::row_separator(ui);
                    ui.add_space(t::SPACE_3);
                }
                let common = COMMON.iter().map(|k| (tr(&format!("kit.help.{k}_keys")), tr(&format!("kit.help.{k}")))).collect();
                rows(ui, "common", common);
                ui.add_space(t::SPACE_3);
                ui.label(Text::Caption.rich(tr("kit.help_hold")).color(t::TEXT_MUTED));
            });
        },
        |_| {},
    );
    help.open = open;
}
