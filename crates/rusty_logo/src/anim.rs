//! Calcul des images du logo, indépendant du moteur de rendu.
//!
//! Toutes les coordonnées sont dans le carré du logo, de 0 à 96 (voir [`crate::geometry`]).
//! Les durées et courbes reprennent celles de la charte (section 04 Animations).

use crate::geometry::*;
use crate::{Logo, LogoAnim, Status};

/// Une image du logo, prête à être dessinée.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// Déplacement du logo entier.
    pub body_offset: [f32; 2],
    /// Échelle du logo entier (x, y), autour de `pivot`.
    pub body_scale: [f32; 2],
    pub pivot: [f32; 2],
    /// Opacité globale du logo (fond compris).
    pub opacity: f32,
    /// Ombre sous le logo (animations qui rebondissent).
    pub shadow: Option<Shadow>,
    /// Opacité du remplissage du R.
    pub r_fill: f32,
    /// Fraction du contour du R déjà tracée (animations B et F), `None` sans tracé.
    pub r_stroke: Option<f32>,
    /// Opacité de la partie blanche (l'œil).
    pub eye_alpha: f32,
    /// Ouverture de l'œil : 1 ouvert, 0.08 fermé.
    pub eye_open: f32,
    /// Décalage de la pupille par rapport au centre de l'œil, `None` sans pupille.
    pub pupil: Option<[f32; 2]>,
    /// Point de statut, `None` s'il est caché.
    pub dot: Option<Dot>,
    /// Vrai tant qu'il faut redessiner.
    pub needs_repaint: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    /// Largeur relative de l'ombre (1 au sol).
    pub scale_x: f32,
    pub alpha: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
    pub center: [f32; 2],
    pub radius: f32,
    pub color: [u8; 4],
    /// Halo qui pulse pendant un traitement : (rayon, opacité).
    pub halo: Option<(f32, f32)>,
}

impl Frame {
    fn rest() -> Self {
        Frame {
            body_offset: [0.0, 0.0],
            body_scale: [1.0, 1.0],
            pivot: [48.0, 48.0],
            opacity: 1.0,
            shadow: None,
            r_fill: 1.0,
            r_stroke: None,
            eye_alpha: 1.0,
            eye_open: 1.0,
            pupil: None,
            dot: None,
            needs_repaint: false,
        }
    }
}

// ---------------------------------------------------------------------------
// Courbes et images clés

/// Courbe de Bézier cubique façon CSS `cubic-bezier(x1, y1, x2, y2)`.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let bez = |a: f32, b: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    // Recherche de t tel que bez_x(t) = x (dichotomie, suffisant pour l'affichage).
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    let mut t = x;
    for _ in 0..24 {
        let bx = bez(x1, x2, t);
        if (bx - x).abs() < 1e-5 {
            break;
        }
        if bx < x {
            lo = t;
        } else {
            hi = t;
        }
        t = 0.5 * (lo + hi);
    }
    bez(y1, y2, t)
}

#[derive(Clone, Copy)]
pub enum Ease {
    Linear,
    In,
    Out,
    InOut,
}

impl Ease {
    pub fn apply(self, t: f32) -> f32 {
        match self {
            Ease::Linear => t.clamp(0.0, 1.0),
            Ease::In => cubic_bezier(0.42, 0.0, 1.0, 1.0, t),
            Ease::Out => cubic_bezier(0.0, 0.0, 0.58, 1.0, t),
            Ease::InOut => cubic_bezier(0.42, 0.0, 0.58, 1.0, t),
        }
    }
}

/// Interpole une valeur entre des images clés `(position 0..1, valeur)`.
pub fn keys(p: f32, k: &[(f32, f32)], ease: Ease) -> f32 {
    keys_with(p, k, |_| ease)
}

