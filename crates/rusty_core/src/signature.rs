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

/// Ce que Windows lit de la signature Authenticode d'un fichier, sans décider de la
/// confiance : utile aux programmes qui affichent ou vérifient des signatures d'autres
/// éditeurs (lecteur de certificats, outil de signature).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileSignature {
    /// État Windows (`Valid`, `NotSigned`, `HashMismatch`, `NotTrusted`, `Expired`, `0x…`).
    pub status: String,
    /// Empreinte SHA-1 du certificat signataire, en hexadécimal majuscule (vide sans signature).
    pub thumbprint: String,
    /// Nom simple du signataire.
    pub signer: String,
    /// Certificat signataire (DER).
    pub signer_der: Option<Vec<u8>>,
    /// Certificat de l'horodatage (contre-signature), s'il y en a une.
    pub timestamp_der: Option<Vec<u8>>,
}

/// Lit la signature Authenticode d'un fichier par l'API Windows (WinTrust et CryptoAPI) :
/// aucun programme externe n'est lancé. (Un ancien passage par PowerShell
/// `-EncodedCommand` faisait réagir les antivirus, qui y voient un détournement d'outil
/// système.) Pas de vérification de révocation en ligne : la lecture ne dépend pas du
/// réseau et reste rapide.
#[cfg(windows)]
pub fn read_file(path: &Path) -> FileSignature {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Security::Cryptography::{CertGetCertificateContextProperty, CertGetNameStringW, CERT_CONTEXT, CERT_NAME_SIMPLE_DISPLAY_TYPE, CERT_SHA1_HASH_PROP_ID};
    use windows_sys::Win32::Security::WinTrust::{
        WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData, WinVerifyTrust, CRYPT_PROVIDER_SGNR, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0,
        WINTRUST_FILE_INFO, WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE,
    };

    /// Premier certificat de la chaîne d'un signataire (le sien), ou nul.
    unsafe fn first_cert(sgnr: *const CRYPT_PROVIDER_SGNR) -> *const CERT_CONTEXT {
        if sgnr.is_null() || (*sgnr).csCertChain == 0 || (*sgnr).pasCertChain.is_null() {
            return null();
        }
        (*(*sgnr).pasCertChain).pCert
    }
    unsafe fn der(cert: *const CERT_CONTEXT) -> Option<Vec<u8>> {
        if cert.is_null() || (*cert).pbCertEncoded.is_null() {
            return None;
        }
        Some(std::slice::from_raw_parts((*cert).pbCertEncoded, (*cert).cbCertEncoded as usize).to_vec())
    }

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut file = WINTRUST_FILE_INFO { cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32, pcwszFilePath: wide.as_ptr(), hFile: null_mut(), pgKnownSubject: null_mut() };
    // SAFETY : structure C remplie à zéro puis complétée ; `file` et `wide` vivent
    // jusqu'à la fermeture de l'état (WTD_STATEACTION_CLOSE) en fin de fonction.
    let mut data: WINTRUST_DATA = unsafe { std::mem::zeroed() };
    data.cbStruct = std::mem::size_of::<WINTRUST_DATA>() as u32;
    data.dwUIChoice = WTD_UI_NONE;
    data.fdwRevocationChecks = WTD_REVOKE_NONE;
    data.dwUnionChoice = WTD_CHOICE_FILE;
    data.Anonymous = WINTRUST_DATA_0 { pFile: &mut file };
    data.dwStateAction = WTD_STATEACTION_VERIFY;
    data.dwProvFlags = WTD_CACHE_ONLY_URL_RETRIEVAL;
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let hr = unsafe { WinVerifyTrust(null_mut(), &mut action, &mut data as *mut _ as *mut _) };

    // Certificat signataire et contre-signature (horodatage), lus dans l'état gardé.
    let mut out = FileSignature { status: status_name(hr), ..Default::default() };
    unsafe {
        let prov = WTHelperProvDataFromStateData(data.hWVTStateData);
        let sgnr = if prov.is_null() { null_mut() } else { WTHelperGetProvSignerFromChain(prov, 0, 0, 0) };
        let cert = first_cert(sgnr);
        if !cert.is_null() {
            let mut hash = [0u8; 20];
            let mut len = hash.len() as u32;
            if CertGetCertificateContextProperty(cert, CERT_SHA1_HASH_PROP_ID, hash.as_mut_ptr().cast(), &mut len) != 0 {
                out.thumbprint = hash[..len as usize].iter().map(|b| format!("{b:02X}")).collect();
            }
            let mut name = [0u16; 256];
            let n = CertGetNameStringW(cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, null(), name.as_mut_ptr(), name.len() as u32);
            if n > 1 {
                out.signer = String::from_utf16_lossy(&name[..n as usize - 1]);
            }
            out.signer_der = der(cert);
        }
        if !sgnr.is_null() && (*sgnr).csCounterSigners > 0 && !(*sgnr).pasCounterSigners.is_null() {
            // Horodatage présent même si son certificat n'est pas lisible : DER vide.
            out.timestamp_der = Some(der(first_cert((*sgnr).pasCounterSigners)).unwrap_or_default());
        }
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(null_mut(), &mut action, &mut data as *mut _ as *mut _);
    }
    out
}

