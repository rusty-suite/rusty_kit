# 05 Langues et textes

## Règles de rédaction

- Aucun texte affiché n'est écrit dans le code. Chaque zone de texte est une clé (ex. `verify_button`) résolue dans le pack de langue actif.
- Les textes paramétrés utilisent des variables nommées : `"{count} langue(s) disponible(s)"`.
- Les messages produits en arrière-plan transportent une clé et ses paramètres, et sont traduits à l'affichage : ils suivent un changement de langue.
- Ton : vouvoiement absent, phrases courtes, verbe d'action sur les boutons (« Vérifier », « Installer et redémarrer »).
- Pas de tiret cadratin dans les textes, utiliser un tiret simple.

## Longueur des textes

- Aucun composant n'a de largeur fixe pour du texte : boutons, valeurs de sliders, puces et onglets suivent la longueur du texte.
- Prévoir l'allemand (souvent le plus long) : « Install and restart » devient « Installieren und neu starten ».
- Un texte qui ne tient pas est coupé avec des points de suspension et affiché complet en infobulle, jamais réduit en taille.

## Langues de base

`EN_en` (défaut), `FR_fr`, `CH_fr`, `DE_de`, `CH_de`, `IT_it`, `CH_it`. Repli : langue choisie, puis sa version intégrée, puis l'anglais.

## Packs de langue

- Les packs sont intégrés au binaire et copiés dans le dossier de travail de l'application au premier lancement.
- Au démarrage, si le réseau est actif, l'application vérifie sur le dépôt si de nouveaux packs existent ou ont changé, et met à jour les fichiers locaux.
- Hors ligne : les packs locaux sont utilisés, sans message bloquant (barre d'état « Hors ligne - langues locales utilisées »).
- Un pack local incomplet est complété par la version intégrée, puis par l'anglais.

**Validé (2026-11-28, responsable de la suite) :** format TOML (`cle = "texte"`, sections, variables `{nom}`), comme toutes les applications existantes.
