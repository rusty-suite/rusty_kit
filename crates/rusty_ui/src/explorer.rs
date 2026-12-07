//! Explorateur de fichiers intégré (charte, 12 Explorateur et éditeur de pages) : le même
//! écran pour une source locale et pour un serveur.
//!
//! ```text
//! barre :  source_switch │ breadcrumb ............ recherche │ server_chip
//! ├ arbre (tree_group, tree_row) ┬ tableau (file_table, drop_strip) ┬ aperçu (detail_row…) ┤
//! ```
//!
//! Les composants ne savent rien des fichiers : l'application leur donne des libellés et
//! applique ce qu'ils renvoient (clic, ouverture, dépliage…). Ainsi un explorateur local
//! (`std::fs`) et un explorateur distant (API d'un serveur) partagent tout l'affichage.

use crate::marks::{badge, mini_progress, BadgeKind};
use crate::theme::{margin, margin_xy, radius, Text};
use crate::tokens as t;
use crate::widgets::{paint_focus, switch};
use egui::{Align2, Color32, CursorIcon, Key, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::path::PathBuf;

use crate::icons::phosphor as ph;

// ── Barre de l'explorateur ──────────────────────────────────────────────────

/// Sélecteur de source Local ⇄ Serveur (fiche SourceSwitch) : un slider 2 positions entre
/// ses deux libellés ; la valeur active est en gras. `available` faux (aucun serveur) :
/// bloqué sur Local, grisé, cadenas sur le second libellé. Renvoie `true` si la source change.
pub fn source_switch(ui: &mut Ui, server: &mut bool, available: bool, local: &str, remote: &str) -> bool {
    let before = *server;
    if !available {
        *server = false;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = t::SPACE_2 + 2.0;
        let side = |ui: &mut Ui, icon: &str, text: &str, active: bool, enabled: bool| -> Response {
            let font = if active { Text::LabelStrong.font() } else { Text::Label.font() };
            let color = if !enabled { t::TEXT_MUTED.gamma_multiply(0.7) } else if active { t::TEXT_PRIMARY } else { t::TEXT_MUTED };
            let r = ui.add(egui::Label::new(egui::RichText::new(format!("{icon}  {text}")).font(font).color(color)).sense(Sense::click()));
            if enabled { r.on_hover_cursor(CursorIcon::PointingHand) } else { r }
        };
        if side(ui, ph::DESKTOP, local, !*server, available).clicked() && available {
            *server = false;
        }
        ui.add_enabled_ui(available, |ui| switch(ui, server, remote));
        let icon = if available { ph::CLOUD } else { ph::LOCK };
        if side(ui, icon, remote, *server, available).clicked() && available {
            *server = true;
        }
    });
    *server != before
}

/// Segments montrés au plus par le fil d'Ariane : au-delà, ceux du milieu deviennent « … »
/// (le premier et les derniers restent : d'où l'on vient, où l'on est).
const CRUMBS_MAX: usize = 4;

/// Fil d'Ariane (fiche Breadcrumb) : segments cliquables en lien teal, séparés par ›, le
/// dernier en gras. `mono` : chemin local en JetBrains Mono (charte : chemins en mono).
/// Un chemin long est replié : premier segment, « … » (chemin complet au survol), derniers
/// segments. Renvoie l'indice du segment cliqué.
pub fn breadcrumb(ui: &mut Ui, segments: &[&str], mono: bool) -> Option<usize> {
    let mut clicked = None;
    let hidden = segments.len().saturating_sub(CRUMBS_MAX);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = t::SPACE_1;
        let last = segments.len().saturating_sub(1);
        for (i, seg) in segments.iter().enumerate() {
            if hidden > 0 && (1..=hidden).contains(&i) {
                if i == 1 {
                    ui.label(crate::icons::rich(ph::CARET_RIGHT, 12.0).color(t::TEXT_MUTED));
                    ui.label(Text::Body.rich("…").color(t::TEXT_MUTED)).on_hover_text(segments.join(" › "));
                }
                continue;
            }
            if i > 0 {
                ui.label(crate::icons::rich(ph::CARET_RIGHT, 12.0).color(t::TEXT_MUTED));
            }
            let style = match (mono, i == last) {
                (true, _) => Text::Mono,
                (false, true) => Text::BodyStrong,
                (false, false) => Text::Body,
            };
            if i == last {
                ui.label(style.rich(*seg).color(t::TEXT_PRIMARY));
            } else {
                let rich = style.rich(*seg).color(t::ACCENT_TEAL_TEXT).underline();
                if ui.add(egui::Label::new(rich).sense(Sense::click())).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    clicked = Some(i);
                }
            }
        }
    });
    clicked
}

