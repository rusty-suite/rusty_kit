# ActionButton

Bouton d'action principal qui affiche l'état de son traitement : repos, en cours, réussi, erreur.

## États
| État | Fond | Contenu |
|---|---|---|
| Repos | `accent-rust` | Libellé de l'action |
| En cours | `warning` | Animation A (16 px) + « Vérification... » ; non cliquable |
| Réussi | `success` | Coche + libellé du résultat |
| Erreur | `danger` | Croix + libellé de l'erreur |

Texte toujours `on-accent`. Retour au repos 2,5 s après la fin. Transition de couleur 0,2 s. Le point du logo de l'application suit les mêmes couleurs.

## L'application fournit
Les clés de texte des quatre états et la tâche à exécuter.
