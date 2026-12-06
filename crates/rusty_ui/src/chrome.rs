//! Structure commune des fenêtres (charte, 01 Mise en page) : en-tête de la page « une
//! tâche », menu latéral et barre d'outils de la page « plusieurs outils », barre d'état,
//! fenêtres de dialogue et colonne de contenu.

use crate::texts::texts;
use crate::theme::{margin, margin_xy, radius, Text};
use crate::tokens as t;
use crate::widgets::{icon_button, icon_button_sized, paint_focus};
use egui::{Align, Color32, Context, CursorIcon, Layout, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2};
use rusty_logo::Logo;

/// Identité de l'application, fournie par elle (charte, « Ce que l'application fournit »).
#[derive(Clone, Debug)]
pub struct AppInfo {
    /// Nom affiché (ex. « Hash Checker »).
    pub name: String,
    /// Description courte, traduite.
    pub description: String,
    /// Version, lue depuis `Cargo.toml` (`env!("CARGO_PKG_VERSION")`).
    pub version: String,
}

/// Actions des boutons communs (Langue, Paramètres, À propos, mise à jour).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChromeAction {
    None,
    Language,
    Settings,
    About,
    Update,
}

fn panel_frame() -> egui::Frame {
    egui::Frame::new().fill(t::BG_PANEL).inner_margin(margin_xy(t::SPACE_4, 0.0))
}

fn version_chip(ui: &mut Ui, version: &str) {
    egui::Frame::new()
        .fill(t::BG_RAISED)
        .corner_radius(radius(t::RADIUS_PILL))
        .inner_margin(margin_xy(t::SPACE_2, 2.0))
        .show(ui, |ui| {
            ui.label(Text::MonoSmall.rich(format!("v{version}")).color(t::TEXT_SECONDARY));
        });
}

/// Bouton Langue : code de la langue active (ex. « FR »), infobulle traduite.
fn language_button(ui: &mut Ui, lang_code: &str) -> bool {
    let kit = texts(ui.ctx());
    let galley = ui.painter().layout_no_wrap(lang_code.to_owned(), Text::LabelStrong.font(), Color32::WHITE);
    let size = Vec2::new((galley.size().x + 2.0 * t::SPACE_2).max(t::ICON_BUTTON), t::ICON_BUTTON);
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    let hot = r.hovered() || r.has_focus();
    if hot {
        ui.painter().rect_filled(rect, radius(t::RADIUS_MD), t::BG_RAISED);
    }
    ui.painter().rect_stroke(rect, radius(t::RADIUS_MD), Stroke::new(1.0, t::BORDER_STRONG), StrokeKind::Inside);
    ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, if hot { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY });
    if r.has_focus() {
        paint_focus(ui, rect, t::RADIUS_MD);
    }
    r.on_hover_text(kit.language.clone()).on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// En-tête de la page « une tâche » (fiche AppHeader) : logo 32 px avec point de statut,
/// nom, description, puce de version, puis Langue et rouage Paramètres à droite.
pub fn app_header(ctx: &Context, logo: &mut Logo, info: &AppInfo, lang_code: &str) -> ChromeAction {
    let mut action = ChromeAction::None;
    let panel = egui::TopBottomPanel::top("rusty_ui::header")
        .exact_height(t::HEADER_HEIGHT)
        .frame(panel_frame().stroke(Stroke::new(1.0, t::BORDER)))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                rusty_logo::ui::logo(ui, logo, 32.0);
                ui.add_space(t::SPACE_2);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.horizontal(|ui| {
                        ui.label(Text::AppName.rich(&info.name).color(t::TEXT_PRIMARY));
                        version_chip(ui, &info.version);
                    });
                    ui.label(Text::Caption.rich(&info.description).color(t::TEXT_SECONDARY));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let kit = texts(ui.ctx());
                    if icon_button_sized(ui, crate::icons::GEAR, &kit.settings, 18.0).clicked() {
                        action = ChromeAction::Settings;
                    }
                    if language_button(ui, lang_code) {
                        action = ChromeAction::Language;
                    }
                });
            });
        });
    crate::keyboard::register_rect(ctx, crate::keyboard::Zone::Menu, panel.response.rect);
    // Ctrl+, : Paramètres (charte, 03).
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Comma)) {
        action = ChromeAction::Settings;
    }
    action
}

/// État affiché dans la barre d'état.
pub struct StatusInfo<'a> {
    /// `Some(true)` en ligne, `Some(false)` hors ligne, `None` pas encore vérifié.
    pub online: Option<bool>,
    /// État des packs de langue (ex. « 7 langues »), traduit.
    pub languages: &'a str,
    /// Version disponible, si une mise à jour existe.
    pub update: Option<&'a str>,
    pub version: &'a str,
}