/// Réponse de la puce serveur.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ChipResponse {
    /// Clic sur l'adresse : l'application ouvre sa page des serveurs.
    pub clicked: bool,
    /// Clic sur la cloche.
    pub bell: bool,
}

/// Puce du serveur connecté (fiche ServerChip) : nuage vert, adresse en mono, compte, cloche
/// des notifications (`unread` non lues, `ringing` : oscillation).
pub fn server_chip(ui: &mut Ui, address: &str, account: &str, unread: usize, ringing: bool, bell_tip: &str) -> ChipResponse {
    let mut out = ChipResponse::default();
    egui::Frame::new()
        .fill(t::BG_INPUT)
        .stroke(Stroke::new(1.0, t::BORDER))
        .corner_radius(radius(t::RADIUS_MD))
        .inner_margin(margin_xy(t::SPACE_2, 2.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t::SPACE_2;
                let r = ui
                    .horizontal(|ui| {
                        ui.label(crate::icons::rich(ph::CLOUD_CHECK, 16.0).color(t::SUCCESS));
                        ui.label(Text::Mono.rich(address).color(t::TEXT_PRIMARY));
                        if !account.is_empty() {
                            ui.label(Text::Caption.rich(format!("· {account}")).color(t::TEXT_MUTED));
                        }
                    })
                    .response;
                let r = ui.interact(r.rect, ui.id().with("rusty_ui::server_chip"), Sense::click());
                out.clicked = r.on_hover_cursor(CursorIcon::PointingHand).clicked();
                out.bell = crate::notify::bell_button(ui, unread, ringing, bell_tip).clicked();
            });
        });
    out
}

// ── Arbre ───────────────────────────────────────────────────────────────────

/// Titre d'un groupe de l'arbre (« Accès rapide », « Dossiers du serveur »…).
pub fn tree_group(ui: &mut Ui, title: &str) {
    ui.add_space(t::SPACE_2);
    ui.label(Text::Overline.rich(title.to_uppercase()).color(t::TEXT_MUTED));
}

/// Une rangée de l'arbre.
#[derive(Clone, Copy, Debug)]
pub struct TreeRow<'a> {
    /// Niveau (retrait de 20 par niveau).
    pub depth: usize,
    pub icon: &'a str,
    pub icon_color: Color32,
    pub label: &'a str,
    /// Nombre affiché à droite (mono).
    pub count: Option<usize>,
    /// `None` : feuille ; `Some(ouvert)` : dossier dépliable.
    pub expanded: Option<bool>,
    pub active: bool,
    /// Lecture seule : cadenas après le libellé.
    pub locked: bool,
}

impl<'a> TreeRow<'a> {
    /// Rangée simple (accès rapide) : icône neutre, sans flèche.
    pub fn leaf(icon: &'a str, label: &'a str) -> Self {
        TreeRow { depth: 0, icon, icon_color: t::TEXT_SECONDARY, label, count: None, expanded: None, active: false, locked: false }
    }

    /// Dossier dépliable (icône orange, ouverte si dépliée ou active).
    pub fn folder(depth: usize, label: &'a str, expanded: bool) -> Self {
        let icon = if expanded { ph::FOLDER_OPEN } else { ph::FOLDER };
        TreeRow { depth, icon, icon_color: t::ACCENT_RUST, label, count: None, expanded: Some(expanded), active: false, locked: false }
    }
}

