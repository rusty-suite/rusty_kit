//! Authentification : mots de passe (Argon2id), jetons aléatoires, sessions web et
//! limitation des essais de connexion par adresse.

use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Longueur minimale d'un mot de passe de compte.
pub const MIN_PASSWORD: usize = 10;
/// Essais de connexion ratés tolérés par adresse avant blocage temporaire.
pub const MAX_FAILURES: u32 = 8;
pub const LOCKOUT: Duration = Duration::from_secs(300);
/// Durée de vie d'une session web inactive.
pub const SESSION_IDLE: Duration = Duration::from_secs(8 * 3600);

/// Empreinte Argon2id d'un mot de passe (sel aléatoire ; seule l'empreinte est gardée).
pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default().hash_password(password.as_bytes(), &salt).map(|h| h.to_string()).map_err(|e| e.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|h| Argon2::default().verify_password(password.as_bytes(), &h).is_ok())
}

/// Jeton aléatoire de 32 octets, encodé en base64 URL (43 caractères).
pub fn random_token() -> String {
    use base64::Engine;
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).expect("générateur aléatoire du système");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Empreinte SHA-256 d'un jeton (on garde l'empreinte, jamais le jeton en clair).
pub fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

/// Comparaison en temps constant (jetons, empreintes).
pub fn constant_eq(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Session web : identité de l'utilisateur et jeton anti-CSRF de la session.
#[derive(Clone, Debug, PartialEq)]
pub struct Session<W> {
    pub who: W,
    pub csrf: String,
}

/// Sessions web (jeton de cookie → identité) et compteur d'échecs par adresse.
pub struct Sessions<W: Clone> {
    sessions: Mutex<HashMap<String, (Session<W>, Instant)>>,
    failures: Mutex<HashMap<IpAddr, (u32, Instant)>>,
}

impl<W: Clone> Default for Sessions<W> {
    fn default() -> Self {
        Self { sessions: Mutex::new(HashMap::new()), failures: Mutex::new(HashMap::new()) }
    }
}

impl<W: Clone> Sessions<W> {
    /// Ouvre une session ; renvoie (jeton du cookie, session avec son jeton CSRF).
    pub fn create(&self, who: W) -> (String, Session<W>) {
        let token = random_token();
        let session = Session { who, csrf: random_token() };
        if let Ok(mut s) = self.sessions.lock() {
            s.retain(|_, (_, seen)| seen.elapsed() < SESSION_IDLE);
            s.insert(token.clone(), (session.clone(), Instant::now()));
        }
        (token, session)
    }

    /// Session d'un jeton (prolongée à chaque usage), ou `None` si inconnue ou expirée.
    pub fn get(&self, token: &str) -> Option<Session<W>> {
        let mut s = self.sessions.lock().ok()?;
        let entry = s.get_mut(token)?;
        if entry.1.elapsed() > SESSION_IDLE {
            s.remove(token);
            return None;
        }
        entry.1 = Instant::now();
        Some(entry.0.clone())
    }

    pub fn remove(&self, token: &str) {
        if let Ok(mut s) = self.sessions.lock() {
            s.remove(token);
        }
    }

    /// Ferme toutes les sessions qui vérifient `f` (compte supprimé, mot de passe changé).
    pub fn remove_where(&self, f: impl Fn(&W) -> bool) {
        if let Ok(mut s) = self.sessions.lock() {
            s.retain(|_, (sess, _)| !f(&sess.who));
        }
    }

    /// `true` si l'adresse est bloquée après trop d'échecs.
    pub fn locked(&self, ip: IpAddr) -> bool {
        self.failures.lock().ok().and_then(|f| f.get(&ip).copied()).is_some_and(|(n, since)| n >= MAX_FAILURES && since.elapsed() < LOCKOUT)
    }

    pub fn failed(&self, ip: IpAddr) {
        if let Ok(mut f) = self.failures.lock() {
            let e = f.entry(ip).or_insert((0, Instant::now()));
            if e.1.elapsed() >= LOCKOUT {
                *e = (0, Instant::now());
            }
            e.0 += 1;
            e.1 = Instant::now();
        }
    }

    pub fn succeeded(&self, ip: IpAddr) {
        if let Ok(mut f) = self.failures.lock() {
            f.remove(&ip);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_are_hashed_and_verified() {
        let h = hash_password("correct horse battery").unwrap();
        assert!(h.starts_with("$argon2id$"));
        assert!(verify_password("correct horse battery", &h));
        assert!(!verify_password("wrong", &h));
        assert!(!verify_password("x", "pas une empreinte"));
    }

    #[test]
    fn tokens_are_random_and_compared_safely() {
        let (a, b) = (random_token(), random_token());
        assert_eq!(a.len(), 43);
        assert_ne!(a, b);
        assert!(constant_eq(&token_hash(&a), &token_hash(&a)));
        assert!(!constant_eq(&token_hash(&a), &token_hash(&b)));
    }

    #[test]
    fn sessions_and_lockout() {
        let s: Sessions<String> = Sessions::default();
        let (token, sess) = s.create("alice".into());
        assert_eq!(s.get(&token).unwrap(), sess);
        assert_ne!(sess.csrf, token);
        s.remove_where(|w| w == "alice");
        assert!(s.get(&token).is_none());
        let ip: IpAddr = "10.0.0.9".parse().unwrap();
        for _ in 0..MAX_FAILURES {
            assert!(!s.locked(ip));
            s.failed(ip);
        }
        assert!(s.locked(ip));
        s.succeeded(ip);
        assert!(!s.locked(ip));
    }
}