/// Comme [`keys`], avec une courbe choisie par segment (indice du segment de départ).
pub fn keys_with(p: f32, k: &[(f32, f32)], ease: impl Fn(usize) -> Ease) -> f32 {
    if p <= k[0].0 {
        return k[0].1;
    }
    for i in 0..k.len() - 1 {
        let (p0, v0) = k[i];
        let (p1, v1) = k[i + 1];
        if p <= p1 {
            let local = if p1 > p0 { (p - p0) / (p1 - p0) } else { 1.0 };
            return v0 + (v1 - v0) * ease(i).apply(local);
        }
    }
    k[k.len() - 1].1
}

fn cycle(t: f32, period: f32) -> f32 {
    (t / period).fract()
}

// ---------------------------------------------------------------------------
// Briques d'animation

/// Rebond avec écrasement (D, E1, E2) : 0,9 s, hauteur 40 unités.
fn bounce(f: &mut Frame, t: f32) {
    const H: f32 = -40.0;
    let p = cycle(t, 0.9);
    let seg = |i: usize| if i < 2 { Ease::Out } else { Ease::In };
    let y = keys_with(p, &[(0.0, 0.0), (0.12, H * 0.2), (0.5, H), (0.88, H * 0.2), (1.0, 0.0)], seg);
    let sx = keys_with(p, &[(0.0, 1.14), (0.12, 0.92), (0.5, 0.97), (0.88, 0.92), (1.0, 1.14)], seg);
    let sy = keys_with(p, &[(0.0, 0.84), (0.12, 1.08), (0.5, 1.03), (0.88, 1.08), (1.0, 0.84)], seg);
    f.pivot = [48.0, 96.0];
    f.body_offset = [0.0, y];
    f.body_scale = [sx, sy];
    f.shadow = Some(Shadow {
        scale_x: keys(p, &[(0.0, 1.0), (0.5, 0.55), (1.0, 1.0)], Ease::InOut),
        alpha: keys(p, &[(0.0, 0.55), (0.5, 0.2), (1.0, 0.55)], Ease::InOut),
    });
}

/// Ombre au sol quand le logo d'une animation à rebond est arrêté.
fn shadow_at_rest(f: &mut Frame) {
    f.shadow = Some(Shadow { scale_x: 1.0, alpha: 0.55 });
}

/// Position du point en orbite (angle 0 en haut, sens horaire).
fn orbit_dot(progress: f32, color: [u8; 4]) -> Dot {
    let a = progress * std::f32::consts::TAU;
    Dot {
        center: [ORBIT_CENTER[0] + ORBIT_RADIUS * a.sin(), ORBIT_CENTER[1] - ORBIT_RADIUS * a.cos()],
        radius: ORBIT_DOT_RADIUS,
        color,
        halo: None,
    }
}

/// Regard gauche / droite de l'œil (E2) : cycle de 3,6 s, amplitude 6 unités.
fn look(t: f32) -> [f32; 2] {
    let p = cycle(t, 3.6);
    let x = keys(p, &[(0.0, 0.0), (0.14, 0.0), (0.24, -6.0), (0.44, -6.0), (0.56, 6.0), (0.76, 6.0), (0.86, 0.0), (1.0, 0.0)], Ease::InOut);
    [x, 0.0]
}

/// Clignement : deux fois par cycle, aux positions 41 % et 89 %.
fn blink(t: f32, period: f32) -> f32 {
    let p = cycle(t, period);
    keys(p, &[(0.0, 1.0), (0.38, 1.0), (0.41, 0.08), (0.44, 1.0), (0.86, 1.0), (0.89, 0.08), (0.92, 1.0), (1.0, 1.0)], Ease::Linear)
}

/// La pupille suit le point en orbite (G), synchronisée sur 1,6 s.
fn follow(t: f32) -> [f32; 2] {
    let a = cycle(t, 1.6) * std::f32::consts::TAU;
    [6.0 * a.sin(), -1.5 * a.cos()]
}

