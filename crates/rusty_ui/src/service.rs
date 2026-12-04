//! Panneau « Mode service » des serveurs de la suite (standard Rusty Suite) : état du
//! service et actions (installer, redémarrer, retirer), identique dans chaque programme.
//!
//! Le panneau ne fait qu'afficher et renvoyer l'action choisie : l'application l'exécute
//! (en arrière-plan : la demande de droits d'administration peut attendre la personne) avec
//! `rusty_server::service`. Les libellés viennent du pack de langue de l'application.

use crate::tokens as tk;
use crate::{button_enabled, ButtonKind, Text};
use egui::Ui;

/// Ce que le panneau montre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceView {
    /// État pas encore lu.
    Unknown,
    NotInstalled,
    /// Installé mais arrêté (ou en train de démarrer).
    Stopped,
    /// En marche : depuis quand (texte prêt à afficher) et adresses de la vue web.
    Running { since: String, urls: Vec<String> },
}

/// Action demandée par la personne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceAction {
    Install,
    Restart,
    Uninstall,
}

/// Libellés du panneau (pack de langue de l'application).
pub struct ServiceLabels<'a> {
    pub title: &'a str,
    pub help: &'a str,
    pub unknown: &'a str,
    pub not_installed: &'a str,
    pub stopped: &'a str,
    /// « En marche depuis {since} ».
    pub running: &'a str,
    pub install: &'a str,
    pub restart: &'a str,
    pub uninstall: &'a str,
    /// Action en cours (droits d'administration demandés…).
    pub working: &'a str,
}

/// Dessine le panneau ; `busy` : une action est en cours (boutons désactivés).
pub fn service_panel(ui: &mut Ui, l: &ServiceLabels, view: &ServiceView, busy: bool) -> Option<ServiceAction> {
    let mut action = None;
    ui.label(Text::LabelStrong.rich(l.title).color(tk::TEXT_PRIMARY));
    ui.label(Text::Caption.rich(l.help).color(tk::TEXT_SECONDARY));
    ui.add_space(tk::SPACE_1);
    let (dot, text) = match view {
        ServiceView::Unknown => (tk::TEXT_MUTED, l.unknown.to_string()),
        ServiceView::NotInstalled => (tk::TEXT_MUTED, l.not_installed.to_string()),
        ServiceView::Stopped => (tk::WARNING, l.stopped.to_string()),
        ServiceView::Running { since, .. } => (tk::SUCCESS, l.running.replace("{since}", since)),
    };
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("●").color(dot));
        ui.label(Text::Body.rich(text).color(tk::TEXT_PRIMARY));
    });
    if let ServiceView::Running { urls, .. } = view {
        for u in urls {
            ui.label(Text::Mono.rich(u).color(tk::TEXT_SECONDARY));
        }
    }
    ui.add_space(tk::SPACE_1);
    ui.horizontal_wrapped(|ui| {
        let installed = matches!(view, ServiceView::Stopped | ServiceView::Running { .. });
        if !installed && button_enabled(ui, !busy && *view != ServiceView::Unknown, l.install, ButtonKind::Primary).clicked() {
            action = Some(ServiceAction::Install);
        }
        if installed {
            if button_enabled(ui, !busy, l.restart, ButtonKind::Secondary).clicked() {
                action = Some(ServiceAction::Restart);
            }
            if button_enabled(ui, !busy, l.uninstall, ButtonKind::Destructive).clicked() {
                action = Some(ServiceAction::Uninstall);
            }
        }
        if busy {
            ui.spinner();
            ui.label(Text::Caption.rich(l.working).color(tk::TEXT_SECONDARY));
        }
    });
    action
}
