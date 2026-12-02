//! Cartes réseau, adresses de l'ordinateur et nom de machine pour le DNS.

use std::net::IpAddr;

/// Carte réseau proposée dans les réglages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetCard {
    /// Nom système (identifiant stable, enregistré dans la configuration).
    pub id: String,
    /// Nom lisible (ex. « Ethernet 2 ») et adresses.
    pub label: String,
    pub ips: Vec<IpAddr>,
}

/// Cartes réseau actives ayant au moins une adresse IPv4 (hors bouclage).
pub fn net_cards() -> Vec<NetCard> {
    netdev::get_interfaces()
        .into_iter()
        .filter(|i| i.is_up() && !i.is_loopback())
        .filter_map(|i| {
            let ips: Vec<IpAddr> = i.ipv4.iter().map(|n| IpAddr::V4(n.addr())).filter(|ip| !ip.is_loopback()).collect();
            if ips.is_empty() {
                return None;
            }
            let name = i.friendly_name.clone().unwrap_or_else(|| i.name.clone());
            let list = ips.iter().map(|ip| ip.to_string()).collect::<Vec<_>>().join(", ");
            Some(NetCard { id: i.name.clone(), label: format!("{name} ({list})"), ips })
        })
        .collect()
}

/// Adresses IPv4 de l'interface principale (route vers Internet). Les cartes virtuelles
/// (VMware, WSL, VPN) sont écartées : annoncées, elles feraient choisir aux autres appareils
/// une adresse qu'ils ne peuvent pas joindre.
pub fn local_ips() -> Vec<IpAddr> {
    let main: Vec<IpAddr> = netdev::get_default_interface().map(|i| i.ipv4.into_iter().map(|n| IpAddr::V4(n.addr())).collect()).unwrap_or_default();
    if !main.is_empty() {
        return main;
    }
    netdev::get_interfaces()
        .into_iter()
        .filter(|i| i.is_up() && !i.is_loopback())
        .flat_map(|i| i.ipv4.into_iter().map(|n| IpAddr::V4(n.addr())))
        .filter(|ip| !ip.is_loopback() && !matches!(ip, IpAddr::V4(v4) if v4.is_link_local()))
        .collect()
}

/// Étiquette DNS valide : lettres, chiffres et tirets, 63 caractères au plus.
pub fn dns_label(s: &str) -> String {
    let mut out: String = s.to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    out.trim_matches('-').chars().take(63).collect::<String>().trim_end_matches('-').to_string()
}

/// Nom de machine proposé : nom de l'ordinateur réduit aux caractères permis, sinon `fallback`.
pub fn default_machine_name(fallback: &str) -> String {
    let raw = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_default();
    let name = dns_label(&raw);
    if name.is_empty() {
        fallback.into()
    } else {
        name
    }
}

/// Nom d'hôte saisi (domaine interne ou public) valide : étiquettes DNS séparées par des points.
pub fn valid_host_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 253 && s.split('.').all(|l| !l.is_empty() && dns_label(l) == l.to_ascii_lowercase() && l.len() <= 63)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dns_names() {
        assert_eq!(dns_label("PC de Bureau_2"), "pc-de-bureau-2");
        assert!(valid_host_name("listes.exemple.ch"));
        assert!(!valid_host_name("listes..ch") && !valid_host_name("a b.ch") && !valid_host_name("x/../y"));
    }
}
