//! Retours : bannière, notifications, barre de progression.
//! Fiches de la charte : Banner, Toast, ProgressBar ; règles de la section 02.

use crate::texts::texts;
use crate::theme::{margin, margin_xy, radius, Text};
use crate::tokens as t;
use egui::{Align2, Color32, Context, CursorIcon, Id, Sense, Stroke, Ui, Vec2};

/// Nature d'un message (couleurs de la bannière et de la notification).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Success,
    Error,
    Warning,
    Info,
}

impl Tone {
    fn icon(self) -> &'static str {
        match self {
            Tone::Success => crate::icons::CHECK,
            Tone::Error => crate::icons::ERROR,
            Tone::Warning => crate::icons::WARNING,
            Tone::Info => crate::icons::INFO,
        }
    }
    fn color(self) -> Color32 {
        match self {
            Tone::Success => t::SUCCESS,
            Tone::Error => t::DANGER,
            Tone::Warning => t::WARNING,
            Tone::Info => t::ACCENT_TEAL,
        }
    }
    fn bg(self) -> (Color32, Color32) {
        match self {
            Tone::Success => (t::SUCCESS_BG, t::SUCCESS_BORDER),
            Tone::Error => (t::DANGER_BG, t::DANGER_BORDER),
            Tone::Warning => (t::WARNING_BG, t::WARNING_BORDER),
            Tone::Info => (t::INFO_BG, t::INFO_BORDER),
        }
    }
}

/// Bannière de résultat dans le contenu (fiche Banner) : fond teinté, icône à la couleur
/// d'état, texte neutre. Elle reste jusqu'à la prochaine action.
pub fn banner(ui: &mut Ui, tone: Tone, title: &str, text: Option<&str>) {
    let (bg, border) = tone.bg();
    // Largeur bornée à la partie *visible* de la page : la largeur disponible peut la
    // dépasser (carte élargie par un long contenu, zone défilante), et le bandeau sortait
    // alors du cadre, son texte coupé. Le texte passe à la ligne dans cette largeur.
    let visible = ui.clip_rect().right() - ui.cursor().left();
    let outer = ui.available_width().min(visible).max(BANNER_MIN_WIDTH);
    // Marges intérieures et trait du cadre (1 point de chaque côté) retirés.
    let inner = outer - 2.0 * t::SPACE_4 - 2.0;
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(radius(t::RADIUS_LG))
        .inner_margin(margin(t::SPACE_4))
        .show(ui, |ui| {
            ui.set_width(inner);
            ui.set_max_width(inner);
            ui.horizontal_top(|ui| {
                ui.label(crate::icons::rich(tone.icon(), 20.0).color(tone.color()));
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width());
                    ui.add(egui::Label::new(Text::BodyStrong.rich(title).color(t::TEXT_PRIMARY)).wrap());
                    if let Some(text) = text {
                        ui.add(egui::Label::new(Text::Body.rich(text).color(t::TEXT_SECONDARY)).wrap());
                    }
                });
            });
        });
}

/// Largeur minimale d'un bandeau (une fenêtre très étroite reste lisible).
const BANNER_MIN_WIDTH: f32 = 160.0;

// ── Notifications ────────────────────────────────────────────────────────────

/// Action proposée dans une notification dépliée (Réessayer, Journal…).
#[derive(Clone, Debug)]
pub struct ToastAction {
    pub id: &'static str,
    pub label: String,
}

#[derive(Clone, Debug)]
struct Toast {
    id: u64,
    tone: Tone,
    title: String,
    text: String,
    actions: Vec<ToastAction>,
    /// Temps restant affiché (s), `None` = reste jusqu'à fermeture.
    remaining: Option<f64>,
    expanded: bool,
}

/// Pile de notifications en bas à droite (fiche Toast) : 3 visibles au maximum, la plus
/// récente en bas, minuteur en pause au survol. Chaque notification doit aussi être écrite
/// au journal par l'application.
#[derive(Default)]
pub struct Toasts {
    items: Vec<Toast>,
    next_id: u64,
    last_time: Option<f64>,
}

/// Nombre maximal de notifications visibles.
pub const MAX_VISIBLE_TOASTS: usize = 3;

impl Toasts {
    /// Ajoute une notification. Durée : réussite et info 4 s, avertissement 8 s,
    /// erreur jusqu'à fermeture (charte, 02).
    pub fn push(&mut self, tone: Tone, title: impl Into<String>, text: impl Into<String>) -> u64 {
        let remaining = match tone {
            Tone::Success | Tone::Info => Some(4.0),
            Tone::Warning => Some(8.0),
            Tone::Error => None,
        };
        self.push_with(tone, title.into(), text.into(), remaining, Vec::new())
    }