/// Ce qu'a fait l'utilisateur sur une rangée.
#[derive(Clone, Debug)]
pub struct TreeResponse {
    /// Clic (ou `Entrée`) : sélectionner / ouvrir l'emplacement.
    pub clicked: bool,
    /// Flèche cliquée (ou `→` / `←`) : déplier ou replier.
    pub toggled: bool,
    pub response: Response,
}

/// Rangée de l'arbre (fiche Tree) : 28 de haut, flèche, icône, libellé, nombre. Active :
/// `bg-raised` et trait orange de 3 à gauche (même rendu que le menu latéral).
pub fn tree_row(ui: &mut Ui, row: &TreeRow) -> TreeResponse {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), t::TREE_ROW), Sense::click());
    let mut toggled = false;
    let mut clicked = response.clicked();
    let indent = row.depth as f32 * 20.0;
    // Feuille au premier niveau (accès rapide) : pas de place réservée à la flèche.
    let caret_w = if row.expanded.is_none() && row.depth == 0 { 0.0 } else { 16.0 };
    let caret = Rect::from_min_size(Pos2::new(rect.left() + t::SPACE_2 + indent, rect.top()), Vec2::new(caret_w, rect.height()));
    if row.expanded.is_some() && response.clicked() && response.interact_pointer_pos().is_some_and(|p| caret.contains(p)) {
        toggled = true;
        clicked = false;
    }
    if response.has_focus() {
        let (enter, right, left) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::ArrowRight), i.key_pressed(Key::ArrowLeft)));
        clicked |= enter;
        if let Some(open) = row.expanded {
            toggled |= (right && !open) || (left && open);
        }
    }
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let hot = response.hovered() || response.has_focus();
        if row.active || hot {
            p.rect_filled(rect, radius(t::RADIUS_MD), t::BG_RAISED);
        }
        if row.active {
            p.rect_filled(Rect::from_min_size(rect.left_top(), Vec2::new(3.0, rect.height())), radius(1.5), t::ACCENT_RUST);
        }
        if let Some(open) = row.expanded {
            let icon = if open { ph::CARET_DOWN } else { ph::CARET_RIGHT };
            p.text(caret.center(), Align2::CENTER_CENTER, icon, crate::icons::font(12.0), t::TEXT_MUTED);
        }
        let x_icon = caret.right() + if caret_w > 0.0 { t::SPACE_1 } else { 0.0 } + 8.0;
        p.text(Pos2::new(x_icon, rect.center().y), Align2::CENTER_CENTER, row.icon, crate::icons::font(16.0), row.icon_color);
        let count_w = if row.count.is_some() { 28.0 } else { 0.0 };
        let lock_w = if row.locked { 18.0 } else { 0.0 };
        let font = if row.active { Text::LabelStrong.font() } else { Text::Label.font() };
        let color = if row.active || hot { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY };
        let label_x = x_icon + 8.0 + t::SPACE_2;
        let g = crate::fields::elided(ui, row.label, font, (rect.right() - label_x - count_w - lock_w - t::SPACE_2).max(10.0));
        let gw = g.size().x;
        p.galley_with_override_text_color(Pos2::new(label_x, rect.center().y - g.size().y / 2.0), g, color);
        if row.locked {
            p.text(Pos2::new(label_x + gw + 10.0, rect.center().y), Align2::CENTER_CENTER, ph::LOCK, crate::icons::font(12.0), t::TEXT_MUTED);
        }
        if let Some(n) = row.count {
            p.text(Pos2::new(rect.right() - t::SPACE_2, rect.center().y), Align2::RIGHT_CENTER, n.to_string(), Text::MonoSmall.font(), t::TEXT_MUTED);
        }
        if response.has_focus() {
            paint_focus(ui, rect, t::RADIUS_MD);
        }
    }
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    TreeResponse { clicked, toggled, response }
}

// ── Tableau du contenu d'un dossier ─────────────────────────────────────────

/// Colonne fixe du tableau (après l'icône et le nom, qui prend la place restante).
#[derive(Clone, Copy, Debug)]
pub struct Column<'a> {
    pub title: &'a str,
    pub width: f32,
}

