//! Langues (charte, 05 et 06) : packs TOML intégrés, copiés dans le dossier de données au
//! premier lancement, mis à jour depuis le dépôt quand le réseau est actif.
//!
//! Les textes sont empilés par couches, la dernière l'emportant :
//!   1. anglais : pack commun du kit puis pack de l'application (toutes les clés) ;
//!   2. langue choisie : pack commun du kit puis pack intégré de l'application ;
//!   3. fichier local `<données>/lang/<stem>.toml` (modifié ou téléchargé).
//! Un pack local incomplet garde donc la traduction intégrée, puis l'anglais ; une clé
//! introuvable s'affiche telle quelle (jamais de plantage).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Langues de base de la suite, l'anglais en premier (défaut et repli).
pub const STEMS: [&str; 7] = ["EN_en", "FR_fr", "CH_fr", "DE_de", "CH_de", "IT_it", "CH_it"];

/// Packs communs du kit (section `[kit]` : libellés des composants communs).
const KIT_PACKS: [(&str, &str); 7] = [
    ("EN_en", include_str!("../lang/EN_en.toml")),
    ("FR_fr", include_str!("../lang/FR_fr.toml")),
    ("CH_fr", include_str!("../lang/CH_fr.toml")),
    ("DE_de", include_str!("../lang/DE_de.toml")),
    ("CH_de", include_str!("../lang/CH_de.toml")),
    ("IT_it", include_str!("../lang/IT_it.toml")),
    ("CH_it", include_str!("../lang/CH_it.toml")),
];

/// Packs intégrés d'une application : `(stem, texte TOML)`, au moins `EN_en`.
pub type Packs = &'static [(&'static str, &'static str)];

/// Langue active : table plate `section.cle -> texte`.
#[derive(Clone, Debug, Default)]
pub struct Lang {
    pub stem: String,
    values: BTreeMap<String, String>,
}

impl Lang {
    /// Charge la langue `chosen` (vide = langue du système) pour une application.
    pub fn load(app_packs: Packs, data_dir: &Path, chosen: &str) -> Self {
        let stem = if chosen.is_empty() { system_stem().to_owned() } else { chosen.to_owned() };
        let mut values = BTreeMap::new();
        let local = std::fs::read_to_string(local_file(data_dir, &stem)).ok();
        let mut layers: Vec<&str> = Vec::new();
        layers.extend(kit_pack("EN_en"));
        layers.extend(app_pack(app_packs, "EN_en"));
        if stem != "EN_en" {
            layers.extend(kit_pack(&stem));
            layers.extend(app_pack(app_packs, &stem));
        }
        if let Some(l) = local.as_deref() {
            layers.push(l);
        }
        for text in layers {
            match toml::from_str::<toml::Table>(text) {
                Ok(table) => flatten("", &table, &mut values),
                Err(e) => log::warn!("Pack de langue illisible ignoré ({stem}) : {e}"),
            }
        }
        Self { stem, values }
    }

    /// Texte d'une clé (`section.cle`) ; la clé elle-même si elle n'existe nulle part.
    pub fn t(&self, key: &str) -> String {
        self.values.get(key).cloned().unwrap_or_else(|| key.to_owned())
    }

    /// Texte avec variables nommées : `tf("scan.found", &[("count", "3")])`.
    pub fn tf(&self, key: &str, args: &[(&str, &str)]) -> String {
        args.iter().fold(self.t(key), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
    }

    /// `true` si la clé existe dans au moins une couche.
    pub fn has(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }

    /// Code court affiché sur le bouton Langue (ex. « FR », « DE »).
    pub fn code(&self) -> String {
        self.stem.split('_').nth(1).unwrap_or("en").to_uppercase()
    }

    /// Toutes les clés chargées (tests de cohérence des applications).
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.values.keys()
    }
}

fn kit_pack(stem: &str) -> Option<&'static str> {
    KIT_PACKS.iter().find(|(s, _)| *s == stem).map(|(_, t)| *t)
}

fn app_pack(packs: Packs, stem: &str) -> Option<&'static str> {
    packs.iter().find(|(s, _)| *s == stem).map(|(_, t)| *t)
}

fn flatten(prefix: &str, table: &toml::Table, out: &mut BTreeMap<String, String>) {
    for (key, value) in table {
        let full = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
        match value {
            toml::Value::Table(sub) => flatten(&full, sub, out),
            toml::Value::String(s) => {
                out.insert(full, s.clone());
            }
            other => {
                out.insert(full, other.to_string());
            }
        }
    }
}

/// Langue du système, ramenée à l'une des langues de base (anglais par défaut).
pub fn system_stem() -> &'static str {
    stem_for_locale(&sys_locale::get_locale().unwrap_or_default())
}

