//! Découpage de la zone de contenu en bandes et colonnes (charte, 12 Explorateur et éditeur
//! de pages). Ordre d'appel egui : les bandes du haut, puis les colonnes gauche et droite,
//! puis la zone centrale (qui prend le reste).
//!
//! ```text
//! workspace ─┬─ top_strip (barre d'explorateur, onglets, outils…)
//!            ├─ side_column(Left)   ├─ center_area   ├─ side_column(Right)
//! ```

use crate::theme::margin_xy;
use crate::tokens as t;
use egui::{Color32, Context, Frame, Ui};

/// Largeur d'une colonne latérale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Width {
    Fixed(f32),
    /// Réglable à la souris entre `min` et `max` ; egui mémorise la largeur choisie.
    Resizable { default: f32, min: f32, max: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// Zone de travail sous la barre d'outils : sans marge (les bandes et colonnes posent les
/// leurs), inscrite comme zone « Contenu » du clavier (`Alt+3`).
pub fn workspace(ctx: &Context, add: impl FnOnce(&mut Ui)) {
    let panel = egui::CentralPanel::default().frame(Frame::new().fill(t::BG_WINDOW)).show(ctx, add);
    crate::keyboard::register_rect(ctx, crate::keyboard::Zone::Content, panel.response.rect);
}

/// Bande horizontale de hauteur fixe en haut de la zone (`explorer-bar`, `tabs-row`,
/// `tools-row`…), contenu aligné au centre verticalement, marges `space-4`.
pub fn top_strip(ui: &mut Ui, id: &str, height: f32, fill: Color32, add: impl FnOnce(&mut Ui)) {
    egui::TopBottomPanel::top(egui::Id::new(("rusty_ui::strip", id)))
        .exact_height(height)
        .frame(Frame::new().fill(fill).inner_margin(margin_xy(t::SPACE_4, 0.0)))
        .show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = t::SPACE_2;
                add(ui);
            });
        });
}

/// Bande dont la hauteur suit son contenu (bandeau d'avertissement d'un document…).
pub fn top_band(ui: &mut Ui, id: &str, fill: Color32, add: impl FnOnce(&mut Ui)) {
    egui::TopBottomPanel::top(egui::Id::new(("rusty_ui::band", id)))
        .frame(Frame::new().fill(fill).inner_margin(margin_xy(t::SPACE_4, t::SPACE_1)))
        .show_inside(ui, add);
}

/// Colonne latérale (arbre, plan, aperçu, propriétés) avec défilement propre.
pub fn side_column(ui: &mut Ui, id: &str, side: Side, width: Width, fill: Color32, add: impl FnOnce(&mut Ui)) {
    let panel = match side {
        Side::Left => egui::SidePanel::left(egui::Id::new(("rusty_ui::column", id))),
        Side::Right => egui::SidePanel::right(egui::Id::new(("rusty_ui::column", id))),
    };
    let panel = match width {
        Width::Fixed(w) => panel.resizable(false).exact_width(w),
        Width::Resizable { default, min, max } => panel.resizable(true).default_width(default).width_range(min..=max),
    };
    panel.frame(Frame::new().fill(fill).inner_margin(margin_xy(t::SPACE_3, t::SPACE_3))).show_inside(ui, |ui| {
        egui::ScrollArea::vertical().id_salt(("rusty_ui::column_scroll", id)).auto_shrink([false, false]).show(ui, add);
    });
}

/// Zone centrale : prend toute la place restante, sans défilement imposé (la vue des pages
/// gère le sien).
pub fn center_area(ui: &mut Ui, fill: Color32, pad: f32, add: impl FnOnce(&mut Ui)) {
    egui::CentralPanel::default().frame(Frame::new().fill(fill).inner_margin(margin_xy(pad, pad))).show_inside(ui, add);
}

/// Trait vertical entre deux groupes d'une bande (22 de haut, `border`).
pub fn group_separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, 22.0), egui::Sense::hover());
    ui.painter().vline(rect.center().x, rect.y_range(), egui::Stroke::new(1.0, t::BORDER));
}
