# Badge

Nature d'un élément (modèle, copie, partagée, brouillon, local), toujours avec le mot.

- Pilule de `badge-height` (20), marge horizontale 8, rayon pilule, texte 11 px gras en majuscules, bordure 1.
- Teintes `BadgeKind` : `Info` (info-bg / info-border / accent-teal-text), `Accent` (accent-rust-bg / -border / -text), `Success` (success-bg / -border / success-text), `Warning` (warning-bg / -border / warning-text), `Danger`, `Neutral` (bg-raised / border-strong / text-secondary).
- Jamais la couleur seule : le mot porte le sens.
- Code : `rusty_ui::badge(ui, texte, BadgeKind::Info)` ; dans un tableau : `explorer::Cell::Badge`.