/// Largeur minimale de la colonne du nom avant de masquer des colonnes.
const NAME_MIN: f32 = 120.0;

/// Contenu d'une cellule.
#[derive(Clone, Debug)]
pub enum Cell {
    Empty,
    Text(String),
    /// Texte en mono (dates, tailles).
    Mono(String),
    Badge(String, BadgeKind),
    /// (fait, total) : mini-barre verte et nombre.
    Progress(usize, usize),
}

/// Une rangée.
#[derive(Clone, Debug)]
pub struct TableRow {
    pub icon: &'static str,
    pub icon_color: Color32,
    pub name: String,
    /// Seconde ligne sous le nom (nom de fichier en mono).
    pub sub: Option<String>,
    /// Une cellule par colonne fixe.
    pub cells: Vec<Cell>,
    /// Estompée et non cliquable (ex. listes affichées pour se repérer dans « Enregistrer »).
    pub dimmed: bool,
    /// Infobulle de la rangée.
    pub hover: Option<String>,
}

/// Ce qu'a fait l'utilisateur dans le tableau.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct TableEvents {
    /// Clic : sélectionner (l'aperçu se remplit).
    pub clicked: Option<usize>,
    /// Double-clic ou `Entrée` : ouvrir.
    pub opened: Option<usize>,
}

