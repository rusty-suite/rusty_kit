//! Sélecteur de plage (charte) : une barre avec deux poignées, début et fin, et un
//! curseur de lecture facultatif. Sert à choisir un passage (boucle de lecture, découpe,
//! calcul limité à un moment d'une vidéo) ou n'importe quel intervalle de valeurs.
//!
//! - glisser une poignée déplace ce bout de la plage ;
//! - glisser l'intérieur de la plage la déplace en entier (même longueur) ;
//! - cliquer ou glisser ailleurs place le curseur de lecture (s'il y en a un) ;
//! - les valeurs sont arrondies au pas donné (1 pour des numéros d'image).

use crate::tokens as t;
use egui::{pos2, vec2, Color32, CursorIcon, Rect, Response, Sense, Stroke, Ui};

/// Hauteur de la barre (pixels).
const HEIGHT: f32 = 26.0;
/// Largeur de saisie d'une poignée (pixels de chaque côté).
const GRAB: f32 = 7.0;

/// Ce qui est tenu pendant un glissé (gardé d'une image à l'autre).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Start,
    End,
    /// Toute la plage, avec l'écart entre le pointeur et le début.
    Whole(f64),
    Playhead,
}

/// Résultat : la plage ou le curseur ont-ils changé ?
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RangeChange {
    pub range: bool,
    pub playhead: bool,
}

