# 01 Mise en page

Deux pages types couvrent toutes les applications. Le choix dépend du nombre de sections, pas de la taille de l'application.

## Choisir la page type

| Situation | Page type |
|---|---|
| Une seule tâche principale (vérifier un fichier, convertir, signer) | **Une tâche** |
| Trois sections ou plus (tableau de bord, scan, historique, journal) | **Plusieurs outils** |
| Deux sections | Une tâche, la seconde section dans une fenêtre ou un onglet de contenu |

## Page « Une tâche »

De haut en bas :

1. **En-tête** (`header-height`, fond `bg-panel`) : logo d'application avec point de statut, nom (`title` à 18 px), description courte (`caption`), puce de version (mono), puis à droite le bouton Langue et le rouage Paramètres.
2. **Contenu** centré, largeur max `content-max`, marge `space-6`, écart `space-4` entre les blocs :
   - zone de dépôt ou carte de l'élément chargé ;
   - panneau de réglages, une ligne par réglage : libellé à gauche, contrôle à droite, séparateur `border` fin entre les lignes ;
   - rangée d'actions alignée à droite : secondaire puis principale ;
   - barre de progression cliquable (pendant le traitement) ;
   - bannière de résultat.
3. **Barre d'état** (`statusbar-height`) en bas.
4. **Notifications** en bas à droite, au-dessus de la barre d'état.

## Page « Plusieurs outils »

1. **Menu latéral** (`sidebar-width`, fond `bg-panel`) :
   - en haut : logo avec point de statut, nom de l'application, version, flèche de réduction ;
   - au milieu : les sections, l'active marquée par un trait orange de 3 px à gauche et le fond `bg-raised` ;
   - en bas : Langue et À propos.
   - Réduit (`sidebar-collapsed`) : icônes seules avec infobulle, flèche inversée pour rouvrir. L'état est mémorisé dans les réglages.
2. **Barre d'outils** (`header-height`) : titre de la section à gauche, actions à droite, séparateur vertical, puis rouage Paramètres tout à droite.
3. **Contenu** : marge `space-6`, cartes et tableaux.
4. **Barre d'état** sur toute la largeur, en bas.
5. **Notifications** en bas à droite.

## Éléments identiques dans toutes les applications

- En-tête (ou haut du menu latéral) : logo, nom, version.
- Rouage Paramètres en haut à droite, bouton Langue.
- Barre d'état : statut réseau, état des langues, mise à jour disponible, version.
- Notifications.
- Fenêtres communes : Langue, Mise à jour, À propos, Paramètres.

## Barre d'état

Contenu de gauche à droite : point réseau + « En ligne » / « Hors ligne - langues locales utilisées », état des packs de langue, espace, bouton orange « Mise à jour vX.Y.Z disponible » si présent, version en mono.

## Fenêtres de dialogue

Rayon `radius-xl`, ombre `shadow-dialog`, fond `bg-panel`, voile sombre derrière. En-tête avec icône, titre et bouton fermer. Pied avec actions alignées à droite, l'action principale en dernier. Le focus clavier reste piégé dans la fenêtre tant qu'elle est ouverte, Échap la ferme.