/// Élément propre à l'application dans la barre d'état (serveur connecté, dernier
/// enregistrement…) : icône facultative et texte, en mono si c'est une adresse ou une heure.
pub struct StatusExtra<'a> {
    pub icon: Option<&'a str>,
    pub icon_color: Color32,
    pub text: &'a str,
    pub mono: bool,
    /// Infobulle ; un élément avec infobulle est cliquable.
    pub hover: Option<&'a str>,
}

/// Réponse de [`status_bar_with`].
#[derive(Debug, PartialEq, Eq)]
pub struct StatusResponse {
    pub action: ChromeAction,
    /// Élément supplémentaire cliqué.
    pub extra: Option<usize>,
}

/// Barre d'état (fiche StatusBar). Renvoie `ChromeAction::Update` au clic sur la mise à jour.
pub fn status_bar(ctx: &Context, s: &StatusInfo<'_>) -> ChromeAction {
    status_bar_with(ctx, s, &[]).action
}

/// Barre d'état avec les éléments propres à l'application, placés après les langues.
pub fn status_bar_with(ctx: &Context, s: &StatusInfo<'_>, extras: &[StatusExtra<'_>]) -> StatusResponse {
    let mut action = ChromeAction::None;
    let mut extra_clicked = None;
    let kit = texts(ctx);
    let panel = egui::TopBottomPanel::bottom("rusty_ui::statusbar")
        .exact_height(t::STATUSBAR_HEIGHT)
        .frame(panel_frame().stroke(Stroke::new(1.0, t::BORDER)))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                let (dot, label) = match s.online {
                    Some(true) => (t::SUCCESS, kit.online.as_str()),
                    Some(false) => (t::TEXT_MUTED, kit.offline.as_str()),
                    None => (t::WARNING, ""),
                };
                let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, dot);
                if !label.is_empty() {
                    ui.label(Text::Caption.rich(label).color(t::TEXT_SECONDARY));
                }
                ui.separator();
                ui.label(Text::Caption.rich(s.languages).color(t::TEXT_SECONDARY));
                for (i, e) in extras.iter().enumerate() {
                    ui.separator();
                    let r = ui
                        .horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = t::SPACE_1;
                            if let Some(icon) = e.icon {
                                ui.label(crate::icons::rich(icon, 13.0).color(e.icon_color));
                            }
                            let style = if e.mono { Text::MonoSmall } else { Text::Caption };
                            ui.label(style.rich(e.text).color(t::TEXT_SECONDARY));
                        })
                        .response;
                    if let Some(h) = e.hover {
                        let r = ui.interact(r.rect, ui.id().with(("rusty_ui::status_extra", i)), Sense::click()).on_hover_text(h).on_hover_cursor(CursorIcon::PointingHand);
                        if r.clicked() {
                            extra_clicked = Some(i);
                        }
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(Text::MonoSmall.rich(format!("v{}", s.version)).color(t::TEXT_MUTED));
                    if let Some(v) = s.update {
                        let text = kit.update_available.replace("{version}", v);
                        let galley = ui.painter().layout_no_wrap(text, Text::Caption.font(), Color32::WHITE);
                        let (rect, r) = ui.allocate_exact_size(galley.size() + Vec2::new(2.0 * t::SPACE_2, 6.0), Sense::click());
                        ui.painter().rect_filled(rect, radius(t::RADIUS_SM), if r.hovered() { t::ACCENT_RUST_HOVER } else { t::ACCENT_RUST });
                        ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, t::ON_ACCENT);
                        if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            action = ChromeAction::Update;
                        }
                    }
                });
            });
        });
    crate::keyboard::register_rect(ctx, crate::keyboard::Zone::Status, panel.response.rect);
    StatusResponse { action, extra: extra_clicked }
}

// ── Menu latéral (page « plusieurs outils ») ─────────────────────────────────

/// Section du menu latéral : icône (constante de [`crate::icons`]) et libellé traduit.
pub struct SidebarItem<'a> {
    pub icon: &'a str,
    pub label: &'a str,
}

/// Section du menu avec ses marques : nombre (`count`, en mono à droite : documents ouverts…)
/// et alerte (`alert` non lues : pastille rouge avec le nombre, point rouge menu réduit).
pub struct SidebarEntry<'a> {
    pub icon: &'a str,
    pub label: &'a str,
    pub count: Option<usize>,
    pub alert: usize,
}

