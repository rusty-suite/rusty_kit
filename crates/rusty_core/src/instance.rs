//! Instance unique (charte, 06) : un second lancement transmet ses arguments à l'instance
//! déjà ouverte puis se ferme.
//!
//! Mécanisme portable sans service : la première instance écoute sur un port local
//! (127.0.0.1) dérivé du nom de l'application. Une poignée de main (« rusty:<app> »)
//! évite de confondre ce port avec un autre logiciel ; en cas de doute, l'application
//! démarre normalement plutôt que de refuser de s'ouvrir.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

/// Résultat du démarrage.
pub enum Instance {
    /// Première instance : les arguments des lancements suivants arrivent ici.
    Primary(Receiver<Vec<String>>),
    /// Une instance est déjà ouverte et a reçu nos arguments : quitter.
    Secondary,
}

fn port_for(app: &str) -> u16 {
    // FNV-1a : stable d'une version à l'autre (contrairement à DefaultHasher).
    let mut h: u32 = 0x811c9dc5;
    for b in app.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    49152 + (h % 16000) as u16
}

/// Démarre en instance unique. `args` : arguments à transmettre (sans le nom du programme).
pub fn start(app: &str, args: &[String]) -> Instance {
    let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port_for(app));
    let hello = format!("rusty:{app}");
    match bind_after_update(addr) {
        Ok(listener) => {
            let (tx, rx) = channel();
            std::thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut w = match stream.try_clone() { Ok(w) => w, Err(_) => continue };
                    let _ = writeln!(w, "{hello}");
                    let lines: Vec<String> = BufReader::new(stream).lines().map_while(Result::ok).collect();
                    if tx.send(lines).is_err() {
                        break; // application fermée
                    }
                }
            });
            Instance::Primary(rx)
        }
        Err(_) => match forward(addr, &hello, args) {
            true => Instance::Secondary,
            // Port pris par autre chose : démarrer quand même (sans instance unique).
            false => Instance::Primary(channel().1),
        },
    }
}

/// Variable d'environnement posée par `update::install` : le processus relancé après une
/// mise à jour l'hérite et sait que l'ancienne instance est en train de se fermer.
pub const RESTART_ENV: &str = "RUSTY_RESTARTING";

/// `TcpListener::bind`, avec attente de la fermeture de l'ancienne instance après une
/// mise à jour. Sans cela, la nouvelle version se prendrait pour un second lancement,
/// transmettrait ses arguments à l'ancienne puis quitterait : l'application disparaîtrait.
fn bind_after_update(addr: SocketAddrV4) -> std::io::Result<TcpListener> {
    let restarting = std::env::var_os(RESTART_ENV).is_some();
    std::env::remove_var(RESTART_ENV); // ne pas le transmettre aux processus que nous lançons
    let mut result = TcpListener::bind(addr);
    if restarting {
        for _ in 0..50 {
            if result.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
            result = TcpListener::bind(addr);
        }
    }
    result
}

fn forward(addr: SocketAddrV4, hello: &str, args: &[String]) -> bool {
    let Ok(stream) = TcpStream::connect_timeout(&addr.into(), Duration::from_secs(1)) else { return false };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
    let mut first = String::new();
    let mut reader = BufReader::new(match stream.try_clone() { Ok(s) => s, Err(_) => return false });
    if reader.read_line(&mut first).is_err() || first.trim() != hello {
        return false;
    }
    let mut w = stream;
    for a in args {
        if writeln!(w, "{a}").is_err() {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_launch_forwards_arguments() {
        let app = format!("test-instance-{}", std::process::id());
        let Instance::Primary(rx) = start(&app, &[]) else { panic!("devrait être la première instance") };
        assert!(matches!(start(&app, &["fichier.txt".into()]), Instance::Secondary));
        let got = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(got, vec!["fichier.txt".to_string()]);
    }
}
