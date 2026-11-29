//! # rusty_logo
//!
//! Logo animé de la suite Rusty Suite : les 8 animations par usage (A à G) et les
//! 4 statuts du point (repos, en cours, réussi, erreur), conformes à la charte.
//!
//! Le calcul des images (module [`anim`]) est indépendant de toute bibliothèque graphique.
//! Le rendu egui est fourni par la fonctionnalité `egui` (module [`ui`]).
//!
//! ```ignore
//! // Dans l'état de l'application :
//! let mut logo = rusty_logo::Logo::new(rusty_logo::LogoAnim::Scan);
//!
//! // Dans update() :
//! rusty_logo::ui::logo(ui, &mut logo, 64.0);
//!
//! // Au lancement d'un traitement puis à la fin :
//! logo.start(now);                 // statut En cours, l'animation tourne
//! logo.finish(true, now);          // Réussi (vert), retour au repos après 2,5 s
//! logo.finish(false, now);         // Erreur (rouge), reste rouge jusqu'à logo.acknowledge()
//! ```

pub mod anim;
pub mod colors;
pub mod geometry;

#[cfg(feature = "egui")]
pub mod ui;

pub use anim::{Dot, Frame, Shadow};

/// Les animations du logo, une par usage (charte, section 04 Animations).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LogoAnim {
    /// Logo fixe, seul le point indique le statut.
    Static,
    /// A - Chargement dans un élément : le point tourne autour du R.
    Orbit,
    /// B - Ouverture du logiciel : le R se dessine, le point apparaît à la fin. Joué une fois.
    Launch,
    /// C - Mise à jour en attente : le R respire 3 fois puis s'arrête, sans le point.
    UpdatePending,
    /// D - Ouverture de fichier : rebond avec écrasement.
    OpenFile,
    /// E1 - Chiffrement : rebond, œil fermé, il s'ouvre à la fin.
    Encrypt,
    /// E2 - Déchiffrement : rebond, œil qui regarde et cligne.
    Decrypt,
    /// F - Chargement avec statut visuel : tracé du R et orbite du point.
    Loading,
    /// G - Scan réseau, recherche : l'œil suit le point qui tourne.
    Scan,
}

impl LogoAnim {
    pub const ALL: [LogoAnim; 9] = [
        LogoAnim::Static,
        LogoAnim::Orbit,
        LogoAnim::Launch,
        LogoAnim::UpdatePending,
        LogoAnim::OpenFile,
        LogoAnim::Encrypt,
        LogoAnim::Decrypt,
        LogoAnim::Loading,
        LogoAnim::Scan,
    ];

    /// Lettre de la charte (A à G, E1, E2).
    pub fn letter(self) -> &'static str {
        match self {
            LogoAnim::Static => "-",
            LogoAnim::Orbit => "A",
            LogoAnim::Launch => "B",
            LogoAnim::UpdatePending => "C",
            LogoAnim::OpenFile => "D",
            LogoAnim::Encrypt => "E1",
            LogoAnim::Decrypt => "E2",
            LogoAnim::Loading => "F",
            LogoAnim::Scan => "G",
        }
    }

    /// Vrai si le logo saute : le widget réserve de la place au-dessus et une ombre en dessous.
    pub fn bounces(self) -> bool {
        matches!(self, LogoAnim::OpenFile | LogoAnim::Encrypt | LogoAnim::Decrypt)
    }

    /// Vrai si l'animation affiche l'œil avec une pupille.
    pub fn has_pupil(self) -> bool {
        matches!(self, LogoAnim::Encrypt | LogoAnim::Decrypt | LogoAnim::Scan)
    }
}

/// Les 4 statuts du point (charte : blanc, jaune, vert, rouge).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    Idle,
    Working,
    Success,
    Error,
}

impl Status {
    pub fn color(self) -> [u8; 4] {
        match self {
            Status::Idle => colors::STATUS_IDLE,
            Status::Working => colors::WARNING,
            Status::Success => colors::SUCCESS,
            Status::Error => colors::DANGER,
        }
    }
}

/// Durée pendant laquelle un chargement temporaire reste visible avec son statut final
/// (point vert ou rouge) avant de disparaître (charte, 04 : 1,5 s, entre 1 et 2 s).
pub const FINAL_HOLD_SECS: f64 = 1.5;

