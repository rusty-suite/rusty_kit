//! Signature numérique des programmes de la suite (charte, section 06).
//!
//! Les binaires Windows publiés portent une signature Authenticode du certificat de
//! signature de code de Rusty Suite. Le kit la vérifie :
//! - **au démarrage** (`check_self`, en arrière-plan) : affichée dans À propos ;
//! - **avant d'installer une mise à jour** (`check_file`, voir `update::install`) : une
//!   mise à jour sans signature de confiance est refusée, même si sa somme SHA-256 est
//!   bonne (un fichier `SHA256SUMS` peut être remplacé en même temps que le binaire).
//!
//! La confiance repose sur l'**empreinte** du certificat signataire (liste ci-dessous),
//! pas sur le seul nom : au renouvellement du certificat, ajouter la nouvelle empreinte
//! ici et publier le kit **avant** les premiers binaires signés avec lui.
//! Linux : pas de signature Authenticode ; la somme SHA-256 reste la vérification.

use std::path::Path;

/// Empreintes SHA-1 (majuscules) des certificats de signature de Rusty Suite.
/// Identifiants publics, lisibles dans chaque programme signé.
pub const TRUSTED_THUMBPRINTS: &[&str] = &[
    // Certum Code Signing 2021 CA, valable du 2026-12-01 au 2027-12-01.
    "148AF6936C983361BB0CC74D088F9A49134E7508",
];

/// Résultat de la vérification d'un fichier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signature {
    /// Signature valide d'un certificat de confiance (titulaire, horodatée ou non).
    Trusted { signer: String, timestamped: bool },
    /// Signature valide, mais d'un autre certificat.
    OtherSigner(String),
    /// Fichier non signé, ou modifié après signature (état Windows).
    NotSigned(String),
    /// Vérification impossible sur ce système (Linux) ou en cas d'erreur.
    Unknown(String),
}

impl Signature {
    pub fn is_trusted(&self) -> bool {
        matches!(self, Signature::Trusted { .. })
    }
}

/// Signature de l'exécutable en cours (quelques centaines de millisecondes sous Windows :
/// à appeler hors du fil de l'interface).
pub fn check_self() -> Signature {
    match std::env::current_exe() {
        Ok(exe) => check_file(&exe),
        Err(e) => Signature::Unknown(e.to_string()),
    }
}

/// Vérifie la signature Authenticode d'un fichier.
#[cfg(windows)]
pub fn check_file(path: &Path) -> Signature {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // Réponse écrite en octets UTF-8 : les accents du titulaire restent intacts même sans
    // console. Chemin passé par variable d'environnement (aucun souci de guillemets).
    let script = r#"
$s = Get-AuthenticodeSignature -LiteralPath $env:RUSTY_SIG_FILE
$c = $s.SignerCertificate
$o = @{ status = [string]$s.Status; thumbprint = $(if ($c) { $c.Thumbprint } else { '' })
        signer = $(if ($c) { $c.GetNameInfo('SimpleName', $false) } else { '' }); timestamped = [bool]$s.TimeStamperCertificate }
$b = [System.Text.Encoding]::UTF8.GetBytes((ConvertTo-Json -InputObject $o -Compress))
$out = [Console]::OpenStandardOutput(); $out.Write($b, 0, $b.Length); $out.Flush()
"#;
    let encoded = {
        let utf16: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
        base64_encode(&utf16)
    };
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &encoded])
        .env("RUSTY_SIG_FILE", path)
        .env_remove("PSModulePath")
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output();
    let reply = match output {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(e) => return Signature::Unknown(e.to_string()),
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&reply) else {
        return Signature::Unknown(reply);
    };
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    from_parts(&text("status"), &text("thumbprint"), text("signer"), v["timestamped"].as_bool().unwrap_or(false))
}

#[cfg(not(windows))]
pub fn check_file(_path: &Path) -> Signature {
    Signature::Unknown("Authenticode: Windows only".into())
}

/// Décision à partir de ce que Windows a lu (séparée pour être testée sans Windows).
pub fn from_parts(status: &str, thumbprint: &str, signer: String, timestamped: bool) -> Signature {
    if status != "Valid" {
        return Signature::NotSigned(status.to_string());
    }
    if TRUSTED_THUMBPRINTS.iter().any(|t| t.eq_ignore_ascii_case(thumbprint)) {
        Signature::Trusted { signer, timestamped }
    } else {
        Signature::OtherSigner(signer)
    }
}

/// Base64 standard (évite une dépendance pour quelques octets).
#[cfg_attr(not(windows), allow(dead_code))]
fn base64_encode(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            out.push(if i <= chunk.len() { A[(n >> shift & 63) as usize] as char } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trust_needs_valid_status_and_known_thumbprint() {
        assert!(from_parts("Valid", "148af6936c983361bb0cc74d088f9a49134e7508", "x".into(), true).is_trusted());
        assert_eq!(from_parts("Valid", "FFFF", "Other".into(), true), Signature::OtherSigner("Other".into()));
        assert_eq!(from_parts("HashMismatch", TRUSTED_THUMBPRINTS[0], "x".into(), true), Signature::NotSigned("HashMismatch".into()));
        assert_eq!(from_parts("NotSigned", "", String::new(), false), Signature::NotSigned("NotSigned".into()));
    }

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64_encode(b"Man"), "TWFu");
        assert_eq!(base64_encode(b"Ma"), "TWE=");
        assert_eq!(base64_encode(b"M"), "TQ==");
    }

    /// Le binaire de test n'est pas signé : jamais « de confiance ».
    #[cfg(windows)]
    #[test]
    fn test_binary_is_not_trusted() {
        assert!(!check_self().is_trusted());
    }
}