/// Menu latéral réductible (fiche Sidebar). `collapsed` est mémorisé par l'application
/// dans ses réglages.
pub fn sidebar(ctx: &Context, logo: &mut Logo, info: &AppInfo, items: &[SidebarItem<'_>], selected: &mut usize, collapsed: &mut bool) -> ChromeAction {
    let entries: Vec<SidebarEntry> = items.iter().map(|i| SidebarEntry { icon: i.icon, label: i.label, count: None, alert: 0 }).collect();
    sidebar_entries(ctx, logo, info, &entries, selected, collapsed)
}

/// Menu latéral dont les sections portent un nombre ou une alerte (voir [`SidebarEntry`]).
pub fn sidebar_entries(ctx: &Context, logo: &mut Logo, info: &AppInfo, items: &[SidebarEntry<'_>], selected: &mut usize, collapsed: &mut bool) -> ChromeAction {
    let mut action = ChromeAction::None;
    let kit = texts(ctx);
    let width = if *collapsed { t::SIDEBAR_COLLAPSED } else { t::SIDEBAR_WIDTH };
    let panel = egui::SidePanel::left("rusty_ui::sidebar")
        .exact_width(width)
        .resizable(false)
        .frame(egui::Frame::new().fill(t::BG_PANEL).stroke(Stroke::new(1.0, t::BORDER)).inner_margin(margin(t::SPACE_2)))
        .show(ctx, |ui| {
            // Haut : logo, nom, version, flèche de réduction.
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), t::HEADER_HEIGHT - t::SPACE_2), Layout::left_to_right(Align::Center), |ui| {
                rusty_logo::ui::logo(ui, logo, 32.0);
                if !*collapsed {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(Text::LabelStrong.rich(&info.name).color(t::TEXT_PRIMARY));
                        ui.label(Text::MonoSmall.rich(format!("v{}", info.version)).color(t::TEXT_MUTED));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(ui, crate::icons::CARET_LEFT, &kit.collapse_menu).clicked() {
                            *collapsed = true;
                        }
                    });
                }
            });
            if *collapsed && icon_button(ui, crate::icons::CARET_RIGHT, &kit.expand_menu).clicked() {
                *collapsed = false;
            }
            ui.add_space(t::SPACE_2);

            let bottom_h = 2.0 * 34.0 + t::SPACE_4;
            egui::ScrollArea::vertical()
                .max_height((ui.available_height() - bottom_h).max(0.0))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (i, item) in items.iter().enumerate() {
                        let r = menu_item(ui, item.icon, item.label, i == *selected, *collapsed);
                        paint_marks(ui, r.rect, item.count, item.alert, *collapsed);
                        if r.clicked() {
                            *selected = i;
                        }
                    }
                });
            // Clavier dans le menu : ↑ ↓ changent de section, ← réduit, → agrandit.
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                if menu_item(ui, crate::icons::INFO, &kit.about, false, *collapsed).clicked() {
                    action = ChromeAction::About;
                }
                if menu_item(ui, crate::icons::GLOBE, &kit.language, false, *collapsed).clicked() {
                    action = ChromeAction::Language;
                }
            });
        });
    crate::keyboard::register_rect(ctx, crate::keyboard::Zone::Menu, panel.response.rect);
    action
}

/// Nombre et alerte d'une section du menu (menu ouvert : à droite ; réduit : point rouge
/// en haut à droite de l'icône).
fn paint_marks(ui: &Ui, rect: egui::Rect, count: Option<usize>, alert: usize, collapsed: bool) {
    let p = ui.painter();
    if collapsed {
        if alert > 0 {
            p.circle_filled(egui::pos2(rect.center().x + 9.0, rect.top() + 9.0), 4.0, t::DANGER);
        }
        return;
    }
    let right = rect.right() - t::SPACE_3;
    if alert > 0 {
        let text = if alert > 99 { "99+".to_string() } else { alert.to_string() };
        let g = p.layout_no_wrap(text, Text::Caption.font(), Color32::WHITE);
        let w = (g.size().x + 8.0).max(18.0);
        let pill = egui::Rect::from_center_size(egui::pos2(right - w / 2.0, rect.center().y), Vec2::new(w, 18.0));
        p.rect_filled(pill, radius(9.0), t::DANGER);
        p.galley(pill.center() - g.size() / 2.0, g, Color32::WHITE);
    } else if let Some(n) = count {
        p.text(egui::pos2(right, rect.center().y), egui::Align2::RIGHT_CENTER, n.to_string(), Text::MonoSmall.font(), t::TEXT_MUTED);
    }
}

