#!/usr/bin/env bash
# Vérifie qu'aucune donnée personnelle ne part dans une publication.
#
#   privacy_check.sh <binaire>...      binaires : nom du compte, dossier personnel
#   privacy_check.sh --git [plage]     commits : adresses e-mail d'auteur et de
#                                      validation (plage par défaut : non poussés)
#
# Code de sortie non nul au moindre problème : à appeler avant toute publication.
# Les valeurs cherchées viennent de la machine qui exécute le script (rien n'est écrit
# en dur), et ne sont jamais affichées en clair dans le résultat.
set -uo pipefail
fail=0

if [ "${1:-}" = "--git" ]; then
  range="${2:---branches --not --remotes}"
  # Seule l'adresse anonyme GitHub (…@users.noreply.github.com) est acceptée.
  bad=$(git log $range --format='%ae%n%ce' 2>/dev/null | grep -v -c '@users\.noreply\.github\.com$' || true)
  if [ "${bad:-0}" != "0" ]; then
    echo "REFUS : $bad adresse(s) e-mail non anonyme(s) dans les commits ($range)." >&2
    echo "        Réglez git config user.email sur l'adresse noreply du compte GitHub." >&2
    exit 1
  fi
  echo "Commits : aucune adresse personnelle."
  exit 0
fi

# Motifs à ne jamais trouver : nom du compte dans un chemin et dossier personnel.
# Le nom seul n'est pas cherché : un nom court (« add », « max ») apparaît partout
# dans un binaire ; c'est dans un chemin qu'il révèle le compte.
user="${USERNAME:-${USER:-}}"
patterns=()
if [ -n "$user" ]; then
  patterns+=("\\Users\\$user" "/Users/$user" "/home/$user")
fi
[ -n "${HOME:-}" ] && [ "$HOME" != "/" ] && patterns+=("$HOME")
if command -v cygpath >/dev/null 2>&1 && [ -n "${USERPROFILE:-}" ]; then
  patterns+=("$(cygpath -w "$USERPROFILE")" "$(cygpath -m "$USERPROFILE")")
fi

# Dossier personnel de n'importe quel compte (Linux, Windows, macOS). Les profils
# système de Windows (Default, Public, All Users) ne désignent personne : ignorés.
# « /home/ » doit commencer un chemin (début, ou caractère qui n'appartient pas à un nom) :
# des routes web voisines comme « /api/home/api/leave » ne sont pas un dossier personnel.
generic_hits() {
  grep -a -o -E '(^|[^A-Za-z0-9._-])/home/[A-Za-z0-9._-]+|[A-Za-z]:[\\/]Users[\\/][A-Za-z0-9._ -]+' "$1" \
    | grep -v -i -E '[\\/](Default|Public|All Users|Default User)$' \
    | wc -l
}

for f in "$@"; do
  [ -f "$f" ] || { echo "REFUS : fichier absent : $f" >&2; fail=1; continue; }
  file_fail=0
  n=$(generic_hits "$f")
  if [ "${n:-0}" != "0" ]; then
    echo "REFUS : $(basename "$f") contient un dossier personnel ($n occurrence(s))." >&2
    file_fail=1
  fi
  for p in "${patterns[@]}"; do
    # Les noms très courts (2 caractères ou moins) donneraient de faux positifs.
    [ "${#p}" -le 2 ] && continue
    # Recherche exacte, en minuscules et majuscules (grep -i plante sur certains
    # binaires sous Git Bash). Toute erreur de recherche bloque : on ne publie jamais
    # un fichier qu'on n'a pas pu vérifier.
    for variant in "$p" "$(printf '%s' "$p" | tr '[:upper:]' '[:lower:]')" "$(printf '%s' "$p" | tr '[:lower:]' '[:upper:]')"; do
      n=$(grep -a -F -c -- "$variant" "$f"); rc=$?
      if [ $rc -gt 1 ]; then
        echo "REFUS : vérification impossible de $(basename "$f") (erreur $rc)." >&2
        file_fail=1
      elif [ "${n:-0}" != "0" ]; then
        echo "REFUS : $(basename "$f") contient une donnée personnelle (nom de compte ou dossier personnel, $n occurrence(s))." >&2
        file_fail=1
        break
      fi
    done
  done
  if [ $file_fail -eq 0 ]; then echo "$(basename "$f") : aucune donnée personnelle."; else fail=1; fi
done
exit $fail
