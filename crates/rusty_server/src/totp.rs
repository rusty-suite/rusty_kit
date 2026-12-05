//! Double authentification par code temporaire (TOTP, RFC 6238) : codes à 6 chiffres
//! changeant toutes les 30 secondes, compatibles avec les applications d'authentification
//! (Aegis, Google Authenticator, Microsoft Authenticator, 2FAS…).
//!
//! Le secret (20 octets aléatoires) est montré une fois, en base32 et en adresse
//! `otpauth://` (à copier ou à scanner), puis gardé par le serveur. Un code est accepté
//! dans une fenêtre de ±1 pas (horloges légèrement décalées), jamais deux fois de suite.

use hmac::{Hmac, Mac};
use sha1::Sha1;

/// Durée d'un pas (secondes) et nombre de chiffres : valeurs par défaut de toutes les
/// applications d'authentification.
pub const STEP: u64 = 30;
pub const DIGITS: u32 = 6;

const B32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Nouveau secret aléatoire, en base32 (sans remplissage).
pub fn new_secret() -> String {
    let mut bytes = [0u8; 20];
    getrandom::getrandom(&mut bytes).expect("générateur aléatoire du système");
    base32_encode(&bytes)
}

pub fn base32_encode(data: &[u8]) -> String {
    let mut out = String::new();
    let (mut buf, mut bits) = (0u32, 0u32);
    for &b in data {
        buf = (buf << 8) | b as u32;
        bits += 8;
        while bits >= 5 {
            out.push(B32[((buf >> (bits - 5)) & 31) as usize] as char);
            bits -= 5;
        }
    }
    if bits > 0 {
        out.push(B32[((buf << (5 - bits)) & 31) as usize] as char);
    }
    out
}

/// Base32 tolérant (minuscules, espaces et `=` ignorés) ; `None` si un caractère est invalide.
pub fn base32_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut buf, mut bits) = (0u32, 0u32);
    for c in s.chars().filter(|c| !c.is_whitespace() && *c != '=' && *c != '-') {
        let v = B32.iter().position(|&x| x as char == c.to_ascii_uppercase())? as u32;
        buf = (buf << 5) | v;
        bits += 5;
        if bits >= 8 {
            out.push((buf >> (bits - 8)) as u8);
            bits -= 8;
        }
    }
    Some(out)
}

/// Code du pas `counter` (HOTP, RFC 4226).
pub fn hotp(secret: &[u8], counter: u64) -> u32 {
    let mut mac = Hmac::<Sha1>::new_from_slice(secret).expect("toute longueur de clé est acceptée");
    mac.update(&counter.to_be_bytes());
    let h = mac.finalize().into_bytes();
    let off = (h[19] & 0x0f) as usize;
    let bin = ((h[off] as u32 & 0x7f) << 24) | ((h[off + 1] as u32) << 16) | ((h[off + 2] as u32) << 8) | h[off + 3] as u32;
    bin % 10u32.pow(DIGITS)
}

/// Pas courant pour l'heure Unix `now` (secondes).
pub fn step_at(now: u64) -> u64 {
    now / STEP
}

/// Vérifie `code` pour le secret base32 à l'instant `now` (±1 pas). Renvoie le pas accepté,
/// à retenir pour refuser une seconde utilisation du même code (`last_step`).
pub fn verify(secret_b32: &str, code: &str, now: u64, last_step: Option<u64>) -> Option<u64> {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    if code.len() != DIGITS as usize || !code.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let want: u32 = code.parse().ok()?;
    let secret = base32_decode(secret_b32)?;
    let cur = step_at(now);
    [cur.saturating_sub(1), cur, cur + 1].into_iter().find(|&s| last_step.is_none_or(|l| s > l) && crate::auth::constant_eq(&format!("{:06}", hotp(&secret, s)), &format!("{want:06}")))
}

/// Adresse à scanner dans l'application d'authentification.
pub fn otpauth_uri(issuer: &str, account: &str, secret_b32: &str) -> String {
    let enc = |s: &str| percent_encoding::utf8_percent_encode(s, percent_encoding::NON_ALPHANUMERIC).to_string();
    format!("otpauth://totp/{}:{}?secret={secret_b32}&issuer={}&algorithm=SHA1&digits={DIGITS}&period={STEP}", enc(issuer), enc(account), enc(issuer))
}

/// Heure Unix actuelle (secondes).
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc6238_vectors() {
        // Secret de la RFC 6238 (SHA-1) : « 12345678901234567890 ». Codes à 8 chiffres de la
        // RFC ramenés à 6 (mêmes derniers chiffres).
        let secret = b"12345678901234567890";
        for (t, code8) in [(59u64, 94287082u32), (1111111109, 7081804), (1111111111, 14050471), (1234567890, 89005924), (2000000000, 69279037)] {
            assert_eq!(hotp(secret, step_at(t)), code8 % 1_000_000, "t = {t}");
        }
    }

    #[test]
    fn base32_round_trip_and_tolerance() {
        let s = new_secret();
        assert_eq!(s.len(), 32);
        let bytes = base32_decode(&s).unwrap();
        assert_eq!(base32_encode(&bytes), s);
        assert_eq!(base32_decode(&s.to_lowercase()), Some(bytes.clone()));
        assert!(base32_decode("ABC1").is_none(), "1 n'est pas du base32");
    }

    #[test]
    fn verify_window_and_no_reuse() {
        let s = new_secret();
        let raw = base32_decode(&s).unwrap();
        let now = 1_700_000_000;
        let code = format!("{:06}", hotp(&raw, step_at(now)));
        let used = verify(&s, &code, now, None).expect("code du pas courant");
        assert!(verify(&s, &code, now, Some(used)).is_none(), "jamais deux fois");
        let prev = format!("{:06}", hotp(&raw, step_at(now) - 1));
        assert!(verify(&s, &prev, now, None).is_some(), "pas précédent toléré");
        let old = format!("{:06}", hotp(&raw, step_at(now) - 3));
        assert!(verify(&s, &old, now, None).is_none());
        assert!(verify(&s, "12 34", now, None).is_none());
        assert!(otpauth_uri("Rusty Share", "anne", &s).starts_with("otpauth://totp/Rusty%20Share:anne?secret="));
    }
}