/// Élément du menu : 34 px, icône 16 px ; actif = fond bg-raised, texte 600, trait orange 3 px.
fn menu_item(ui: &mut Ui, icon: &str, label: &str, active: bool, collapsed: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
    let hot = r.hovered() || r.has_focus();
    if active || hot {
        ui.painter().rect_filled(rect, radius(t::RADIUS_MD), t::BG_RAISED);
    }
    if active {
        let bar = egui::Rect::from_min_size(rect.left_top(), Vec2::new(3.0, rect.height()));
        ui.painter().rect_filled(bar, radius(1.5), t::ACCENT_RUST);
    }
    let color = if active || hot { t::TEXT_PRIMARY } else { t::TEXT_SECONDARY };
    let icon_x = if collapsed { rect.center().x } else { rect.left() + t::SPACE_3 + 8.0 };
    ui.painter().text(egui::pos2(icon_x, rect.center().y), egui::Align2::CENTER_CENTER, icon, crate::icons::font(16.0), color);
    if !collapsed {
        let font = if active { Text::LabelStrong.font() } else { Text::Label.font() };
        let galley = crate::fields::elided(ui, label, font, rect.width() - 44.0);
        ui.painter().galley_with_override_text_color(egui::pos2(rect.left() + 36.0, rect.center().y - galley.size().y / 2.0), galley, color);
    }
    if r.has_focus() {
        paint_focus(ui, rect, t::RADIUS_MD);
    }
    let r = if collapsed { r.on_hover_text(label) } else { r };
    r.on_hover_cursor(CursorIcon::PointingHand)
}

/// Barre d'outils de la page « plusieurs outils » : titre de la section à gauche, actions
/// de l'application à droite, séparateur, puis rouage Paramètres tout à droite.
pub fn toolbar(ctx: &Context, title: &str, actions: impl FnOnce(&mut Ui)) -> ChromeAction {
    toolbar_titled(ctx, title, None, actions)
}

/// Barre d'outils dont le titre est suivi d'un badge (nature du document ouvert : modèle,
/// copie, partagée…).
pub fn toolbar_titled(ctx: &Context, title: &str, badge: Option<(&str, crate::marks::BadgeKind)>, actions: impl FnOnce(&mut Ui)) -> ChromeAction {
    let mut action = ChromeAction::None;
    let panel = egui::TopBottomPanel::top("rusty_ui::toolbar")
        .exact_height(t::HEADER_HEIGHT)
        .frame(egui::Frame::new().fill(t::BG_WINDOW).stroke(Stroke::new(1.0, t::BORDER)).inner_margin(margin_xy(t::SPACE_6, 0.0)))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(Text::Heading.rich(title).color(t::TEXT_PRIMARY));
                if let Some((text, kind)) = badge {
                    crate::marks::badge(ui, text, kind);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let kit = texts(ui.ctx());
                    if icon_button_sized(ui, crate::icons::GEAR, &kit.settings, 18.0).clicked() {
                        action = ChromeAction::Settings;
                    }
                    ui.separator();
                    actions(ui);
                });
            });
        });
    crate::keyboard::register_rect(ctx, crate::keyboard::Zone::Toolbar, panel.response.rect);
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Comma)) {
        action = ChromeAction::Settings;
    }
    action
}

/// Zone de contenu centrale : marge space-6 ; pour la page « une tâche », colonne centrée
/// de largeur `content-max` au maximum. Défilement propre à la zone.
pub fn content(ctx: &Context, single_task: bool, add: impl FnOnce(&mut Ui)) {
    let panel = egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(t::BG_WINDOW).inner_margin(margin(t::SPACE_6)))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = t::SPACE_4;
                if single_task {
                    let w = ui.available_width().min(t::CONTENT_MAX);
                    let pad = (ui.available_width() - w) / 2.0;
                    ui.horizontal(|ui| {
                        ui.add_space(pad);
                        ui.vertical(|ui| {
                            ui.set_width(w);
                            add(ui);
                        });
                    });
                } else {
                    add(ui);
                }
            });
        });
    crate::keyboard::register_rect(ctx, crate::keyboard::Zone::Content, panel.response.rect);
}

