# 03 Clavier

Toute application doit être utilisable au clavier seul, sur le principe : passer de zone en zone, aller directement à une zone, se déplacer dans la zone.

## Zones

| N° | Zone | Raccourci | Couleur du schéma |
|---|---|---|---|
| 1 | Menu (page plusieurs outils) ou en-tête (page une tâche) | `Alt+1` | `zone-menu` |
| 2 | Barre d'outils | `Alt+2` | `zone-toolbar` |
| 3 | Contenu | `Alt+3` | `zone-content` |
| 4 | Barre d'état | `Alt+4` | `zone-status` |
| 5 | Notifications (si présentes) | `Alt+5` | `zone-notify` |

Sur macOS, `⌘1` à `⌘5` remplacent `Alt+1` à `Alt+5` (`Option+chiffre` tape des caractères spéciaux).

À l'entrée dans une zone : contour de la zone `accent-teal` et badge « n° + nom » affiché 1 s.

## Liste des touches

### Passer d'une zone à l'autre

| Touche | Action |
|---|---|
| `F6` / `Maj+F6` | Zone suivante / précédente, dans l'ordre 1 à 5 |
| `Alt+1` … `Alt+5` | Aller directement à la zone |
| `Échap` | Quitter l'élément et revenir au niveau de la zone, ou fermer la fenêtre ou la notification ouverte |

### Dans une zone

| Touche | Action |
|---|---|
| `Tab` / `Maj+Tab` | Élément suivant / précédent |
| `↑` `↓` | Menu, listes, lignes de tableau |
| `←` `→` | Position d'un slider. Dans le menu : replier / déplier |
| `Début` / `Fin` | Premier / dernier élément de la zone |
| `Entrée` | Activer. Sur une barre de chargement : afficher le détail. Sur une notification : dérouler |
| `Espace` | Basculer un slider. Maintenu sur l'œil : afficher le mot de passe |

### Actions globales

| Touche | Action |
|---|---|
| `Ctrl+Entrée` | Action principale de la page |
| `Ctrl+,` (macOS `⌘,`) | Paramètres |
| `Ctrl+C` | Copier l'élément sélectionné (comme le double-clic) |
| `F2` | Éditer le chemin sélectionné (comme l'appui long) |
| `F5` | Actualiser / relancer |
| `F1` | Afficher le schéma des zones et cette liste |

## Touches réservées, jamais utilisées

| Touche | Raison |
|---|---|
| `Ctrl+Alt+…` et `AltGr+…` | Identiques sur clavier suisse : `@`, `#`, `|` |
| `Alt+F4`, `F10`, `F11`, `F12` | Fermer, menu système, plein écran, outils |
| `Win+…`, `⌘+Tab`, `⌘+Espace` | Raccourcis du système d'exploitation |
| `Option+…` sur macOS | Saisie de caractères spéciaux |

**À valider :** confirmer à l'implémentation qu'aucun raccourci `Alt+1` à `Alt+5` n'est pris par défaut sous Windows et les bureaux Linux courants (GNOME, KDE, XFCE).