/// État d'un logo animé. Une instance par logo affiché.
///
/// Les temps sont en secondes, sur la même horloge que l'interface (`ui.input(|i| i.time)` dans egui).
#[derive(Clone, Debug)]
pub struct Logo {
    anim: LogoAnim,
    status: Status,
    anim_t0: f64,
    status_t0: f64,
    /// Durée avant le retour automatique au repos après une réussite (charte : 2,5 s).
    pub success_hold: f64,
    /// Rejoue l'animation B en boucle (démonstration). Par défaut : jouée une fois.
    pub loop_launch: bool,
}

impl Default for Logo {
    fn default() -> Self {
        Self::new(LogoAnim::Static)
    }
}

impl Logo {
    /// Logo au repos, avec l'animation qui sera jouée pendant les traitements.
    pub fn new(anim: LogoAnim) -> Self {
        Self {
            anim,
            status: Status::Idle,
            anim_t0: 0.0,
            status_t0: 0.0,
            success_hold: 2.5,
            loop_launch: false,
        }
    }

    pub fn anim(&self) -> LogoAnim {
        self.anim
    }

    pub fn status(&self) -> Status {
        self.status
    }

    /// Change l'animation (et la redémarre).
    pub fn set_anim(&mut self, anim: LogoAnim, now: f64) {
        self.anim = anim;
        self.anim_t0 = now;
    }

    /// Change le statut. Préférer [`start`](Self::start), [`finish`](Self::finish) et [`acknowledge`](Self::acknowledge).
    pub fn set_status(&mut self, status: Status, now: f64) {
        if status == Status::Working && self.status != Status::Working {
            self.anim_t0 = now;
        }
        if status != self.status {
            self.status = status;
            self.status_t0 = now;
        }
    }

    /// Début d'un traitement : point jaune, l'animation de l'usage démarre.
    pub fn start(&mut self, now: f64) {
        self.set_status(Status::Working, now);
    }

    /// Fin d'un traitement : vert si `ok`, rouge sinon.
    pub fn finish(&mut self, ok: bool, now: f64) {
        self.set_status(if ok { Status::Success } else { Status::Error }, now);
    }

    /// L'utilisateur a lu le message d'erreur : retour au repos.
    pub fn acknowledge(&mut self, now: f64) {
        self.set_status(Status::Idle, now);
    }

    /// Joue l'animation B (ouverture du logiciel) depuis le début.
    pub fn play_launch(&mut self, now: f64) {
        self.set_anim(LogoAnim::Launch, now);
    }

    /// À appeler à chaque image : gère le retour automatique au repos après une réussite.
    pub fn tick(&mut self, now: f64) {
        if self.status == Status::Success && now - self.status_t0 >= self.success_hold {
            self.set_status(Status::Idle, now);
        }
    }

    /// Un chargement temporaire (bouton, zone, logo de 16 px à côté d'un texte) doit-il
    /// encore être affiché ? Vrai pendant le traitement, puis pendant [`FINAL_HOLD_SECS`]
    /// après la fin : sans ce délai, l'animation disparaissait au moment même où le point
    /// passait au vert ou au rouge, et on ne voyait jamais le résultat (charte, 04).
    /// Usage : `if logo.showing(now) { rusty_logo::ui::logo(ui, &mut logo, 16.0); }`.
    pub fn showing(&self, now: f64) -> bool {
        match self.status {
            Status::Working => true,
            Status::Success | Status::Error => now - self.status_t0 < FINAL_HOLD_SECS,
            Status::Idle => false,
        }
    }

    /// Calcule l'image à afficher à l'instant `now`.
    pub fn frame(&self, now: f64) -> Frame {
        anim::compute(self, now)
    }

    /// Vrai tant qu'il faut redessiner (animation ou effet de statut en cours).
    pub fn is_animating(&self, now: f64) -> bool {
        self.frame(now).needs_repaint
    }

    pub(crate) fn anim_time(&self, now: f64) -> f32 {
        (now - self.anim_t0).max(0.0) as f32
    }

    pub(crate) fn status_time(&self, now: f64) -> f32 {
        (now - self.status_t0).max(0.0) as f32
    }
}
