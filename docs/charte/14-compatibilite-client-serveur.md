# 14 — Compatibilité entre un programme et son serveur

Un programme de la suite (client lourd) et son serveur sont mis à jour **séparément**. Un écart de version n'est un problème que s'il change ce qu'ils s'échangent : on compare donc un **numéro de protocole** et des **capacités**, jamais les versions des programmes. Seul un vrai conflit produit un message, et ce message dit **qui mettre à jour**.

Implémentation commune : `rusty_core::compat` (types, jugement) et `rusty_server::compat` (réponses du serveur, kit ≥ v0.23.0).

## 1. Ce que publie le serveur

`GET /api/info`, sans connexion (aucune donnée privée) :

```json
{ "app": "rusty_checklist_server", "version": "0.14.0", "protocol": 1,
  "min_client_protocol": 1, "features": ["copies", "finish", "web_ticket", "own_structure"] }
```

- `protocol` : protocole parlé par le serveur.
- `min_client_protocol` : protocole minimal des programmes acceptés.
- `features` : fonctions ajoutées au fil des versions, en noms courts et stables (jamais renommés).

## 2. Ce qu'envoie le programme

Chaque requête porte l'en-tête `X-Rusty-Protocol: <n>`. Un navigateur ne l'envoie pas : il n'est jamais refusé pour cette raison.

## 3. Réponses standard du serveur

| Situation | Statut | Corps JSON (`ApiError`) | Message du programme |
|---|---|---|---|
| Requête `/api/…` inconnue | 404 | `error: "unknown_api"` + programme, version, protocole | « Le serveur (version) est trop ancien pour cette fonction : mettez le serveur à jour. » |
| En-tête plus ancien que `min_client_protocol` | 426 | `error: "client_too_old"` + mêmes champs | « Ce programme est trop ancien pour le serveur (version) : mettez le programme à jour. » |

Le routeur branche `rusty_server::compat::info_response` sur `/api/info`, `rusty_server::compat::unknown_api` en `fallback` et `rusty_server::compat::guard` en intergiciel.

## 4. Jugement côté programme

- **À la connexion** : `compat::check(info, PROTOCOLE_DU_PROGRAMME, PROTOCOLE_SERVEUR_MINIMAL)`. Un serveur antérieur au standard (pas de `/api/info`) compte comme protocole 0 sans capacités : il n'y a conflit que si le programme a besoin de plus.
- **Avant une fonction récente** : `compat::check_feature(info, "copies")`. Si elle manque, le programme ne l'appelle pas et affiche le message (bouton grisé avec l'explication, ou notification), au lieu d'une erreur obscure.
- **Réponse d'erreur** : `ApiError::parse(corps)` puis `verdict()` : le même message, même si le serveur a changé depuis la connexion.
- Les messages sont dans la section `[kit]` des packs de langue : `compat_server_old`, `compat_client_old`, `compat_server_unknown` (7 langues).

## 5. Faire évoluer une API

1. **Ajouter une fonction** (nouvelle requête, nouveau champ facultatif) : une **capacité** de plus dans `features`. Le protocole ne change pas. Les champs ajoutés sont facultatifs (`#[serde(default)]`) dans les deux sens.
2. **Rompre** (requête existante modifiée ou retirée, champ devenu obligatoire) : `protocol + 1`. Le serveur garde l'ancien comportement tant qu'il peut et ne remonte `min_client_protocol` que lorsqu'il ne sait plus servir les anciens programmes.
3. **Le programme** monte son `PROTOCOLE_SERVEUR_MINIMAL` seulement s'il ne peut plus du tout travailler avec un serveur plus ancien ; sinon, il teste les capacités une à une.
4. Chaque capacité et chaque changement de protocole sont notés dans le CHANGELOG des deux programmes.

## 6. Tests attendus

- Serveur : `/api/info` renvoie programme, version, protocole et capacités ; une requête `/api/…` inconnue renvoie `unknown_api` ; un en-tête trop ancien renvoie 426 `client_too_old` ; un navigateur (sans en-tête) passe.
- Programme : serveur plus récent compatible → aucun message ; capacité absente → message « mettre le serveur à jour » sans appel ; 426 → message « mettre le programme à jour ».
