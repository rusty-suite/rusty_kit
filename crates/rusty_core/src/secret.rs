//! Secrets enregistrés chiffrés (mot de passe d'une connexion mémorisée, jeton…), liés au
//! compte de l'utilisateur sur ce poste.
//!
//! - Windows : DPAPI (`CryptProtectData`), clé gérée par le système pour le compte Windows ;
//!   le texte chiffré est inutilisable sur un autre poste ou par un autre compte.
//! - Autres systèmes : AES-256-GCM avec une clé aléatoire gardée hors du dossier de données
//!   (`~/.config/rusty-suite/secret.key`, lisible par le seul utilisateur). Un dossier de
//!   données copié (clé USB, sauvegarde) ne suffit donc pas à relire les secrets.
//!
//! Le résultat est un texte (`dpapi:<hex>` ou `aes:<hex>`) à ranger tel quel dans les
//! réglages. Un secret illisible (autre poste, clé perdue) donne une erreur : l'application
//! redemande simplement le mot de passe.

/// Chiffre `plain` pour ce compte sur ce poste.
pub fn protect(plain: &str) -> Result<String, String> {
    imp::protect(plain.as_bytes())
}

/// Déchiffre un texte produit par [`protect`].
pub fn unprotect(sealed: &str) -> Result<String, String> {
    let bytes = imp::unprotect(sealed)?;
    String::from_utf8(bytes).map_err(|_| "secret: utf-8".to_string())
}

fn to_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn from_hex(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 {
        return Err("secret: hex".into());
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| "secret: hex".to_string())).collect()
}

#[cfg(windows)]
mod imp {
    use super::{from_hex, to_hex};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};

    const PREFIX: &str = "dpapi:";
    /// Entropie supplémentaire : un secret d'un autre programme DPAPI ne se relit pas ici.
    const ENTROPY: &[u8] = b"rusty-suite/secret/v1";

    fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 }
    }

    /// Copie le résultat alloué par le système puis le libère.
    unsafe fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        v
    }

    pub fn protect(plain: &[u8]) -> Result<String, String> {
        let (input, entropy) = (blob(plain), blob(ENTROPY));
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        // SAFETY : entrées valides pendant l'appel ; la sortie est libérée par `take`.
        let ok = unsafe { CryptProtectData(&input, std::ptr::null(), &entropy, std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out) };
        if ok == 0 {
            return Err(format!("DPAPI: {}", std::io::Error::last_os_error()));
        }
        Ok(format!("{PREFIX}{}", to_hex(&unsafe { take(out) })))
    }

    pub fn unprotect(sealed: &str) -> Result<Vec<u8>, String> {
        let data = from_hex(sealed.strip_prefix(PREFIX).ok_or("secret: format")?)?;
        let (input, entropy) = (blob(&data), blob(ENTROPY));
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        // SAFETY : comme pour `protect`.
        let ok = unsafe { CryptUnprotectData(&input, std::ptr::null_mut(), &entropy, std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out) };
        if ok == 0 {
            return Err(format!("DPAPI: {}", std::io::Error::last_os_error()));
        }
        Ok(unsafe { take(out) })
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{from_hex, to_hex};
    use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};
    use ring::rand::{SecureRandom, SystemRandom};
    use std::path::PathBuf;

    const PREFIX: &str = "aes:";

    fn key_file() -> Result<PathBuf, String> {
        Ok(dirs::config_dir().ok_or("secret: config dir")?.join("rusty-suite").join("secret.key"))
    }

    /// Clé de ce compte : lue, ou créée une fois (droits 600, dossier 700).
    fn key() -> Result<LessSafeKey, String> {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let path = key_file()?;
        let bytes = match std::fs::read(&path) {
            Ok(b) if b.len() == 32 => b,
            _ => {
                let mut b = vec![0u8; 32];
                SystemRandom::new().fill(&mut b).map_err(|_| "secret: rng")?;
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
                }
                let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&path).map_err(|e| e.to_string())?;
                std::io::Write::write_all(&mut f, &b).map_err(|e| e.to_string())?;
                b
            }
        };
        let unbound = UnboundKey::new(&AES_256_GCM, &bytes).map_err(|_| "secret: key")?;
        Ok(LessSafeKey::new(unbound))
    }

    pub fn protect(plain: &[u8]) -> Result<String, String> {
        let mut nonce = [0u8; NONCE_LEN];
        SystemRandom::new().fill(&mut nonce).map_err(|_| "secret: rng")?;
        let mut body = plain.to_vec();
        key()?.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::from(PREFIX.as_bytes()), &mut body).map_err(|_| "secret: seal")?;
        Ok(format!("{PREFIX}{}{}", to_hex(&nonce), to_hex(&body)))
    }

    pub fn unprotect(sealed: &str) -> Result<Vec<u8>, String> {
        let data = from_hex(sealed.strip_prefix(PREFIX).ok_or("secret: format")?)?;
        if data.len() < NONCE_LEN {
            return Err("secret: format".into());
        }
        let nonce: [u8; NONCE_LEN] = data[..NONCE_LEN].try_into().map_err(|_| "secret: format")?;
        let mut body = data[NONCE_LEN..].to_vec();
        let plain = key()?.open_in_place(Nonce::assume_unique_for_key(nonce), Aad::from(PREFIX.as_bytes()), &mut body).map_err(|_| "secret: unreadable")?;
        Ok(plain.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aller_retour() {
        let sealed = protect("mot de passe é").unwrap();
        assert!(!sealed.contains("mot"));
        assert_eq!(unprotect(&sealed).unwrap(), "mot de passe é");
    }

    #[test]
    fn texte_modifie_ou_inconnu_refuse() {
        let mut sealed = protect("abc").unwrap();
        let last = sealed.pop().unwrap();
        sealed.push(if last == '0' { '1' } else { '0' });
        assert!(unprotect(&sealed).is_err());
        assert!(unprotect("autre:00").is_err());
    }
}