fn stem_for_locale(locale: &str) -> &'static str {
    let l = locale.to_lowercase().replace('_', "-");
    match () {
        _ if l.starts_with("fr-ch") => "CH_fr",
        _ if l.starts_with("de-ch") => "CH_de",
        _ if l.starts_with("it-ch") => "CH_it",
        _ if l.starts_with("fr") => "FR_fr",
        _ if l.starts_with("de") => "DE_de",
        _ if l.starts_with("it") => "IT_it",
        _ => "EN_en",
    }
}

/// Fichier local d'une langue.
pub fn local_file(data_dir: &Path, stem: &str) -> PathBuf {
    data_dir.join("lang").join(format!("{stem}.toml"))
}

/// Nom affiché d'une langue (clé `lang_name` de son pack).
pub fn language_name(app_packs: Packs, stem: &str) -> String {
    for text in [app_pack(app_packs, stem), kit_pack(stem)].into_iter().flatten() {
        if let Some(name) = toml::from_str::<toml::Table>(text).ok().and_then(|t| t.get("lang_name").and_then(|v| v.as_str()).map(str::to_owned)) {
            return name;
        }
    }
    stem.to_owned()
}

/// Copie les packs intégrés de l'application dans `<données>/lang/` (charte 05) :
/// au premier lancement, et à chaque changement de version de l'application, pour qu'un
/// ancien fichier local ne masque jamais les textes d'une version plus récente.
pub fn install_local(app_packs: Packs, data_dir: &Path, app_version: &str) {
    let dir = data_dir.join("lang");
    let _ = std::fs::create_dir_all(&dir);
    let marker = dir.join(".version");
    let same_version = std::fs::read_to_string(&marker).map(|v| v.trim() == app_version).unwrap_or(false);
    for (stem, text) in app_packs {
        let path = local_file(data_dir, stem);
        if !same_version || !path.exists() {
            let _ = std::fs::write(path, text);
        }
    }
    let _ = std::fs::write(marker, app_version);
}

/// Clés d'un pack (table plate).
fn pack_keys(text: &str) -> Option<std::collections::BTreeSet<String>> {
    let table = toml::from_str::<toml::Table>(text).ok()?;
    let mut m = BTreeMap::new();
    flatten("", &table, &mut m);
    Some(m.into_keys().collect())
}

/// Met à jour les packs locaux depuis `raw.githubusercontent.com/rusty-suite/<repo>/main/lang/`.
/// À lancer dans un fil d'exécution séparé, seulement si le réseau est actif.
/// Renvoie le nombre de fichiers mis à jour. Un fichier distant invalide est ignoré.
/// Un pack distant n'est retenu que s'il contient toutes les clés du pack intégré de la
/// même langue : un pack plus ancien que le programme (clés manquantes) est ignoré.
pub fn refresh_remote(repo: &str, app_packs: Packs, data_dir: &Path, user_agent: &str) -> Result<usize, String> {
    let _ = std::fs::create_dir_all(data_dir.join("lang"));
    let mut updated = 0;
    for stem in STEMS {
        // Convention historique de la suite : le pack anglais s'appelle `EN_en.default.toml`.
        let names = [format!("{stem}.toml"), format!("{stem}.default.toml")];
        let Some(text) = names.iter().find_map(|name| {
            let url = format!("https://raw.githubusercontent.com/rusty-suite/{repo}/main/lang/{name}");
            ureq::get(&url).set("User-Agent", user_agent).timeout(std::time::Duration::from_secs(10)).call().ok()?.into_string().ok()
        }) else {
            continue; // langue absente du dépôt : rien à faire
        };
        let Some(remote_keys) = pack_keys(&text) else {
            log::warn!("Pack distant invalide ignoré : {stem}");
            continue;
        };
        if let Some(bundled) = app_pack(app_packs, stem).and_then(pack_keys) {
            if !bundled.is_subset(&remote_keys) {
                log::info!("Pack distant {stem} plus ancien que le programme : ignoré");
                continue;
            }
        }
        let path = local_file(data_dir, stem);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            std::fs::write(&path, text).map_err(|e| e.to_string())?;
            updated += 1;
        }
    }
    Ok(updated)
}