/// Point de statut à sa place normale, avec les effets de statut.
fn status_dot(logo: &Logo, now: f64) -> (Dot, bool) {
    let st = logo.status();
    let ts = logo.status_time(now);
    let mut dot = Dot { center: DOT_CENTER, radius: DOT_RADIUS, color: st.color(), halo: None };
    let mut moving = false;
    match st {
        Status::Working => {
            // Halo qui pulse : 1,6 s, opacité 0,25 à 0,6.
            let a = keys(cycle(ts, 1.6), &[(0.0, 0.25), (0.5, 0.6), (1.0, 0.25)], Ease::InOut);
            dot.halo = Some((12.0, a));
            moving = true;
        }
        Status::Success if ts < 0.625 => {
            // Petit rebond : 0 -> 1,45 -> 1 sur 0,625 s.
            let p = ts / 2.5;
            dot.radius = DOT_RADIUS * keys(p, &[(0.0, 0.0), (0.15, 1.45), (0.25, 1.0)], Ease::Out);
            moving = true;
        }
        Status::Success => moving = true, // attente du retour automatique au repos
        _ => {}
    }
    (dot, moving)
}

/// Tremblement d'erreur : 0,48 s après le passage en erreur, ±4 unités.
fn error_shake(logo: &Logo, now: f64) -> Option<f32> {
    if logo.status() != Status::Error {
        return None;
    }
    let ts = logo.status_time(now);
    if ts >= 0.48 {
        return None;
    }
    let p = ts / 0.48;
    Some(keys(p, &[(0.0, 0.0), (0.125, -4.0), (0.375, 4.0), (0.625, -4.0), (0.875, 4.0), (1.0, 0.0)], Ease::InOut))
}

// ---------------------------------------------------------------------------

