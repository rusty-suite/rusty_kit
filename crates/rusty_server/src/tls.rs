//! Certificat HTTPS auto-signé, créé au premier démarrage et conservé dans
//! `<données>/tls/` (cert.pem, key.pem). Il couvre `<nom>.local`, `localhost`, les noms
//! supplémentaires (domaine interne ou public) et les adresses IP de l'ordinateur au moment
//! de sa création.
//!
//! **Stable** : il est gardé tant que les **noms** ne changent pas. Une adresse IP qui change
//! (DHCP, VPN, carte réseau ajoutée ou retirée) ne le recrée plus : avant, chaque
//! changement d'adresse donnait une nouvelle empreinte, refusée par les programmes qui
//! l'avaient mémorisée. Si les noms changent, le nouveau certificat reprend la même clé.
//!
//! Un certificat auto-signé chiffre la connexion mais n'est reconnu par aucune autorité :
//! le navigateur avertit la première fois. L'empreinte SHA-256 affichée par le programme
//! permet de vérifier que c'est le bon serveur (et le client lourd la mémorise).

use sha2::{Digest, Sha256};
use std::net::IpAddr;
use std::path::{Path, PathBuf};

pub struct Material {
    pub cert_pem: String,
    pub key_pem: String,
    /// Empreinte SHA-256 du certificat (DER), en paires hexadécimales séparées par `:`.
    pub fingerprint: String,
}

fn dir(data_dir: &Path) -> PathBuf {
    data_dir.join("tls")
}

/// Noms couverts : `localhost`, `<machine>.local`, `<machine>`, puis les noms ajoutés.
pub fn names(machine_name: &str, extra: &[String]) -> Vec<String> {
    let mut n = vec!["localhost".to_string()];
    if !machine_name.is_empty() {
        n.push(format!("{machine_name}.local"));
        n.push(machine_name.to_string());
    }
    n.extend(extra.iter().filter(|e| !e.is_empty() && !n.contains(e)).cloned().collect::<Vec<_>>());
    n
}

/// Charge le certificat existant s'il couvre encore les mêmes noms (les adresses IP ne
/// comptent pas), sinon en crée un, avec la clé existante si elle est lisible.
/// `common_name` : nom affiché dans le certificat (nom du programme).
pub fn load_or_create(data_dir: &Path, common_name: &str, machine_name: &str, extra_names: &[String], ips: &[IpAddr]) -> Result<Material, String> {
    let d = dir(data_dir);
    let (cert_path, key_path, names_path) = (d.join("cert.pem"), d.join("key.pem"), d.join("names.txt"));
    let all_names = names(machine_name, extra_names);
    let ip_list: Vec<String> = ips.iter().map(|ip| ip.to_string()).collect();
    let wanted = format!("{};{}", all_names.join(","), ip_list.join(","));
    if let (Ok(cert_pem), Ok(key_pem), Ok(stored)) = (std::fs::read_to_string(&cert_path), std::fs::read_to_string(&key_path), std::fs::read_to_string(&names_path)) {
        // `names.txt` : « noms;adresses ». Seuls les noms décident de recréer le certificat.
        let stored_names = stored.trim().split(';').next().unwrap_or("");
        if stored_names == all_names.join(",") {
            let fingerprint = fingerprint_of(&cert_pem)?;
            return Ok(Material { cert_pem, key_pem, fingerprint });
        }
    }
    let mut params = rcgen::CertificateParams::new(all_names).map_err(|e| e.to_string())?;
    params.subject_alt_names.extend(ips.iter().map(|ip| rcgen::SanType::IpAddress(*ip)));
    params.distinguished_name.push(rcgen::DnType::CommonName, common_name);
    params.not_before = rcgen::date_time_ymd(2025, 1, 1);
    params.not_after = rcgen::date_time_ymd(2035, 1, 1);
    // Même clé qu'avant si elle existe (noms changés), sinon une nouvelle.
    let key = match std::fs::read_to_string(&key_path).ok().and_then(|pem| rcgen::KeyPair::from_pem(&pem).ok()) {
        Some(k) => k,
        None => rcgen::KeyPair::generate().map_err(|e| e.to_string())?,
    };
    let cert = params.self_signed(&key).map_err(|e| e.to_string())?;
    let (cert_pem, key_pem) = (cert.pem(), key.serialize_pem());
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    std::fs::write(&cert_path, &cert_pem).map_err(|e| e.to_string())?;
    std::fs::write(&key_path, &key_pem).map_err(|e| e.to_string())?;
    std::fs::write(&names_path, &wanted).map_err(|e| e.to_string())?;
    log::info!("Certificat HTTPS créé pour {wanted}");
    let fingerprint = fingerprint_of(&cert_pem)?;
    Ok(Material { cert_pem, key_pem, fingerprint })
}

/// Empreinte SHA-256 d'un certificat PEM.
pub fn fingerprint_of(cert_pem: &str) -> Result<String, String> {
    let der = rustls_pemfile::certs(&mut cert_pem.as_bytes()).next().ok_or("certificat vide")?.map_err(|e| e.to_string())?;
    Ok(Sha256::digest(der.as_ref()).iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(":"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certificate_is_created_once_then_reused() {
        let dir = std::env::temp_dir().join(format!("rusty_server_tls_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ips: Vec<IpAddr> = vec!["192.168.1.20".parse().unwrap()];
        let a = load_or_create(&dir, "Test", "bureau", &[], &ips).unwrap();
        assert!(a.cert_pem.contains("BEGIN CERTIFICATE"));
        assert_eq!(a.fingerprint.len(), 32 * 3 - 1);
        assert_eq!(load_or_create(&dir, "Test", "bureau", &[], &ips).unwrap().fingerprint, a.fingerprint);
        // Adresse IP changée (DHCP, VPN…) : même certificat, même empreinte.
        let other_ips: Vec<IpAddr> = vec!["10.0.0.7".parse().unwrap(), "192.168.1.21".parse().unwrap()];
        assert_eq!(load_or_create(&dir, "Test", "bureau", &[], &other_ips).unwrap().fingerprint, a.fingerprint, "IP changée : certificat gardé");
        // Nom de domaine ajouté : nouveau certificat, mais la même clé.
        let b = load_or_create(&dir, "Test", "bureau", &["listes.exemple.ch".into()], &ips).unwrap();
        assert_ne!(a.fingerprint, b.fingerprint);
        assert_eq!(a.key_pem, b.key_pem, "clé reprise");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn names_cover_machine_and_extra_domains() {
        assert_eq!(names("pc", &["x.ch".into(), "".into()]), ["localhost", "pc.local", "pc", "x.ch"]);
    }
}
