//! Vérifie que le widget egui produit bien des formes pour chaque animation et statut.
#![cfg(feature = "egui")]
use rusty_logo::{ui, Logo, LogoAnim};

#[test]
fn widget_paints_every_animation() {
    let ctx = egui::Context::default();
    for anim in LogoAnim::ALL {
        let mut logo = Logo::new(anim);
        logo.start(0.0);
        let out = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui::logo(ui, &mut logo, 64.0);
            });
        });
        assert!(out.shapes.len() >= 3, "{anim:?} : trop peu de formes ({})", out.shapes.len());
    }
}
