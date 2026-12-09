# Calendar (bouton calendrier)

`rusty_ui::calendar::calendar_button(ui, id, &mut valeur, taille)` (kit ≥ v0.20.0). Exemple : Rusty Checklist, champ « Date ».

- Bouton icône `CALENDAR_BLANK` à côté d'un champ de texte (formulaire, feuille d'un éditeur, panneau) ; `text-secondary` au repos, `accent-teal-text` au survol ou ouvert ; anneau de focus au clavier.
- **Clic** : le mois de la date déjà saisie (sinon le mois en cours) s'ouvre sous le bouton : ‹ Mois année ›, jours de la semaine (lundi en premier), grille des jours, lien « Aujourd'hui ».
- Jour choisi : fond `accent-teal`, texte `bg-window` ; aujourd'hui : contour `accent-teal` ; samedi et dimanche en `text-secondary`.
- Un clic sur un jour écrit `jj.mm.aaaa` dans le champ et ferme le calendrier ; un clic ailleurs le ferme sans rien changer. La saisie au clavier reste toujours possible.
- Dates lues : `jj.mm.aaaa`, `jj/mm/aaaa`, `aaaa-mm-jj` (`calendar::Date::parse`) ; écrites : `jj.mm.aaaa` (`Date::format`).
- Textes : section `[kit]` du pack de langue (`calendar`, `previous_month`, `next_month`, `today`, `months`, `weekdays` en listes séparées par des virgules).