    /// Notification persistante avec actions (ex. mise à jour disponible).
    pub fn push_with(&mut self, tone: Tone, title: String, text: String, remaining: Option<f64>, actions: Vec<ToastAction>) -> u64 {
        self.next_id += 1;
        self.items.push(Toast { id: self.next_id, tone, title, text, actions, remaining, expanded: false });
        self.next_id
    }

    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|t| t.id != id);
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Affiche la pile au-dessus de la barre d'état. Renvoie l'action cliquée, s'il y en a une.
    pub fn show(&mut self, ctx: &Context) -> Option<(u64, &'static str)> {
        let now = ctx.input(|i| i.time);
        let dt = self.last_time.map_or(0.0, |l| now - l);
        self.last_time = Some(now);
        let kit = texts(ctx);
        let mut clicked = None;
        let mut close = Vec::new();
        let start = self.items.len().saturating_sub(MAX_VISIBLE_TOASTS);
        let mut any_timer = false;

        let area = egui::Area::new(Id::new("rusty_ui::toasts"))
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-t::SPACE_4, -(t::STATUSBAR_HEIGHT + t::SPACE_4)))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_max_width(360.0);
                for toast in &mut self.items[start..] {
                    let frame = egui::Frame::new()
                        .fill(t::BG_RAISED)
                        .stroke(Stroke::new(1.0, t::BORDER_STRONG))
                        .corner_radius(radius(8.0))
                        .shadow(ctx.style().visuals.popup_shadow)
                        .inner_margin(margin_xy(t::SPACE_3, t::SPACE_3))
                        .show(ui, |ui| {
                            ui.set_width(336.0);
                            ui.horizontal_top(|ui| {
                                ui.label(crate::icons::rich(toast.tone.icon(), 18.0).color(toast.tone.color()));
                                ui.vertical(|ui| {
                                    ui.set_width(270.0);
                                    ui.label(Text::LabelStrong.rich(&toast.title).color(t::TEXT_PRIMARY));
                                    if !toast.text.is_empty() {
                                        let long = toast.text.len() > 60 || !toast.actions.is_empty();
                                        if !long || toast.expanded {
                                            ui.label(Text::Label.rich(&toast.text).color(t::TEXT_SECONDARY));
                                            ui.horizontal_wrapped(|ui| {
                                                for a in &toast.actions {
                                                    if crate::widgets::button(ui, &a.label, crate::widgets::ButtonKind::Secondary).clicked() {
                                                        clicked = Some((toast.id, a.id));
                                                    }
                                                }
                                            });
                                        } else {
                                            let first: String = toast.text.chars().take(48).collect();
                                            ui.label(Text::Label.rich(format!("{first}…")).color(t::TEXT_SECONDARY));
                                        }
                                        if long {
                                            let l = if toast.expanded { &kit.show_less } else { &kit.show_more };
                                            if crate::widgets::button(ui, l, crate::widgets::ButtonKind::Link).clicked() {
                                                toast.expanded = !toast.expanded;
                                            }
                                        }
                                    }
                                });
                            });
                        });
                    let rect = frame.response.rect;
                    // Rond × de 20 px : repos border, survol border-strong, clic danger.
                    let close_rect = egui::Rect::from_center_size(rect.right_top() + Vec2::new(-14.0, 14.0), Vec2::splat(20.0));
                    let r = ui.interact(close_rect, Id::new(("toast_close", toast.id)), Sense::click());
                    let fill = if r.is_pointer_button_down_on() { t::DANGER } else if r.hovered() { t::BORDER_STRONG } else { t::BORDER };
                    ui.painter().circle_filled(close_rect.center(), 10.0, fill);
                    ui.painter().text(close_rect.center(), Align2::CENTER_CENTER, crate::icons::CLOSE, crate::icons::font(12.0), t::TEXT_PRIMARY);
                    if r.on_hover_text(kit.close.clone()).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        close.push(toast.id);
                    }
                    // Minuteur en pause au survol.
                    let hovered = ui.rect_contains_pointer(rect);
                    if let Some(rem) = toast.remaining.as_mut() {
                        if !hovered {
                            *rem -= dt;
                        }
                        any_timer = true;
                        if *rem <= 0.0 {
                            close.push(toast.id);
                        }
                    }
                    ui.add_space(t::SPACE_2);
                }
            });
        if !self.items.is_empty() {
            crate::keyboard::register_rect(ctx, crate::keyboard::Zone::Notifications, area.response.rect);
        }
        self.items.retain(|t| !close.contains(&t.id));
        if any_timer {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        clicked
    }
}

// ── Barre de progression ─────────────────────────────────────────────────────

