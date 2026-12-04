# 04 Animations

Toutes les attentes utilisent le logo. Chaque usage a son animation, en grand pour un écran vide et en 16 px à côté d'un texte.

## Une animation par usage

| Lettre | Usage | Animation |
|---|---|---|
| A | Chargement dans un élément (bouton, zone, barre d'état) | Le point tourne autour du R. Remplace le cercle de chargement. Le curseur reste celui du système. |
| B | Ouverture du logiciel | Le R se dessine au trait puis se remplit, sans le point. Le point apparaît à la fin : l'application est prête. |
| C | Mise à jour en attente | Le R respire 3 fois puis s'arrête, sans le point. Relancé à intervalle régulier, toujours accompagné du bouton de la barre d'état. |
| D | Ouverture de fichier | Le logo rebondit et s'écrase au contact, l'ombre rétrécit en l'air. |
| E1 | Chiffrement | Rebond, œil fermé pendant tout le chiffrement. Il s'ouvre une fois terminé. |
| E2 | Déchiffrement | Rebond, œil ouvert qui regarde à gauche, à droite et cligne. |
| F | Chargement avec statut visuel, durée inconnue | Le R se dessine pendant que le point tourne. Si le pourcentage est connu, utiliser la barre de progression. |
| G | Scan réseau, recherche | L'œil suit le point qui tourne autour du R et cligne de temps en temps. |

En 16 px, l'œil n'est plus lisible : à côté d'un texte, préférer A, B, C, D ou F.

## Statut du point du logo

| Statut | Couleur | Token | Comportement |
|---|---|---|---|
| Repos | Blanc | `status-idle` | Rien en cours |
| En cours | Jaune | `warning` | Halo qui pulse, animation de l'usage |
| Réussi | Vert | `success` | Petit rebond, retour au blanc après 2,5 s |
| Erreur | Rouge | `danger` | Le logo tremble brièvement, le point reste rouge jusqu'à la lecture du message |

Ce sont les quatre seuls statuts possibles. Ils sont identiques à ceux du bouton d'action.

## Durées de référence

| Animation | Cycle |
|---|---|
| A orbite | 1,4 s |
| B tracé | 3 s (apparition du point à 70 %) |
| C respiration | 3 × 1,2 s puis pause |
| D, E rebond | 0,9 s |
| E1 ouverture de l'œil | en fin d'opération |
| E2, G regard et clignement | 3,6 s / 4,8 s |
| F tracé + orbite | 2,4 s / 1,6 s |
| Transitions de contrôles (slider, bouton) | 0,18 à 0,2 s |
| Clignement de l'œil du mot de passe | 140 ms |

## Animation d'ouverture des vues web

Les programmes qui offrent une vue web (rusty_checklist, rusty_share…) ouvrent leur page
d'accueil par la même animation : le **logo du programme** apparaît en grandissant avec un
léger quart de tour, son nom monte en dessous, puis le tout s'efface (environ 1,6 s).

- Une seule fois par navigateur (cookie `<programme>_splash`), jamais pendant le travail.
- Jamais si le système demande moins d'animations (`prefers-reduced-motion`).
- Elle ne bloque rien : la page est déjà chargée dessous.
- Halo du logo à la teinte du programme (`--splash-glow`).

Implémentation commune : `rusty_server::splash` (`CSS`, `html` / `html_with_glow`,
`first_visit`, `seen_cookie`).
