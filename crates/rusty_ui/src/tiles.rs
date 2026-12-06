//! Vignettes de choix (charte, composant ChoiceTiles) : 2 à 4 options exclusives montrées
//! côte à côte, chacune avec une icône, un libellé court et, au besoin, une légende d'une
//! ligne. Remplace un groupe de boutons radio ou une liste déroulante quand le choix
//! change la suite de la page (ex. « Fichiers / Dossier / Dossier et sous-dossiers »).

use crate::theme::{radius, Text};
use crate::tokens as t;
use crate::widgets::paint_focus;
use egui::{Align2, CursorIcon, Sense, Stroke, Ui, Vec2, WidgetInfo, WidgetType};

/// Une option : icône (phosphor), libellé, légende facultative.
#[derive(Clone, Copy, Debug)]
pub struct Tile<'a> {
    pub icon: &'a str,
    pub label: &'a str,
    pub caption: Option<&'a str>,
}

/// Hauteur d'une vignette : icône, libellé et une ligne de légende.
const TILE_HEIGHT: f32 = 76.0;

/// Affiche les vignettes sur toute la largeur disponible ; renvoie `true` si le choix a
/// changé. Clavier : Tab pour aller d'une vignette à l'autre, Entrée ou Espace pour choisir.
pub fn choice_tiles(ui: &mut Ui, selected: &mut usize, tiles: &[Tile]) -> bool {
    choice_tiles_with(ui, selected, tiles, &[])
}

/// Comme [`choice_tiles`], avec des vignettes indisponibles : `disabled[i]` donne la raison
/// (affichée au survol) ; la vignette est grisée et ne peut pas être choisie.
pub fn choice_tiles_with(ui: &mut Ui, selected: &mut usize, tiles: &[Tile], disabled: &[Option<&str>]) -> bool {
    let before = *selected;
    if tiles.is_empty() {
        return false;
    }
    let gap = t::SPACE_2;
    let width = ((ui.available_width() - gap * (tiles.len() - 1) as f32) / tiles.len() as f32).max(64.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (i, tile) in tiles.iter().enumerate() {
            let reason = disabled.get(i).copied().flatten();
            let sense = if reason.is_some() { Sense::hover() } else { Sense::click() };
            let (rect, response) = ui.allocate_exact_size(Vec2::new(width, TILE_HEIGHT), sense);
            response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, reason.is_none(), *selected == i, tile.label));
            if response.clicked() && reason.is_none() {
                *selected = i;
            }
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let on = *selected == i;
            let hovered = response.hovered() || response.has_focus();
            let (fill, stroke) = match (on, hovered) {
                (true, _) => (t::BG_RAISED, Stroke::new(1.5, t::ACCENT_RUST)),
                (false, true) => (t::BG_RAISED, Stroke::new(1.0, t::BORDER_STRONG)),
                (false, false) => (t::BG_PANEL, Stroke::new(1.0, t::BORDER)),
            };
            let painter = ui.painter();
            painter.rect(rect, radius(t::RADIUS_LG), fill, stroke, egui::StrokeKind::Inside);
            let icon_color = if on { t::ACCENT_RUST } else { t::TEXT_SECONDARY };
            painter.text(rect.center_top() + Vec2::new(0.0, 20.0), Align2::CENTER_CENTER, tile.icon, crate::icons::font(20.0), icon_color);
            let text_color = if on { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY };
            painter.text(rect.center_top() + Vec2::new(0.0, 44.0), Align2::CENTER_CENTER, tile.label, Text::LabelStrong.font(), text_color);
            if let Some(caption) = tile.caption {
                painter.text(rect.center_top() + Vec2::new(0.0, 62.0), Align2::CENTER_CENTER, caption, Text::Caption.font(), t::TEXT_MUTED);
            }
            if response.has_focus() {
                paint_focus(ui, rect, t::RADIUS_LG);
            }
            if let Some(r) = reason {
                // Voile : la vignette reste lisible mais visiblement indisponible.
                ui.painter().rect_filled(rect, radius(t::RADIUS_LG), crate::theme::black(0.45));
                response.on_hover_text(r);
            } else {
                response.on_hover_cursor(CursorIcon::PointingHand);
            }
        }
    });
    *selected != before
}