/// Tableau d'un dossier (fiche FileTable) dans une carte : en-tête en légende, rangées de
/// `table-row`, séparées par `border`. Sélection : `bg-raised` et contour `accent-teal`.
/// `menu` remplit le menu du clic droit de la rangée `i` (actions permises).
pub fn file_table(ui: &mut Ui, id: &str, name_title: &str, columns: &[Column], rows: &[TableRow], selected: Option<usize>, mut menu: impl FnMut(&mut Ui, usize)) -> TableEvents {
    let mut ev = TableEvents::default();
    let gap = t::SPACE_2;
    // Fenêtre étroite : les dernières colonnes disparaissent avant que le nom devienne illisible.
    let room = ui.available_width() - 2.0 * t::SPACE_3 - 28.0 - gap;
    let mut shown = columns.len();
    while shown > 0 && room - columns[..shown].iter().map(|c| c.width + gap).sum::<f32>() < NAME_MIN {
        shown -= 1;
    }
    let columns = &columns[..shown];
    let fixed: f32 = columns.iter().map(|c| c.width + gap).sum();
    egui::Frame::new()
        .fill(t::BG_PANEL)
        .stroke(Stroke::new(1.0, t::BORDER))
        .corner_radius(radius(t::RADIUS_LG))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let width = ui.available_width();
            let name_w = (width - 2.0 * t::SPACE_3 - 28.0 - gap - fixed).max(80.0);
            // Position x de chaque colonne : icône, nom, puis colonnes fixes.
            let x_name = t::SPACE_3 + 28.0 + gap;
            let xs: Vec<f32> = columns.iter().scan(x_name + name_w + gap, |x, c| {
                let here = *x;
                *x += c.width + gap;
                Some(here)
            }).collect();
            // En-tête.
            let (head, _) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::hover());
            let p = ui.painter();
            p.text(Pos2::new(head.left() + x_name, head.center().y), Align2::LEFT_CENTER, name_title, Text::Caption.font(), t::TEXT_MUTED);
            for (c, x) in columns.iter().zip(&xs) {
                p.text(Pos2::new(head.left() + x, head.center().y), Align2::LEFT_CENTER, c.title, Text::Caption.font(), t::TEXT_MUTED);
            }
            p.hline(head.x_range(), head.bottom(), Stroke::new(1.0, t::BORDER));
            for (i, row) in rows.iter().enumerate() {
                // Rangée estompée : affichée pour se repérer, sans aucune interaction.
                let sense = if row.dimmed { Sense::hover() } else { Sense::click() };
                let rect = ui.allocate_exact_size(Vec2::new(width, t::TABLE_ROW), Sense::hover()).0;
                let resp = ui.interact(rect, egui::Id::new(("rusty_ui::file_table", id, i)), sense);
                if !row.dimmed {
                    if resp.double_clicked() {
                        ev.opened = Some(i);
                    } else if resp.clicked() {
                        ev.clicked = Some(i);
                    }
                    if resp.has_focus() && ui.input(|inp| inp.key_pressed(Key::Enter)) {
                        ev.opened = Some(i);
                    }
                }
                if ui.is_rect_visible(rect) {
                    let p = ui.painter();
                    let sel = selected == Some(i);
                    let hot = !row.dimmed && (resp.hovered() || resp.has_focus());
                    if sel || hot {
                        p.rect_filled(rect.shrink(1.0), radius(t::RADIUS_SM), t::BG_RAISED);
                    }
                    if sel {
                        p.rect_stroke(rect.shrink(1.0), radius(t::RADIUS_SM), Stroke::new(1.0, t::ACCENT_TEAL), StrokeKind::Inside);
                    }
                    if i + 1 < rows.len() {
                        p.hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, t::BORDER));
                    }
                    let dim = |c: Color32| if row.dimmed { c.gamma_multiply(0.5) } else { c };
                    p.text(Pos2::new(rect.left() + t::SPACE_3 + 14.0, rect.center().y), Align2::CENTER_CENTER, row.icon, crate::icons::font(18.0), dim(row.icon_color));
                    let name_color = dim(if row.dimmed { t::TEXT_MUTED } else { t::TEXT_PRIMARY });
                    let g = crate::fields::elided(ui, &row.name, Text::BodyStrong.font(), name_w);
                    match &row.sub {
                        Some(sub) => {
                            let s = crate::fields::elided(ui, sub, Text::MonoSmall.font(), name_w);
                            let top = rect.center().y - (g.size().y + s.size().y) / 2.0;
                            let gh = g.size().y;
                            p.galley_with_override_text_color(Pos2::new(rect.left() + x_name, top), g, name_color);
                            p.galley_with_override_text_color(Pos2::new(rect.left() + x_name, top + gh), s, t::TEXT_MUTED);
                        }
                        None => p.galley_with_override_text_color(Pos2::new(rect.left() + x_name, rect.center().y - g.size().y / 2.0), g, name_color),
                    }
                    for ((cell, col), x) in row.cells.iter().zip(columns).zip(&xs) {
                        let cell_rect = Rect::from_min_size(Pos2::new(rect.left() + x, rect.top()), Vec2::new(col.width, rect.height()));
                        paint_cell(ui, cell_rect, cell, row.dimmed);
                    }
                    if resp.has_focus() {
                        paint_focus(ui, rect.shrink(1.0), t::RADIUS_SM);
                    }
                }
                let resp = if let Some(h) = &row.hover { resp.on_hover_text(h) } else { resp };
                if !row.dimmed {
                    resp.context_menu(|ui| menu(ui, i));
                }
            }
        });
    ev
}

/// Dessine une cellule dans son rectangle (contenu centré verticalement, aligné à gauche).
fn paint_cell(ui: &mut Ui, rect: Rect, cell: &Cell, dimmed: bool) {
    let color = if dimmed { t::TEXT_MUTED.gamma_multiply(0.6) } else { t::TEXT_SECONDARY };
    match cell {
        Cell::Empty => {}
        Cell::Text(s) => {
            let g = crate::fields::elided(ui, s, Text::Label.font(), rect.width());
            ui.painter().galley_with_override_text_color(Pos2::new(rect.left(), rect.center().y - g.size().y / 2.0), g, color);
        }
        Cell::Mono(s) => {
            let g = crate::fields::elided(ui, s, Text::MonoSmall.font(), rect.width());
            ui.painter().galley_with_override_text_color(Pos2::new(rect.left(), rect.center().y - g.size().y / 2.0), g, t::TEXT_MUTED);
        }
        Cell::Badge(text, kind) => {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(rect.left(), rect.center().y - t::BADGE_HEIGHT / 2.0), Vec2::new(rect.width(), t::BADGE_HEIGHT))));
            badge(&mut child, text, *kind);
        }
        Cell::Progress(done, total) => {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(rect.left(), rect.center().y - 9.0), Vec2::new(rect.width(), 18.0))));
            mini_progress(&mut child, *done, *total, 52.0);
        }
    }
}

