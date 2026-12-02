//! Annonce du serveur sur le réseau local (mDNS / DNS-SD) et découverte des serveurs.
//!
//! Le nom `<machine>.local` répond avec les adresses de l'ordinateur et chaque service
//! annoncé est visible des explorateurs de réseau et des clients de la suite. Résolu
//! nativement par Windows 10+, macOS, Linux (Avahi), Android et iOS.

use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use std::net::IpAddr;
use std::time::{Duration, Instant};

/// Un service à annoncer : type DNS-SD (ex. `_https._tcp.local.`) et propriétés TXT.
pub struct Service<'a> {
    pub service_type: &'a str,
    pub properties: Vec<(&'a str, String)>,
}

pub struct Announcer {
    daemon: ServiceDaemon,
}

impl Announcer {
    /// Annonce `services` pour `instance` (nom affiché) sur `<machine>.local`.
    pub fn start(instance: &str, machine_name: &str, ips: &[IpAddr], port: u16, services: &[Service]) -> Result<Self, String> {
        let daemon = ServiceDaemon::new().map_err(|e| e.to_string())?;
        let host = format!("{machine_name}.local.");
        for s in services {
            let props: Vec<(&str, &str)> = s.properties.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let info = ServiceInfo::new(s.service_type, instance, &host, ips, port, &props[..]).map_err(|e| e.to_string())?;
            daemon.register(info).map_err(|e| e.to_string())?;
        }
        Ok(Self { daemon })
    }

    pub fn stop(self) {
        let _ = self.daemon.shutdown();
    }
}

/// Serveur trouvé sur le réseau.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub instance: String,
    pub host: String,
    pub addresses: Vec<IpAddr>,
    pub port: u16,
    /// Propriétés TXT (ex. empreinte du certificat).
    pub properties: Vec<(String, String)>,
}

/// Cherche les services `service_type` pendant `wait` (bloquant : à appeler hors du fil
/// de l'interface).
pub fn browse(service_type: &str, wait: Duration) -> Result<Vec<Found>, String> {
    let daemon = ServiceDaemon::new().map_err(|e| e.to_string())?;
    let rx = daemon.browse(service_type).map_err(|e| e.to_string())?;
    let deadline = Instant::now() + wait;
    let mut found: Vec<Found> = Vec::new();
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(ServiceEvent::ServiceResolved(info)) => {
                let entry = Found {
                    instance: info.get_fullname().split('.').next().unwrap_or_default().to_string(),
                    host: info.get_hostname().trim_end_matches('.').to_string(),
                    addresses: info.get_addresses().iter().copied().collect(),
                    port: info.get_port(),
                    properties: info.get_properties().iter().map(|p| (p.key().to_string(), p.val_str().to_string())).collect(),
                };
                if !found.iter().any(|f| f.host == entry.host && f.port == entry.port) {
                    found.push(entry);
                }
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    let _ = daemon.shutdown();
    Ok(found)
}
