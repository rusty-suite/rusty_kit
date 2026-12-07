# HelpBadge (pastille d'aide « ? »)

`rusty_ui::page_editor::help_badge(ui, id, titre, texte)` (kit ≥ v0.19.0). Exemple : Rusty Signature, bloc Page web (« instantané » de la page).

- Rond de 16 (trait 1,2) avec `QUESTION_MARK`, `text-muted` au repos, `accent-teal-text` au survol ; anneau de focus au clavier.
- **Survol** : le titre (facultatif, `label-strong`) et le texte (`caption`, `text-secondary`) en infobulle, largeur au plus `HELP_WIDTH` (320).
- **Clic** : le même contenu reste affiché dans une bulle sous la pastille jusqu'à un clic ailleurs.
- Pour une explication utile mais secondaire : à placer à droite du réglage concerné, jamais à la place d'un message d'erreur ou d'un avertissement (bannière).