/// Étape du détail d'une barre de progression (même source que le journal).
#[derive(Clone, Debug)]
pub struct Step {
    pub label: String,
    /// Heure « HH:MM:SS » si l'étape a commencé.
    pub time: Option<String>,
    pub state: StepState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Done,
    Current,
    Pending,
}

/// Barre « travail en cours » (fiche BusyBar) : même gabarit que la barre de progression
/// (6 px), un segment de couleur `progress` y glisse en continu. Pour une opération dont la
/// durée est inconnue (téléchargement, installation) : montre que le programme travaille.
pub fn busy_bar(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, radius(3.0), t::BORDER);
    // Segment d'un tiers de la largeur, aller-retour doux (période 1,6 s).
    let time = ui.input(|i| i.time);
    let phase = ((time / 1.6).fract() * std::f64::consts::TAU).sin() as f32 * 0.5 + 0.5;
    let seg = rect.width() / 3.0;
    let x = rect.left() + (rect.width() - seg) * phase;
    painter.rect_filled(egui::Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(seg, rect.height())), radius(3.0), t::PROGRESS);
    ui.ctx().request_repaint();
}

/// Ligne « travail en cours » : indicateur qui tourne et texte, puis barre animée.
pub fn working(ui: &mut Ui, label: &str) {
    ui.horizontal(|ui| {
        ui.add(egui::Spinner::new().size(16.0).color(t::PROGRESS));
        ui.label(Text::Label.rich(label).color(t::TEXT_PRIMARY));
    });
    busy_bar(ui);
}

/// Barre de progression cliquable (fiche ProgressBar) : 6 px, remplissage `progress`
/// (puis `success` à 100 %). Clic ou `Entrée` : déroule le détail horodaté.
pub fn progress_bar(ui: &mut Ui, id_salt: impl std::hash::Hash, fraction: f32, label: &str, right: &str, steps: &[Step]) {
    let id = ui.make_persistent_id(id_salt);
    let mut open: bool = ui.ctx().data(|d| d.get_temp(id).unwrap_or(false));
    let response = ui
        .vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(Text::Label.rich(label).color(t::TEXT_PRIMARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(Text::Mono.rich(right).color(t::TEXT_SECONDARY));
                });
            });
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
            let f = fraction.clamp(0.0, 1.0);
            ui.painter().rect_filled(rect, radius(3.0), t::BORDER);
            let fill = if f >= 1.0 { t::SUCCESS } else { t::PROGRESS };
            ui.painter().rect_filled(rect.with_max_x(rect.left() + rect.width() * f), radius(3.0), fill);
        })
        .response;
    let r = ui.interact(response.rect, id.with("click"), Sense::click());
    if r.clicked() {
        open = !open;
    }
    if r.has_focus() {
        crate::widgets::paint_focus(ui, response.rect, t::RADIUS_SM);
    }
    r.on_hover_cursor(CursorIcon::PointingHand);
    ui.ctx().data_mut(|d| d.insert_temp(id, open));
    if open && !steps.is_empty() {
        egui::Frame::new()
            .fill(t::BG_INPUT)
            .corner_radius(radius(t::RADIUS_MD))
            .inner_margin(margin(t::SPACE_2))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for s in steps {
                    let color = match s.state {
                        StepState::Done => t::TEXT_SECONDARY,
                        StepState::Current => t::PROGRESS,
                        StepState::Pending => t::TEXT_MUTED,
                    };
                    let time = s.time.as_deref().unwrap_or("        ");
                    ui.label(Text::MonoSmall.rich(format!("{time}  {}", s.label)).color(color));
                }
            });
    }
}

#[cfg(test)]
mod banner_tests {
    use super::*;

    /// Un bandeau dans une zone plus large que la partie visible (carte élargie par un long
    /// contenu) reste dans la partie visible : il ne déborde plus du cadre.
    #[test]
    fn banner_stays_inside_the_visible_page() {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let (mut right, mut clip) = (0.0, 0.0);
        let text = "This card gave itself a backup address (169.254.x.x): the DHCP server did not answer. Renew the lease, or check the connection.";
        let _ = ctx.run(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 400.0))), ..Default::default() }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                clip = ui.clip_rect().right();
                // Contenu plus large que la page (comme une grille aux longues valeurs).
                ui.allocate_ui(egui::vec2(1400.0, 300.0), |ui| {
                    ui.set_min_width(1400.0);
                    let r = ui.scope(|ui| banner(ui, Tone::Warning, "No DHCP answer", Some(text))).response.rect;
                    right = r.right();
                });
            });
        });
        assert!(right <= clip + 0.5, "bandeau jusqu'à {right}, partie visible jusqu'à {clip}");
    }
}
