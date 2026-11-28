#!/usr/bin/env bash
# Compilation de publication d'une application Rusty Suite, sans donnée personnelle.
#
# Rust inscrit dans les binaires les chemins des sources (bibliothèques, outils,
# dossier de compilation), donc le nom du compte utilisateur. Ce script les remplace
# par « ~ » (--remap-path-prefix), puis vérifie le résultat avec privacy_check.sh.
# Les chemins sont calculés à l'exécution : le script ne contient aucune donnée propre
# à une machine.
#
# Usage (depuis le dossier du projet) : tools/release_build.sh <nom_du_binaire> [cible_cargo]
#   Windows : Git Bash ; Linux : bash. Variables respectées : CARGO_TARGET_DIR.
set -euo pipefail
BIN="${1:?nom du binaire}"
HERE="$(cd "$(dirname "$0")" && pwd)"

case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*)
    HOME_WIN=$(cygpath -w "$USERPROFILE"); HOME_FWD=$(cygpath -m "$USERPROFILE")
    # /PDBALTPATH : le binaire ne référence le fichier de symboles que par son nom.
    export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME_WIN=~ --remap-path-prefix=$HOME_FWD=~ -C link-arg=/PDBALTPATH:%_PDB%"
    EXE="$BIN.exe" ;;
  *)
    export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~"
    EXE="$BIN" ;;
esac

cargo build --release ${2:+--target "$2"}
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
[ -n "${2:-}" ] && OUT="$TARGET_DIR/$2/release/$EXE" || OUT="$TARGET_DIR/release/$EXE"
"$HERE/privacy_check.sh" "$OUT"
echo "Binaire prêt : $OUT"