/// Vérifie qu'un ensemble de packs a exactement les clés de l'anglais (test à appeler par
/// chaque application). Renvoie la liste des écarts, vide si tout est cohérent.
///
/// Un pack illisible (TOML invalide) est signalé : au chargement il est ignoré en entier,
/// et l'application affiche alors ses clés (« toolbar.scan »…) à la place des textes.
/// Deux packs illisibles ayant les mêmes clés (aucune), la seule comparaison ne le voyait pas.
pub fn check_packs(packs: &[(&str, &str)]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut keys = |stem: &str, text: &str| -> Vec<String> {
        let mut m = BTreeMap::new();
        match toml::from_str::<toml::Table>(text) {
            Ok(t) => flatten("", &t, &mut m),
            Err(e) => problems.push(format!("{stem} : fichier illisible ({})", e.message())),
        }
        m.into_keys().collect()
    };
    let Some((_, en)) = packs.iter().find(|(s, _)| *s == "EN_en") else {
        return vec!["pack EN_en manquant".into()];
    };
    let reference = keys("EN_en", en);
    let mut all = Vec::new();
    for (stem, text) in packs {
        // EN_en est déjà lu (et signalé s'il est illisible) : la référence suffit.
        let k = if *stem == "EN_en" { reference.clone() } else { keys(stem, text) };
        all.push((*stem, k));
    }
    for (stem, k) in all {
        for missing in reference.iter().filter(|r| !k.contains(r)) {
            problems.push(format!("{stem} : clé manquante {missing}"));
        }
        for extra in k.iter().filter(|x| !reference.contains(x)) {
            problems.push(format!("{stem} : clé en trop {extra}"));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kit_packs_are_consistent() {
        assert_eq!(check_packs(&KIT_PACKS), Vec::<String>::new());
    }

    #[test]
    fn unreadable_packs_are_reported() {
        // Chaîne coupée par un vrai retour à la ligne : TOML invalide.
        let broken = "[a]\nb = \"un\ndeux\"\n";
        let problems = check_packs(&[("EN_en", broken), ("FR_fr", broken)]);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems.iter().all(|p| p.contains("illisible")));
        assert!(check_packs(&[("EN_en", "[a]\nb = \"x\"\n"), ("FR_fr", "[a]\nb = \"y\"\n")]).is_empty());
    }

    #[test]
    fn kit_packs_have_no_em_dash() {
        // Charte, 05 : pas de tiret cadratin dans les textes.
        for (stem, text) in KIT_PACKS {
            assert!(!text.contains('—'), "{stem} contient un tiret cadratin");
        }
    }

    #[test]
    fn layers_and_fallbacks() {
        static APP: [(&str, &str); 2] = [("EN_en", "[app]\ntitle = \"Tool\"\nonly_en = \"English\"\n"), ("FR_fr", "[app]\ntitle = \"Outil\"\n")];
        let dir = std::env::temp_dir().join(format!("rusty_core_lang_{}", std::process::id()));
        let fr = Lang::load(&APP, &dir, "FR_fr");
        assert_eq!(fr.t("app.title"), "Outil");
        assert_eq!(fr.t("app.only_en"), "English");
        assert_eq!(fr.t("kit.copied"), "Copié");
        assert_eq!(fr.t("missing.key"), "missing.key");
        assert_eq!(fr.code(), "FR");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn local_packs_are_replaced_when_the_version_changes() {
        static APP: [(&str, &str); 1] = [("EN_en", "[app]
title = \"v2\"
")];
        let dir = std::env::temp_dir().join(format!("rusty_core_install_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("lang")).unwrap();
        std::fs::write(local_file(&dir, "EN_en"), "[app]
title = \"v1\"
").unwrap();
        std::fs::write(dir.join("lang").join(".version"), "1.0.0").unwrap();
        install_local(&APP, &dir, "2.0.0");
        assert_eq!(Lang::load(&APP, &dir, "EN_en").t("app.title"), "v2");
        // Même version : une modification locale est conservée.
        std::fs::write(local_file(&dir, "EN_en"), "[app]
title = \"perso\"
").unwrap();
        install_local(&APP, &dir, "2.0.0");
        assert_eq!(Lang::load(&APP, &dir, "EN_en").t("app.title"), "perso");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn older_remote_pack_is_detected() {
        let bundled = pack_keys("[ui]
a = \"1\"
b = \"2\"
").unwrap();
        let older = pack_keys("[ui]
a = \"1\"
").unwrap();
        let newer = pack_keys("[ui]
a = \"1\"
b = \"2\"
c = \"3\"
").unwrap();
        assert!(!bundled.is_subset(&older));
        assert!(bundled.is_subset(&newer));
    }

    #[test]
    fn locale_mapping() {
        assert_eq!(stem_for_locale("fr-CH"), "CH_fr");
        assert_eq!(stem_for_locale("de_DE"), "DE_de");
        assert_eq!(stem_for_locale("ja-JP"), "EN_en");
    }
}