/// Carte ou panneau : fond bg-panel, bordure, rayon radius-lg, padding space-4.
pub fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(t::BG_PANEL)
        .stroke(Stroke::new(1.0, t::BORDER))
        .corner_radius(radius(t::RADIUS_LG))
        .inner_margin(margin(t::SPACE_4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

/// Largeur réservée au contrôle d'une ligne de réglage (slider à 2 positions avec
/// son libellé, liste, bouton).
pub const SETTING_CONTROL_WIDTH: f32 = 200.0;

/// Ligne de réglage : libellé à gauche, contrôle à droite (charte, 01).
pub fn setting_row(ui: &mut Ui, label: &str, help: Option<&str>, control: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        // Le contrôle est dessiné après le texte : on lui réserve sa place pour qu'un
        // texte d'aide long passe à la ligne au lieu de glisser sous le contrôle.
        let text_width = (ui.available_width() - SETTING_CONTROL_WIDTH).max(120.0);
        ui.vertical(|ui| {
            ui.set_max_width(text_width);
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(Text::Body.rich(label).color(t::TEXT_PRIMARY));
            if let Some(h) = help {
                ui.label(Text::Caption.rich(h).color(t::TEXT_MUTED));
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), control);
    });
}

/// Ligne de réglage « Rechercher les mises à jour » (slider On/Off). Retourne `true` si la
/// valeur a changé (l'application sauvegarde alors ses réglages). Libellés : clés
/// `kit.check_updates`, `kit.check_updates_help`, `kit.update_on`, `kit.update_off`.
pub fn update_toggle_row(ui: &mut Ui, enabled: &mut bool, label: &str, help: &str, on: &str, off: &str) -> bool {
    let before = *enabled;
    setting_row(ui, label, Some(help), |ui| {
        crate::widgets::slider2(ui, enabled, if before { on } else { off });
    });
    *enabled != before
}

/// Séparateur fin `border` entre deux lignes de réglage.
pub fn row_separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, radius(0.0), t::BORDER);
}

// ── Fenêtres de dialogue ─────────────────────────────────────────────────────

/// Fenêtre de dialogue modale (fiche Dialog) : voile sombre, rayon radius-xl, en-tête
/// avec icône, titre et bouton fermer ; pied avec actions alignées à droite (principale
/// en dernier). `Échap` ou le bouton fermer mettent `open` à `false`.
/// Place laissée autour du corps d'un dialogue : marges, en-tête, pied et écart au bord.
const DIALOG_CHROME: f32 = 2.0 * t::SPACE_6 + 3.0 * t::SPACE_4 + 2.0 * 40.0 + 2.0 * t::SPACE_6;

/// Hauteur maximale du corps d'un dialogue pour un écran de hauteur `screen` (au moins 160 px).
pub(crate) fn dialog_body_max_height(screen: f32) -> f32 {
    (screen - DIALOG_CHROME).max(160.0)
}

pub fn dialog(ctx: &Context, id: &str, icon: &str, title: &str, open: &mut bool, body: impl FnOnce(&mut Ui), footer: impl FnOnce(&mut Ui)) {
    if !*open {
        return;
    }
    let kit = texts(ctx);
    let modal = egui::Modal::new(egui::Id::new(("rusty_ui::dialog", id)))
        .backdrop_color(crate::theme::black(0.6))
        .frame(
            egui::Frame::new()
                .fill(t::BG_PANEL)
                .stroke(Stroke::new(1.0, t::BORDER))
                .corner_radius(radius(t::RADIUS_XL))
                .shadow(ctx.style().visuals.window_shadow)
                .inner_margin(margin(t::SPACE_6)),
        )
        .show(ctx, |ui| {
            ui.set_min_width(360.0);
            ui.set_max_width(560.0);
            ui.horizontal(|ui| {
                ui.label(crate::icons::rich(icon, 20.0).color(t::TEXT_SECONDARY));
                ui.label(Text::Heading.rich(title).color(t::TEXT_PRIMARY));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, crate::icons::CLOSE, &kit.close).clicked() {
                        *open = false;
                    }
                });
            });
            ui.add_space(t::SPACE_4);
            // Corps défilant, borné à la hauteur de l'écran : sur un petit écran (ou avec une
            // mise à l'échelle élevée), le titre, la croix et les boutons restent visibles.
            ScrollArea::vertical()
                .id_salt(("rusty_ui::dialog_body", id))
                .max_height(dialog_body_max_height(ui.ctx().screen_rect().height()))
                .auto_shrink([false, true])
                .show(ui, body);
            ui.add_space(t::SPACE_4);
            ui.with_layout(Layout::right_to_left(Align::Center), footer);
        });
    if modal.should_close() {
        *open = false;
    }
}

#[cfg(test)]
mod dialog_tests {
    use super::dialog_body_max_height;

    #[test]
    fn dialog_body_fits_the_screen() {
        // Écran 1080p à 150 % : environ 700 px logiques ; le corps laisse la place au reste.
        let h = dialog_body_max_height(700.0);
        assert!(h < 700.0 && h > 400.0, "{h}");
        // Très petit écran : jamais moins que 160 px.
        assert_eq!(dialog_body_max_height(100.0), 160.0);
    }
}
