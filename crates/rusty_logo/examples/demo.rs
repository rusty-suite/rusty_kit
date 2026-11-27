//! Démonstration : toutes les animations et les 4 statuts.
//! cargo run --example demo --features egui

use rusty_logo::{ui, Logo, LogoAnim};

struct Demo {
    logos: Vec<Logo>,
}

impl Default for Demo {
    fn default() -> Self {
        let mut logos: Vec<Logo> = LogoAnim::ALL.iter().map(|a| Logo::new(*a)).collect();
        for l in &mut logos {
            if l.anim() == LogoAnim::Launch {
                l.loop_launch = true;
                l.play_launch(0.0);
            }
        }
        Self { logos }
    }
}

impl eframe::App for Demo {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("rusty_logo - démonstration");
            ui.horizontal_wrapped(|ui| {
                for logo in &mut self.logos {
                    ui.vertical(|ui| {
                        ui.label(format!("{} {:?}", logo.anim().letter(), logo.anim()));
                        ui::logo(ui, logo, 72.0);
                        ui.horizontal(|ui| {
                            if ui.button("Démarrer").clicked() { logo.start(now); }
                            if ui.button("Réussi").clicked() { logo.finish(true, now); }
                            if ui.button("Erreur").clicked() { logo.finish(false, now); }
                            if ui.button("Repos").clicked() { logo.acknowledge(now); }
                        });
                    });
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    eframe::run_native("rusty_logo", eframe::NativeOptions::default(), Box::new(|_| Ok(Box::new(Demo::default()))))
}
