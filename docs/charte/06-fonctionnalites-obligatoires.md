# 06 Fonctionnalités obligatoires

Chaque application de la suite embarque ces fonctions, à partir du code commun. Elles ne sont jamais réécrites application par application.

## Validées

### Multilingue
Changement de langue à chaud depuis le bouton Langue, textes en variables, packs mis à jour depuis le dépôt quand le réseau est actif (détail : 05 Langues et textes).

### Vérification du réseau
Détection de la connexion au démarrage et avant chaque téléchargement. Résultat affiché dans la barre d'état. Aucune fonction locale ne dépend du réseau.

### Mise à jour automatique avec retour arrière
1. L'application vérifie la présence d'une nouvelle version (manifeste de version sur le dépôt).
2. Le binaire est téléchargé dans un tampon, puis sa signature et son SHA-256 sont vérifiés.
3. L'ancienne version est conservée en sauvegarde et un marqueur « mise à jour en attente » est écrit.
4. Au redémarrage, la nouvelle version doit se déclarer saine (temps de fonctionnement minimal sans plantage ou fermeture propre).
5. Si elle plante avant, l'application restaure automatiquement l'ancienne version au lancement suivant et affiche la bannière « Version précédente restaurée ».
6. Un plantage écrit un rapport dans le journal avant l'arrêt.

## Validées le 2026-11-28 (responsable de la suite)

- Fenêtre À propos standard : version, licence, lien GitHub, auteurs (version et licence lues depuis `Cargo.toml`).
- Réglages persistants (langue, état du menu, préférences de mise à jour).
- Journal de l'application avec rotation, ouvrable depuis les notifications et les barres de progression.
- Mode ligne de commande **seulement là où il est utile** (en plus de l'interface graphique).
- Instance unique : un second lancement transmet ses arguments à l'instance ouverte.
- Mise à l'échelle selon le DPI de l'écran.
- Signature des binaires avec le certificat de signature de code de la suite (en lien avec Rusty Seal et l'installeur Suite Install).
