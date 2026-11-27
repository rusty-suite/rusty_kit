# Toast

Notification éphémère en bas à droite.

- Fond `bg-raised`, bordure `border-strong`, ombre `shadow-toast`, rayon 8 px, icône 18 px à la couleur d'état.
- **Fermer** : rond × de 20 px dans le coin haut droit. Repos `border`, survol `border-strong`, **clic `danger` (rouge)**.
- **Message long** : réduit à une ligne avec « Afficher plus » ; déroulé, il affiche le texte complet et les actions (Réessayer, Journal...).
- Durée : réussite et info 4 s, avertissement 8 s, erreur et mise à jour jusqu'à fermeture. Pause au survol et au focus.
- 3 visibles au maximum, la plus récente en bas. Clavier : `Alt+5`, `Entrée` déroule, `Échap` ferme.