/// Zone de dépôt en bandeau sous un tableau (fiche DropStrip) : bordure pointillée, devient
/// orange quand un fichier est glissé sur la fenêtre. Renvoie les fichiers lâchés **sur elle**
/// (l'application ne doit pas les traiter une seconde fois dans son dépôt global).
pub fn drop_strip(ui: &mut Ui, text: &str, height: f32) -> Vec<PathBuf> {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let (dragging, pointer) = ui.ctx().input(|i| (!i.raw.hovered_files.is_empty(), i.pointer.hover_pos().or(i.pointer.latest_pos())));
    let over = dragging && pointer.is_some_and(|p| rect.contains(p));
    let (fill, border, color) = if over {
        (t::ACCENT_RUST_BG, t::ACCENT_RUST, t::TEXT_PRIMARY)
    } else if dragging {
        (t::BG_PANEL, t::ACCENT_TEAL, t::TEXT_PRIMARY)
    } else {
        (Color32::TRANSPARENT, t::BORDER_STRONG, t::TEXT_SECONDARY)
    };
    let p = ui.painter();
    p.rect_filled(rect, radius(t::RADIUS_LG), fill);
    let r = rect.shrink(0.75);
    let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    for w in pts.windows(2) {
        p.extend(egui::Shape::dashed_line(&[w[0], w[1]], Stroke::new(1.5, border), 6.0, 4.0));
    }
    p.text(rect.center(), Align2::CENTER_CENTER, format!("{}  {text}", ph::UPLOAD_SIMPLE), Text::Body.font(), color);
    ui.ctx().input(|i| {
        let at = i.pointer.hover_pos().or(i.pointer.latest_pos());
        if !i.raw.dropped_files.is_empty() && at.is_some_and(|p| rect.contains(p)) {
            i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect()
        } else {
            Vec::new()
        }
    })
}

// ── Aperçu ──────────────────────────────────────────────────────────────────

