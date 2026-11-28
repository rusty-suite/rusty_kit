//! Navigation clavier par zones (charte, 03 Clavier).
//!
//! `Alt+1` … `Alt+5` (macOS `⌘1` … `⌘5`) vont à une zone, `F6` / `Maj+F6` passent à la
//! zone suivante / précédente, `F1` affiche l'aide. À l'entrée dans une zone : contour
//! `accent-teal` et badge « n° + nom » pendant 1 s, et le focus va au premier élément
//! que l'application a déclaré pour cette zone.

use crate::texts::texts;
use crate::theme::{margin_xy, radius, Text};
use crate::tokens as t;
use egui::{Context, Key, Modifiers, Rect, Response, Stroke, StrokeKind};

/// Zones de la charte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    /// 1 : menu (plusieurs outils) ou en-tête (une tâche).
    Menu = 0,
    /// 2 : barre d'outils.
    Toolbar = 1,
    /// 3 : contenu.
    Content = 2,
    /// 4 : barre d'état.
    Status = 3,
    /// 5 : notifications (si présentes).
    Notifications = 4,
}

const ALL: [Zone; 5] = [Zone::Menu, Zone::Toolbar, Zone::Content, Zone::Status, Zone::Notifications];
const NUM_KEYS: [Key; 5] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5];
/// Durée d'affichage du contour et du badge (charte, 03).
const BADGE_SECS: f64 = 1.0;

/// Mémorise le rectangle d'une zone pour l'image en cours. Appelé par les composants
/// communs (en-tête, menu, barre d'outils, contenu, barre d'état, notifications) : les
/// applications n'ont rien à déclarer pour que le contour s'affiche.
pub fn register_rect(ctx: &Context, zone: Zone, rect: Rect) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(("rusty_ui::zone_rect", zone as usize)), rect));
}

fn registered_rect(ctx: &Context, zone: Zone) -> Option<Rect> {
    ctx.data(|d| d.get_temp(egui::Id::new(("rusty_ui::zone_rect", zone as usize))))
}

/// État de la navigation par zones, gardé dans l'application.
#[derive(Default)]
pub struct Zones {
    active: Option<Zone>,
    entered_at: f64,
    focus_pending: bool,
    rects: [Option<Rect>; 5],
    /// Fenêtre d'aide F1 ouverte.
    pub help_open: bool,
}

impl Zones {
    /// À appeler au début de chaque image : lit `Alt+n`, `F6`, `Maj+F6` et `F1`.
    pub fn begin_frame(&mut self, ctx: &Context) {
        self.rects = [None; 5];
        let now = ctx.input(|i| i.time);
        // Alt+n ; ⌘+n sur macOS (Option+chiffre y tape des caractères spéciaux).
        let zone_mod = if cfg!(target_os = "macos") { Modifiers::COMMAND } else { Modifiers::ALT };
        let mut target = None;
        ctx.input_mut(|i| {
            for (n, key) in NUM_KEYS.iter().enumerate() {
                if i.consume_key(zone_mod, *key) {
                    target = Some(ALL[n]);
                }
            }
            if i.consume_key(Modifiers::NONE, Key::F6) {
                let cur = self.active.map_or(-1, |z| z as i32);
                target = Some(ALL[((cur + 1).rem_euclid(5)) as usize]);
            }
            if i.consume_key(Modifiers::SHIFT, Key::F6) {
                let cur = self.active.map_or(0, |z| z as i32);
                target = Some(ALL[((cur - 1).rem_euclid(5)) as usize]);
            }
            if i.consume_key(Modifiers::NONE, Key::F1) {
                self.help_open = !self.help_open;
            }
        });
        if let Some(z) = target {
            self.active = Some(z);
            self.entered_at = now;
            self.focus_pending = true;
        }
        if self.active.is_some() && now - self.entered_at < BADGE_SECS {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    /// Déclare le rectangle d'une zone (pour le contour) ; à appeler dans chaque zone.
    pub fn set_rect(&mut self, zone: Zone, rect: Rect) {
        self.rects[zone as usize] = Some(rect);
    }

    /// Donne le focus à `response` si l'utilisateur vient d'entrer dans `zone`.
    /// L'application l'appelle sur le premier élément de chaque zone.
    pub fn focus_first(&mut self, zone: Zone, response: &Response) {
        if self.focus_pending && self.active == Some(zone) {
            response.request_focus();
            self.focus_pending = false;
        }
    }

    /// À appeler en fin d'image : contour et badge de la zone entrée, aide F1.
    pub fn end_frame(&mut self, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        let kit = texts(ctx);
        if let Some(z) = self.active {
            if now - self.entered_at < BADGE_SECS {
                if let Some(rect) = self.rects[z as usize].or_else(|| registered_rect(ctx, z)) {
                    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("rusty_ui::zones")));
                    painter.rect_stroke(rect.shrink(1.0), radius(t::RADIUS_MD), Stroke::new(2.0, t::ACCENT_TEAL), StrokeKind::Inside);
                    let label = format!("{}  {}", z as usize + 1, kit.zones[z as usize]);
                    let galley = painter.layout_no_wrap(label, Text::LabelStrong.font(), t::ON_ACCENT);
                    let badge = Rect::from_min_size(rect.left_top() + egui::vec2(t::SPACE_2, t::SPACE_2), galley.size() + egui::vec2(2.0 * t::SPACE_2, 6.0));
                    painter.rect_filled(badge, radius(t::RADIUS_SM), t::ACCENT_TEAL);
                    painter.galley(badge.min + egui::vec2(t::SPACE_2, 3.0), galley, t::ON_ACCENT);
                }
            }
        }
        if self.help_open {
            self.help(ctx);
        }
    }

    /// Aide F1 : liste des touches (libellés fournis par le pack de langue, section `[kit]`).
    fn help(&mut self, ctx: &Context) {
        let kit = texts(ctx);
        let mut open = self.help_open;
        crate::chrome::dialog(
            ctx,
            "keyboard_help",
            crate::icons::KEYBOARD,
            &kit.keyboard_help,
            &mut open,
            |ui| {
                egui::Grid::new("rusty_ui::keys").num_columns(2).spacing([t::SPACE_4, t::SPACE_2]).show(ui, |ui| {
                    for (n, name) in kit.zones.iter().enumerate() {
                        key_chip(ui, &format!("Alt+{}", n + 1));
                        ui.label(Text::Body.rich(name).color(t::TEXT_SECONDARY));
                        ui.end_row();
                    }
                    for (keys, desc) in &kit.key_help {
                        key_chip(ui, keys);
                        ui.label(Text::Body.rich(desc).color(t::TEXT_SECONDARY));
                        ui.end_row();
                    }
                });
            },
            |_| {},
        );
        self.help_open = open;
    }
}

fn key_chip(ui: &mut egui::Ui, keys: &str) {
    egui::Frame::new()
        .fill(t::BG_RAISED)
        .stroke(Stroke::new(1.0, t::BORDER_STRONG))
        .corner_radius(radius(t::RADIUS_SM))
        .inner_margin(margin_xy(t::SPACE_2, 2.0))
        .show(ui, |ui| {
            ui.label(Text::Mono.rich(keys).color(t::TEXT_PRIMARY));
        });
}
