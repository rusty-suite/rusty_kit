//! Calendrier (fiche Calendar) : bouton icône qui ouvre un mois en grille sous lui ; un
//! clic sur un jour écrit la date dans le champ de l'application (format `jj.mm.aaaa`).
//!
//! Le bouton se place à côté de n'importe quel champ de texte (formulaire, feuille d'un
//! éditeur, panneau) : la saisie au clavier reste possible, le calendrier ne fait que
//! proposer. Les dates sont lues dans les formats courants (`jj.mm.aaaa`, `jj/mm/aaaa`,
//! `aaaa-mm-jj`) pour ouvrir le calendrier sur la date déjà saisie.
//!
//! Aucune dépendance de date : calendrier grégorien calculé ici (jours du mois, jour de la
//! semaine), date du jour lue depuis l'horloge du système (UTC).

use crate::texts::texts;
use crate::theme::{radius, Text};
use crate::tokens as t;
use egui::{Align2, Id, Sense, Stroke, StrokeKind, Ui, Vec2};

/// Date du calendrier grégorien (année, mois 1–12, jour 1–31).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    /// Date valide seulement (mois 1–12, jour existant dans ce mois).
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        ((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)).then_some(Self { year, month, day })
    }

    /// Lit `jj.mm.aaaa`, `jj/mm/aaaa`, `jj-mm-aaaa` ou `aaaa-mm-jj` (espaces ignorés).
    pub fn parse(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.trim().split(['.', '/', '-']).map(str::trim).collect();
        if parts.len() != 3 || parts.iter().any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_digit())) {
            return None;
        }
        let n = |s: &str| s.parse::<i64>().ok();
        let (a, b, c) = (n(parts[0])?, n(parts[1])?, n(parts[2])?);
        let (y, m, d) = if parts[0].len() == 4 { (a, b, c) } else { (c, b, a) };
        Self::new(i32::try_from(y).ok()?, u32::try_from(m).ok()?, u32::try_from(d).ok()?)
    }

    /// Format de la suite : `jj.mm.aaaa`.
    pub fn format(self) -> String {
        format!("{:02}.{:02}.{:04}", self.day, self.month, self.year)
    }

    /// Date du jour (horloge du système, UTC).
    pub fn today() -> Self {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        from_days((secs / 86_400) as i64)
    }

    /// Jour de la semaine, 0 = lundi … 6 = dimanche.
    pub fn weekday(self) -> u32 {
        // Jours depuis le 1.1.1970 (un jeudi : 3).
        ((days_from_civil(self) + 3).rem_euclid(7)) as u32
    }
}

/// Nombre de jours d'un mois (février des années bissextiles compris).
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}

