# rusty_kit

Shared toolkit of the **Rusty Suite** applications: one look, one behaviour, one place to fix things.

🇬🇧 English · 🇫🇷 [Résumé en français](#en-français)

| Crate | Content |
|---|---|
| [`rusty_logo`](crates/rusty_logo) | Animated Rusty Suite logo: 8 animations by usage and the 4 status colours of the dot |
| [`rusty_ui`](crates/rusty_ui) | egui 0.31 theme generated from the charter tokens, embedded fonts (Inter, JetBrains Mono, Phosphor icons) and the charter components: header, sidebar, toolbar, status bar, buttons, action button, sliders, fields, path and copy fields, drop zone, file card, banners, notifications, progress bar, dialogs, keyboard zones, Language / About / Update windows |
| [`rusty_core`](crates/rusty_core) | Mandatory features: portable data folder, layered language packs (embedded, local, updated from GitHub), network check, settings, rotating log with crash report, single instance, auto-update with SHA-256 check and automatic rollback |

The design charter (colours, typography, components, keyboard, animations, texts) is in [`docs/charte`](docs/charte) (French).

## Use in an application

```toml
[dependencies]
rusty_ui   = { git = "https://github.com/rusty-suite/rusty_kit", tag = "v0.1.0" }
rusty_core = { git = "https://github.com/rusty-suite/rusty_kit", tag = "v0.1.0" }
```

Applications pin a tag: a change in the kit never reaches an application before it is deliberately updated.

```rust
rusty_ui::install(&cc.egui_ctx);                                    // theme + fonts
let lang = rusty_core::Lang::load(PACKS, &data_dir, &settings.common.language);
rusty_ui::set_texts(&cc.egui_ctx, rusty_ui::KitTexts::from_lookup(|k| lang.t(k)));
```

Try every component: `cargo run -p rusty_ui --example gallery` (`-- --tools` for the multi-tool page).

## Maintenance

- Charter values: edit `docs/charte/tokens.json`, then `python tools/gen_tokens.py`. A test fails if `tokens.rs` is out of date.
- Common texts (7 languages): edit `tools/gen_kit_lang.py`, then run it. A test checks that every language has the same keys.

## License

GNU GPL v3 or later (`GPL-3.0-or-later`), © rusty-suite, see [LICENSE](LICENSE).
Embedded fonts keep their own license: Inter and JetBrains Mono under the SIL Open Font License 1.1 (`crates/rusty_ui/fonts/*-OFL.txt`), Phosphor icons under the MIT license.

---

## En français

Boîte à outils commune des applications **Rusty Suite** : le thème et les composants de la charte (`rusty_ui`), le logo animé (`rusty_logo`) et les fonctions obligatoires (`rusty_core` : langues, réseau, réglages, journal, instance unique, mise à jour avec retour arrière). Chaque application l'utilise par un tag Git versionné. La charte complète est dans [`docs/charte`](docs/charte). Licence GPL-3.0 ou ultérieure.