/// Calcule l'image d'un logo à l'instant `now`.
pub fn compute(logo: &Logo, now: f64) -> Frame {
    let mut f = Frame::rest();
    let anim = logo.anim();
    let working = logo.status() == Status::Working;
    let t = logo.anim_time(now);
    let (mut dot, mut repaint) = status_dot(logo, now);
    let mut show_dot = true;

    match anim {
        LogoAnim::Static => {}

        LogoAnim::Orbit if working => {
            let p = cubic_bezier(0.45, 0.05, 0.55, 0.95, cycle(t, 1.4));
            dot = orbit_dot(p, logo.status().color());
            repaint = true;
        }
        LogoAnim::Orbit => {}

        LogoAnim::Launch => {
            // B : 3 s, joué une fois (ou en boucle pour une démonstration).
            let p = if logo.loop_launch { cycle(t, 3.0) } else { (t / 3.0).min(1.0) };
            f.r_stroke = Some(keys(p, &[(0.0, 0.0), (0.55, 1.0)], Ease::InOut));
            f.r_fill = keys(p, &[(0.0, 0.0), (0.55, 0.0), (0.68, 1.0)], Ease::InOut);
            f.eye_alpha = f.r_fill;
            if logo.loop_launch {
                f.opacity = keys(p, &[(0.0, 1.0), (0.92, 1.0), (1.0, 0.0)], Ease::InOut);
            }
            let s = keys(p, &[(0.0, 0.0), (0.68, 0.0), (0.76, 1.4), (0.82, 1.0)], Ease::Out);
            dot.radius = DOT_RADIUS * s;
            show_dot = s > 0.0;
            if logo.loop_launch || p < 1.0 {
                repaint = true;
            } else {
                f.r_stroke = None;
            }
        }

        LogoAnim::UpdatePending => {
            // C : 3 respirations en 3,6 s puis pause, cycle de 7,2 s, sans le point.
            let p = cycle(t, 7.2);
            let s = keys(
                p,
                &[(0.0, 1.0), (0.083, 0.93), (0.167, 1.0), (0.25, 0.93), (0.333, 1.0), (0.417, 0.93), (0.5, 1.0), (1.0, 1.0)],
                Ease::InOut,
            );
            f.body_scale = [s, s];
            show_dot = false;
            repaint = true;
        }

        LogoAnim::OpenFile => {
            if working {
                bounce(&mut f, t);
                repaint = true;
            } else {
                shadow_at_rest(&mut f);
            }
        }

        LogoAnim::Encrypt => {
            f.pupil = Some([0.0, 0.0]);
            if working {
                bounce(&mut f, t);
                f.eye_open = 0.08;
                repaint = true;
            } else {
                shadow_at_rest(&mut f);
                // L'œil s'ouvre en 0,25 s à la fin du chiffrement.
                let ts = logo.status_time(now);
                f.eye_open = if logo.status() == Status::Idle && ts > 1.0 { 1.0 } else { keys(ts / 0.25, &[(0.0, 0.08), (1.0, 1.0)], Ease::Out) };
                if ts < 0.25 {
                    repaint = true;
                }
            }
        }

        LogoAnim::Decrypt => {
            if working {
                bounce(&mut f, t);
                f.pupil = Some(look(t));
                f.eye_open = blink(t, 3.6);
                repaint = true;
            } else {
                shadow_at_rest(&mut f);
                f.pupil = Some([0.0, 0.0]);
            }
        }

        LogoAnim::Loading => {
            if working {
                let p = cycle(t, 2.4);
                f.r_stroke = Some(keys(p, &[(0.0, 0.0), (0.5, 1.0)], Ease::InOut));
                f.r_fill = keys(p, &[(0.0, 0.0), (0.5, 0.0), (0.7, 1.0), (0.88, 1.0), (1.0, 0.0)], Ease::InOut);
                dot = orbit_dot(cycle(t, 1.6), logo.status().color());
                repaint = true;
            }
        }

        LogoAnim::Scan => {
            if working {
                dot = orbit_dot(cycle(t, 1.6), logo.status().color());
                f.pupil = Some(follow(t));
                f.eye_open = blink(t, 4.8);
                repaint = true;
            } else {
                f.pupil = Some([0.0, 0.0]);
            }
        }
    }

    if let Some(dx) = error_shake(logo, now) {
        f.body_offset[0] += dx;
        repaint = true;
    }
    if show_dot && dot.radius > 0.0 {
        f.dot = Some(dot);
    }
    f.needs_repaint = repaint;
    f
}

/// Longueur cumulée du contour du R, pour le tracé progressif.
pub fn r_outline_prefix(frac: f32) -> Vec<[f32; 2]> {
    let n = R_OUTLINE.len();
    let seg = |i: usize| {
        let a = R_OUTLINE[i];
        let b = R_OUTLINE[(i + 1) % n];
        ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
    };
    let total: f32 = (0..n).map(seg).sum();
    let mut left = total * frac.clamp(0.0, 1.0);
    let mut out = vec![R_OUTLINE[0]];
    for i in 0..n {
        let l = seg(i);
        let b = R_OUTLINE[(i + 1) % n];
        if left >= l {
            out.push(b);
            left -= l;
        } else {
            let a = R_OUTLINE[i];
            let k = if l > 0.0 { left / l } else { 0.0 };
            out.push([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]);
            break;
        }
    }
    out
}

/// Contour de l'œil pour une ouverture donnée (écrasé verticalement autour de son axe).
pub fn eye_outline(open: f32) -> Vec<[f32; 2]> {
    EYE_OUTLINE.iter().map(|p| [p[0], EYE_CENTER[1] + (p[1] - EYE_CENTER[1]) * open]).collect()
}