#[cfg(not(windows))]
pub fn read_file(_path: &Path) -> FileSignature {
    FileSignature { status: "Unsupported".into(), ..Default::default() }
}

/// Vérifie la signature Authenticode d'un fichier : valide et d'un certificat de la suite.
#[cfg(windows)]
pub fn check_file(path: &Path) -> Signature {
    let s = read_file(path);
    from_parts(&s.status, &s.thumbprint, s.signer, s.timestamp_der.is_some())
}

/// Nom de l'état renvoyé par WinVerifyTrust (mêmes noms que l'état Authenticode de
/// Windows, affichés dans « À propos »).
#[cfg_attr(not(windows), allow(dead_code))]
fn status_name(hr: i32) -> String {
    match hr as u32 {
        0 => "Valid".into(),
        0x800B_0100 => "NotSigned".into(),
        0x8009_6010 => "HashMismatch".into(),
        0x800B_0109 | 0x800B_0111 => "NotTrusted".into(),
        0x800B_0101 => "Expired".into(),
        code => format!("0x{code:08X}"),
    }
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
    fn windows_states_have_readable_names() {
        assert_eq!(status_name(0), "Valid");
        assert_eq!(status_name(0x800B_0100u32 as i32), "NotSigned");
        assert_eq!(status_name(0x8009_6010u32 as i32), "HashMismatch");
        assert_eq!(status_name(0x1234), "0x00001234");
    }

    /// Fichier signé réel (programme Rusty Suite publié) : `RUSTY_SIGNED_FILE=<chemin>`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn real_signed_file_is_trusted() {
        let path = std::env::var("RUSTY_SIGNED_FILE").expect("RUSTY_SIGNED_FILE");
        let sig = check_file(Path::new(&path));
        eprintln!("{sig:?}");
        assert!(matches!(sig, Signature::Trusted { timestamped: true, .. }), "{sig:?}");
    }

    /// Programme signé de Windows (signature intégrée et horodatée) : signataire lu.
    #[cfg(windows)]
    #[test]
    fn windows_program_signature_is_read() {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        let s = read_file(&Path::new(&root).join("explorer.exe"));
        // explorer.exe peut être signé par catalogue (pas de signature intégrée) : alors
        // seul l'état est garanti.
        if s.signer_der.is_some() {
            assert_eq!(s.thumbprint.len(), 40, "{s:?}");
            assert!(!s.signer.is_empty());
        }
        let unsigned = read_file(&std::env::current_exe().unwrap());
        assert_eq!(unsigned.status, "NotSigned", "{unsigned:?}");
        assert!(unsigned.signer_der.is_none() && unsigned.timestamp_der.is_none());
    }

    /// Le binaire de test n'est pas signé : jamais « de confiance ».
    #[cfg(windows)]
    #[test]
    fn test_binary_is_not_trusted() {
        assert!(!check_self().is_trusted());
    }
}