/// Barre de plage. `range` = (début, fin) dans `bounds` ; `step` > 0 arrondit les valeurs ;
/// `playhead` = curseur de lecture (facultatif), dessiné et déplaçable.
pub fn range_slider(ui: &mut Ui, id: impl std::hash::Hash, range: &mut (f64, f64), bounds: (f64, f64), step: f64, mut playhead: Option<&mut f64>) -> (Response, RangeChange) {
    let id = ui.make_persistent_id(id);
    let width = ui.available_width().max(60.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, HEIGHT), Sense::click_and_drag());
    let (lo, hi) = (bounds.0, bounds.1.max(bounds.0 + f64::EPSILON));
    let snap = |v: f64| {
        let v = v.clamp(lo, hi);
        if step > 0.0 {
            (lo + ((v - lo) / step).round() * step).clamp(lo, hi)
        } else {
            v
        }
    };
    let x_of = |v: f64| rect.left() + ((v - lo) / (hi - lo)) as f32 * rect.width();
    let v_of = |x: f32| lo + ((x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64 * (hi - lo);
    *range = (snap(range.0.min(range.1)), snap(range.1.max(range.0)));
    let mut change = RangeChange::default();

    // Début d'un glissé : ce qui est sous le pointeur.
    if let Some(p) = resp.interact_pointer_pos() {
        // Ce qui est tenu se décide une fois, là où le bouton a été enfoncé (pas à la
        // position courante, déjà éloignée quand egui reconnaît le glissé).
        if ui.data(|d| d.get_temp::<Hold>(id)).is_none() {
            let p = ui.input(|i| i.pointer.press_origin()).unwrap_or(p);
            let (xs, xe) = (x_of(range.0), x_of(range.1));
            let hold = if (p.x - xs).abs() <= GRAB && (p.x - xs).abs() <= (p.x - xe).abs() {
                Hold::Start
            } else if (p.x - xe).abs() <= GRAB {
                Hold::End
            } else if p.x > xs && p.x < xe && playhead.is_none() {
                Hold::Whole(v_of(p.x) - range.0)
            } else if playhead.is_some() {
                Hold::Playhead
            } else {
                Hold::Whole(v_of(p.x) - range.0)
            };
            ui.data_mut(|d| d.insert_temp(id, hold));
        }
        let v = v_of(p.x);
        match ui.data(|d| d.get_temp::<Hold>(id)) {
            Some(Hold::Start) => {
                let n = snap(v).min(range.1);
                change.range |= n != range.0;
                range.0 = n;
            }
            Some(Hold::End) => {
                let n = snap(v).max(range.0);
                change.range |= n != range.1;
                range.1 = n;
            }
            Some(Hold::Whole(off)) => {
                let len = range.1 - range.0;
                let start = snap((v - off).clamp(lo, hi - len));
                if start != range.0 {
                    *range = (start, snap(start + len));
                    change.range = true;
                }
            }
            Some(Hold::Playhead) => {
                if let Some(ph) = playhead.as_deref_mut() {
                    let n = snap(v);
                    change.playhead |= n != *ph;
                    *ph = n;
                }
            }
            None => {}
        }
    }
    if !resp.is_pointer_button_down_on() {
        ui.data_mut(|d| d.remove::<Hold>(id));
    }

    // Dessin : piste, plage choisie, poignées, curseur.
    let p = ui.painter_at(rect.expand(2.0));
    let track = Rect::from_min_max(pos2(rect.left(), rect.center().y - 4.0), pos2(rect.right(), rect.center().y + 4.0));
    p.rect_filled(track, 4.0, t::BG_RAISED);
    let (xs, xe) = (x_of(range.0), x_of(range.1));
    p.rect_filled(Rect::from_min_max(pos2(xs, track.top()), pos2(xe, track.bottom())), 4.0, t::ACCENT_TEAL.gamma_multiply(0.55));
    for x in [xs, xe] {
        let h = Rect::from_center_size(pos2(x, rect.center().y), vec2(6.0, HEIGHT - 4.0));
        p.rect_filled(h, 3.0, t::ACCENT_TEAL);
        p.rect_stroke(h, 3.0, Stroke::new(1.0, Color32::BLACK.gamma_multiply(0.4)), egui::StrokeKind::Inside);
    }
    if let Some(ph) = playhead.as_deref() {
        let x = x_of(*ph);
        p.line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], Stroke::new(2.0, t::TEXT_PRIMARY));
    }
    if let Some(hp) = resp.hover_pos() {
        let near = (hp.x - xs).abs() <= GRAB || (hp.x - xe).abs() <= GRAB;
        ui.ctx().set_cursor_icon(if near { CursorIcon::ResizeHorizontal } else { CursorIcon::PointingHand });
    }
    (resp, change)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, RawInput};

    fn input(events: Vec<Event>) -> RawInput {
        RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 100.0))), events, ..Default::default() }
    }

    /// Glisse de `a` à `b` (x en pixels, y au milieu de la barre) et renvoie l'état.
    fn drag(range: &mut (f64, f64), playhead: &mut f64, a: f32, b: f32) {
        let ctx = egui::Context::default();
        // Une image : renvoie le rectangle de la barre.
        let frame = |events: Vec<Event>, range: &mut (f64, f64), playhead: &mut f64| -> egui::Rect {
            let mut rect = egui::Rect::NOTHING;
            let _ = ctx.run(input(events), |ctx| {
                egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
                    rect = range_slider(ui, "r", range, (0.0, 100.0), 1.0, Some(playhead)).0.rect;
                });
            });
            rect
        };
        let rect = frame(vec![], range, playhead);
        let y = rect.center().y;
        let at = |x: f32| pos2(rect.left() + x, y);
        let press = |x: f32, down: bool| Event::PointerButton { pos: at(x), button: PointerButton::Primary, pressed: down, modifiers: Default::default() };
        frame(vec![Event::PointerMoved(at(a))], range, playhead);
        frame(vec![press(a, true)], range, playhead);
        for k in 1..=5 {
            let x = a + (b - a) * k as f32 / 5.0;
            frame(vec![Event::PointerMoved(at(x))], range, playhead);
        }
        frame(vec![press(b, false)], range, playhead);
        frame(vec![], range, playhead);
    }

    #[test]
    fn handles_move_the_ends_and_the_playhead_elsewhere() {
        // Barre de 400 px pour 0 à 100 : 4 px par unité.
        let (mut r, mut ph) = ((20.0, 60.0), 0.0);
        drag(&mut r, &mut ph, 80.0, 40.0); // poignée de début (20 → 10)
        assert_eq!(r, (10.0, 60.0));
        let (mut r2, mut ph2) = ((20.0, 60.0), 0.0);
        drag(&mut r2, &mut ph2, 240.0, 360.0); // poignée de fin (60 → 90)
        assert_eq!(r2, (20.0, 90.0));
        let (mut r3, mut ph3) = ((20.0, 60.0), 0.0);
        drag(&mut r3, &mut ph3, 300.0, 320.0); // hors plage : curseur de lecture
        assert_eq!(r3, (20.0, 60.0));
        assert_eq!(ph3, 80.0);
    }

    #[test]
    fn bounds_and_order_are_kept() {
        let (mut r, mut ph) = ((70.0, 30.0), 0.0);
        drag(&mut r, &mut ph, 300.0, 300.0);
        assert!(r.0 <= r.1, "début avant la fin : {r:?}");
        let (mut r2, mut ph2) = ((20.0, 60.0), 0.0);
        drag(&mut r2, &mut ph2, 80.0, 390.0); // début tiré au-delà de la fin : bloqué à la fin
        assert_eq!(r2, (60.0, 60.0));
    }
}
