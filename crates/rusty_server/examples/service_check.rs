//! Essai réel du mode service sous Windows (demande deux fois les droits
//! d'administration) : installe une tâche d'essai, vérifie qu'elle existe, la retire.
//! `cargo run -p rusty_server --example service_check`

use rusty_server::service::{serve_args, Service};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // Instance élevée (--service-admin) : faite et terminée dans serve_args.
    // Instance lancée par la tâche (--serve) : s'arrête tout de suite.
    if serve_args(&args).is_some() {
        return;
    }
    let data = std::env::temp_dir().join("rusty_service_check");
    std::fs::create_dir_all(&data).unwrap();
    let exe = std::env::current_exe().unwrap();
    let svc = Service::new("rusty_service_check", "Rusty service check", exe, data);
    println!("avant : installé = {}", svc.installed());
    let t = std::time::Instant::now();
    let r = svc.install();
    println!("installation : {r:?} ({:.1} s)", t.elapsed().as_secs_f32());
    println!("après installation : installé = {}, état = {:?}", svc.installed(), svc.state());
    let t = std::time::Instant::now();
    let r = svc.restart();
    println!("redémarrage : {r:?} ({:.1} s)", t.elapsed().as_secs_f32());
    println!("retrait : {:?}", svc.uninstall());
    println!("après retrait : installé = {}", svc.installed());
}