/// Cadre intérieur (`bg-window`, bordure, rayon 10, marge 12) : miniature d'aperçu, carte
/// « ligne sélectionnée », aide-mémoire…
pub fn inset(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(t::BG_WINDOW)
        .stroke(Stroke::new(1.0, t::BORDER))
        .corner_radius(radius(t::RADIUS_LG))
        .inner_margin(margin(t::SPACE_3))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

/// Ligne « libellé … valeur » compacte (28 de haut) d'un aperçu ; `mono` : valeur en mono
/// teal (chemins).
pub fn detail_row(ui: &mut Ui, label: &str, value: &str, mono: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
    let p = ui.painter();
    p.text(Pos2::new(rect.left(), rect.center().y), Align2::LEFT_CENTER, label, Text::Label.font(), t::TEXT_SECONDARY);
    let (font, color) = if mono { (Text::MonoSmall.font(), t::ACCENT_TEAL_TEXT) } else { (Text::Label.font(), t::TEXT_PRIMARY) };
    let label_w = p.layout_no_wrap(label.to_string(), Text::Label.font(), Color32::WHITE).size().x;
    let g = crate::fields::elided(ui, value, font, (rect.width() - label_w - t::SPACE_3).max(20.0));
    ui.painter().galley_with_override_text_color(Pos2::new(rect.right() - g.size().x, rect.center().y - g.size().y / 2.0), g, color);
    ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, t::BORDER));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Clic simulé (pointeur, bouton enfoncé puis relâché) au point `at`, une image par étape.
    fn click(ctx: &egui::Context, at: Pos2, mut frame: impl FnMut(&egui::Context)) {
        let steps = [
            vec![egui::Event::PointerMoved(at)],
            vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }],
            vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }],
        ];
        for events in steps {
            let _ = ctx.run(egui::RawInput { events, ..Default::default() }, |ctx| frame(ctx));
        }
    }

    /// Le sélecteur Local ⇄ Serveur bascule vraiment au clic (piste, puis libellés), et reste
    /// bloqué sur Local sans serveur.
    #[test]
    fn source_switch_toggles_on_click() {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut server = false;
        let mut parts: Vec<Rect> = Vec::new();
        let mut draw = |ctx: &egui::Context, server: &mut bool, available: bool, parts: &mut Vec<Rect>| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let r = ui.horizontal(|ui| source_switch(ui, server, available, "Local", "Serveur")).response;
                parts.clear();
                parts.push(r.rect);
            });
        };
        let _ = ctx.run(egui::RawInput::default(), |c| draw(c, &mut server, true, &mut parts));
        let whole = parts[0];
        // Piste au milieu du sélecteur : Local → Serveur, puis Serveur → Local.
        click(&ctx, whole.center(), |c| draw(c, &mut server, true, &mut parts));
        assert!(server, "clic sur la piste : Serveur");
        click(&ctx, whole.center(), |c| draw(c, &mut server, true, &mut parts));
        assert!(!server, "second clic : Local");
        // Libellé « Serveur » (à droite) puis « Local » (à gauche).
        click(&ctx, Pos2::new(whole.right() - 8.0, whole.center().y), |c| draw(c, &mut server, true, &mut parts));
        assert!(server, "clic sur « Serveur »");
        click(&ctx, Pos2::new(whole.left() + 8.0, whole.center().y), |c| draw(c, &mut server, true, &mut parts));
        assert!(!server, "clic sur « Local »");
        // Sans serveur : bloqué sur Local, même au clic.
        server = true;
        click(&ctx, whole.center(), |c| draw(c, &mut server, false, &mut parts));
        assert!(!server, "aucun serveur : Local");
    }

    /// Rendu sans écran de l'explorateur complet, avec et sans serveur, pendant un glisser.
    #[test]
    fn explorer_components_render() {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        for (dragging, available) in [(false, true), (true, false)] {
            let mut input = egui::RawInput::default();
            if dragging {
                input.hovered_files.push(egui::HoveredFile { path: Some("a.md".into()), ..Default::default() });
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut server = true;
                    source_switch(ui, &mut server, available, "Local", "Serveur");
                    assert_eq!(server, available);
                    assert_eq!(breadcrumb(ui, &["Serveur", "Technique", "Audits"], false), None);
                    breadcrumb(ui, &["D:", "Checklists"], true);
                    server_chip(ui, "srv.local", "compte", 2, false, "Notifications");
                    tree_group(ui, "Accès rapide");
                    tree_row(ui, &TreeRow::leaf(ph::HOUSE, "Mes listes"));
                    let mut row = TreeRow::folder(1, "Audits", true);
                    row.active = true;
                    row.count = Some(6);
                    row.locked = true;
                    tree_row(ui, &row);
                    let cols = [Column { title: "Nature", width: 96.0 }, Column { title: "Progression", width: 110.0 }, Column { title: "Modifié", width: 76.0 }];
                    let rows = vec![
                        TableRow { icon: ph::FOLDER, icon_color: t::ACCENT_RUST, name: "Archives".into(), sub: None, cells: vec![Cell::Text("dossier".into()), Cell::Empty, Cell::Mono("03.12.26".into())], dimmed: false, hover: None },
                        TableRow { icon: ph::CLIPBOARD_TEXT, icon_color: t::ACCENT_TEAL, name: "Audit".into(), sub: Some("audit.md".into()), cells: vec![Cell::Badge("Modèle".into(), BadgeKind::Info), Cell::Progress(3, 9), Cell::Empty], dimmed: true, hover: Some("x".into()) },
                    ];
                    let ev = file_table(ui, "t", "Nom", &cols, &rows, Some(0), |_, _| {});
                    assert_eq!(ev, TableEvents::default());
                    assert!(drop_strip(ui, "Glisser ici", 64.0).is_empty());
                    inset(ui, |ui| detail_row(ui, "Emplacement", "Technique/Audits", true));
                });
            });
        }
    }
}