// Conversions jours ⇄ date (algorithme « civil » de H. Hinnant, domaine public).
fn days_from_civil(d: Date) -> i64 {
    let y = d.year as i64 - i64::from(d.month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = d.month as i64;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d.day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn from_days(z: i64) -> Date {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
    Date { year, month, day }
}

/// Mois affiché dans le calendrier ouvert (mémorisé par bouton).
#[derive(Clone, Copy)]
struct Shown {
    year: i32,
    month: u32,
}

/// Bouton calendrier : ouvre le mois de la date saisie dans `value` (sinon le mois en
/// cours) ; un clic sur un jour remplace `value` par `jj.mm.aaaa`. Renvoie `true` quand
/// `value` a changé. `size` : côté du bouton (la hauteur d'une ligne de la feuille ou
/// `tokens::ICON_BUTTON`).
pub fn calendar_button(ui: &mut Ui, id_salt: impl std::hash::Hash, value: &mut String, size: f32) -> bool {
    let id = ui.make_persistent_id(("rusty_ui::calendar", id_salt));
    let kit = texts(ui.ctx());
    let (rect, button) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let open = ui.memory(|m| m.is_popup_open(id));
    let color = if open || button.hovered() { t::ACCENT_TEAL_TEXT } else { t::TEXT_SECONDARY };
    if button.hovered() {
        ui.painter().rect_filled(rect, radius(t::RADIUS_SM), t::BG_RAISED);
    }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, crate::icons::phosphor::CALENDAR_BLANK, crate::icons::font(size * 0.7), color);
    if button.has_focus() {
        crate::widgets::paint_focus(ui, rect, t::RADIUS_SM);
    }
    let button = button.on_hover_text(kit.calendar.clone());
    if button.clicked() {
        // Ouverture : mois de la date saisie, sinon mois en cours.
        let start = Date::parse(value).unwrap_or_else(Date::today);
        ui.data_mut(|d| d.insert_temp(id.with("shown"), Shown { year: start.year, month: start.month }));
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let mut changed = false;
    egui::popup::popup_below_widget(ui, id, &button, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
        if let Some(d) = month_grid(ui, id, Date::parse(value), &kit) {
            *value = d.format();
            changed = true;
            ui.memory_mut(|m| m.close_popup());
        }
    });
    changed
}

/// Grille du mois : en-tête (‹ Mois année ›), jours de la semaine, jours ; « Aujourd'hui ».
fn month_grid(ui: &mut Ui, id: Id, selected: Option<Date>, kit: &crate::texts::KitTexts) -> Option<Date> {
    let today = Date::today();
    let mut shown: Shown = ui.data(|d| d.get_temp(id.with("shown"))).unwrap_or(Shown { year: today.year, month: today.month });
    let cell = 30.0;
    let mut picked = None;
    ui.set_width(cell * 7.0 + t::SPACE_2);
    ui.horizontal(|ui| {
        if crate::widgets::icon_button_sized(ui, crate::icons::phosphor::CARET_LEFT, &kit.previous_month, 14.0).clicked() {
            (shown.year, shown.month) = if shown.month == 1 { (shown.year - 1, 12) } else { (shown.year, shown.month - 1) };
        }
        let name = kit.months.get(shown.month as usize - 1).cloned().unwrap_or_default();
        let title = format!("{name} {}", shown.year);
        ui.allocate_ui_with_layout(Vec2::new(cell * 5.0 - t::SPACE_2, 24.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
            ui.label(Text::BodyStrong.rich(title).color(t::TEXT_PRIMARY));
        });
        if crate::widgets::icon_button_sized(ui, crate::icons::phosphor::CARET_RIGHT, &kit.next_month, 14.0).clicked() {
            (shown.year, shown.month) = if shown.month == 12 { (shown.year + 1, 1) } else { (shown.year, shown.month + 1) };
        }
    });
    ui.add_space(t::SPACE_1);
    // Jours de la semaine (lundi en premier, usage européen).
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for w in &kit.weekdays {
            ui.allocate_ui_with_layout(Vec2::new(cell, 18.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                ui.label(Text::Caption.rich(w).color(t::TEXT_MUTED));
            });
        }
    });
    let first = Date { year: shown.year, month: shown.month, day: 1 }.weekday();
    let days = days_in_month(shown.year, shown.month);
    let weeks = (first + days).div_ceil(7);
    for week in 0..weeks {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for col in 0..7 {
                let (rect, r) = ui.allocate_exact_size(Vec2::splat(cell), Sense::click());
                let n = week * 7 + col;
                if n < first || n >= first + days {
                    continue;
                }
                let date = Date { year: shown.year, month: shown.month, day: n - first + 1 };
                let is_sel = selected == Some(date);
                let cell_rect = rect.shrink(2.0);
                if is_sel {
                    ui.painter().rect_filled(cell_rect, radius(t::RADIUS_SM), t::ACCENT_TEAL);
                } else if r.hovered() {
                    ui.painter().rect_filled(cell_rect, radius(t::RADIUS_SM), t::BG_RAISED);
                }
                if date == today && !is_sel {
                    ui.painter().rect_stroke(cell_rect, radius(t::RADIUS_SM), Stroke::new(1.0, t::ACCENT_TEAL), StrokeKind::Inside);
                }
                let color = if is_sel { t::BG_WINDOW } else if col >= 5 { t::TEXT_SECONDARY } else { t::TEXT_PRIMARY };
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, date.day.to_string(), Text::Body.font(), color);
                if r.clicked() {
                    picked = Some(date);
                }
            }
        });
    }
    ui.add_space(t::SPACE_1);
    if crate::widgets::button(ui, &kit.today, crate::widgets::ButtonKind::Link).clicked() {
        picked = Some(today);
    }
    ui.data_mut(|d| d.insert_temp(id.with("shown"), shown));
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_formats() {
        let d = Date::new(2026, 12, 9).unwrap();
        for s in ["09.12.2026", "9.12.2026", "09/12/2026", "2026-12-09", " 9 . 12 . 2026 "] {
            assert_eq!(Date::parse(s), Some(d), "{s}");
        }
        assert_eq!(Date::parse("31.02.2026"), None);
        assert_eq!(Date::parse("demain"), None);
        assert_eq!(d.format(), "09.12.2026");
    }

    #[test]
    fn calendar_math() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2100, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        // 9.12.2026 est un mercredi ; 1.1.1970 un jeudi.
        assert_eq!(Date::new(2026, 12, 9).unwrap().weekday(), 2);
        assert_eq!(Date::new(1970, 1, 1).unwrap().weekday(), 3);
        for z in [-1000, 0, 365, 20_000, 60_000] {
            assert_eq!(days_from_civil(from_days(z)), z);
        }
    }
}