/// Applique la transformation du logo entier à un point.
pub fn transform(f: &Frame, p: [f32; 2]) -> [f32; 2] {
    [
        f.pivot[0] + (p[0] - f.pivot[0]) * f.body_scale[0] + f.body_offset[0],
        f.pivot[1] + (p[1] - f.pivot[1]) * f.body_scale[1] + f.body_offset[1],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colors;

    #[test]
    fn idle_logo_is_static_with_white_dot() {
        let logo = Logo::new(LogoAnim::Scan);
        let f = logo.frame(1.0);
        assert!(!f.needs_repaint);
        assert_eq!(f.dot.unwrap().color, colors::STATUS_IDLE);
        assert_eq!(f.dot.unwrap().center, DOT_CENTER);
    }

    #[test]
    fn temporary_loader_stays_visible_with_final_status() {
        let mut logo = Logo::new(LogoAnim::Orbit);
        assert!(!logo.showing(0.0));
        logo.start(1.0);
        assert!(logo.showing(5.0));
        logo.finish(true, 10.0);
        assert!(logo.showing(10.0 + crate::FINAL_HOLD_SECS - 0.1), "le point vert doit rester visible");
        assert!(!logo.showing(10.0 + crate::FINAL_HOLD_SECS + 0.01));
        logo.start(20.0);
        logo.finish(false, 21.0);
        assert!(logo.showing(21.5));
    }

    #[test]
    fn working_dot_is_yellow_and_success_returns_to_idle() {
        let mut logo = Logo::new(LogoAnim::Static);
        logo.start(0.0);
        assert_eq!(logo.frame(0.1).dot.unwrap().color, colors::WARNING);
        logo.finish(true, 1.0);
        assert_eq!(logo.frame(1.5).dot.unwrap().color, colors::SUCCESS);
        logo.tick(3.6);
        assert_eq!(logo.status(), Status::Idle);
        assert_eq!(logo.frame(3.6).dot.unwrap().color, colors::STATUS_IDLE);
    }

    #[test]
    fn error_stays_red_until_acknowledged() {
        let mut logo = Logo::new(LogoAnim::Static);
        logo.finish(false, 0.0);
        logo.tick(60.0);
        assert_eq!(logo.frame(60.0).dot.unwrap().color, colors::DANGER);
        logo.acknowledge(61.0);
        assert_eq!(logo.status(), Status::Idle);
    }

    #[test]
    fn orbit_starts_at_top_and_goes_clockwise() {
        let d0 = orbit_dot(0.0, colors::WARNING);
        let d1 = orbit_dot(0.25, colors::WARNING);
        assert!((d0.center[1] - (48.0 - 39.0)).abs() < 1e-3);
        assert!(d1.center[0] > 80.0);
    }

    #[test]
    fn encrypt_eye_closed_while_working_then_opens() {
        let mut logo = Logo::new(LogoAnim::Encrypt);
        logo.start(0.0);
        assert!(logo.frame(0.5).eye_open < 0.1);
        logo.finish(true, 1.0);
        assert!((logo.frame(1.3).eye_open - 1.0).abs() < 1e-3);
    }

    #[test]
    fn launch_plays_once_then_shows_full_logo_with_dot() {
        let mut logo = Logo::new(LogoAnim::Static);
        logo.play_launch(0.0);
        let mid = logo.frame(0.8);
        assert!(mid.r_fill < 0.01 && mid.dot.is_none());
        let end = logo.frame(5.0);
        assert!(!end.needs_repaint && end.r_fill == 1.0 && end.dot.is_some());
    }

    #[test]
    fn bounce_squashes_on_the_ground() {
        let mut f = Frame::rest();
        bounce(&mut f, 0.0);
        assert!(f.body_scale[0] > 1.1 && f.body_scale[1] < 0.9);
        bounce(&mut f, 0.45);
        assert!((f.body_offset[1] + 40.0).abs() < 0.5);
    }

    #[test]
    fn stroke_prefix_grows_with_fraction() {
        assert_eq!(r_outline_prefix(0.0).len(), 2);
        assert_eq!(r_outline_prefix(1.0).len(), R_OUTLINE.len() + 1);
    }
}
