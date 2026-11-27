# 07 Implémentation egui

Correspondance entre la charte et le code Rust. Toutes les applications utilisent le même module de thème et les mêmes composants communs.

## Bibliothèques

- Interface : **egui / eframe**, version épinglée commune à toute la suite (Hash Checker utilise la 0.31). Dialogues de fichiers : `rfd`.
- Icônes : police **Phosphor** via le crate `egui-phosphor`. **Validé (2026-11-28, responsable de la suite).**
- Polices : Inter et JetBrains Mono embarquées dans le binaire (`include_bytes!`) et enregistrées au démarrage. Vérifier leurs licences (SIL Open Font License) avant distribution.

## Thème

- Un seul module `theme.rs` contient les valeurs de `tokens.json` sous forme de constantes, et les applique au démarrage aux `Visuals` et au `Style` d'egui.
- Interdit : `Color32::from_rgb(...)` ou une taille écrite en dur dans le code d'une application. Toujours passer par les constantes du thème.
- Les états de contrôles (repos, survol, pressé, focus, désactivé) sont définis une fois dans le thème.

## Composants

Chaque composant de l'onglet Composants correspond à une fonction ou un widget commun (ex. `action_button`, `slider3`, `path_field`, `copy_value`, `password_field`, `toast`, `logo_loader`). Une application assemble ces composants, elle n'en redessine pas.

## Animations

Dessinées avec le `Painter` d'egui à partir des tracés du logo, en demandant un nouveau rendu tant que l'animation tourne. L'œil (E, G) est découpé à la forme de la partie blanche du R.

## Défilement et clavier

- Chaque zone est une `ScrollArea` indépendante : le défilement s'applique à la zone survolée.
- Les zones et raccourcis du chapitre 03 sont gérés par un module clavier commun qui place le focus dans la zone demandée.

## Contrainte connue

Le profil de compilation `release` de Hash Checker utilise `panic = "abort"` : une panique ne peut pas être rattrapée dans le programme. Le retour arrière de mise à jour repose donc sur le marqueur et la vérification au lancement suivant (chapitre 06), pas sur une récupération en cours d'exécution.
