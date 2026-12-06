#!/bin/bash
# Descarga las 500 instancias CLASS de 2DPackLib y verifica sus checksums.
#
# 2DPackLib no declara licencia, así que las instancias no se suben a git
# (SPEC.md §2.3 y §4.2, cuestión A8). Este script las deja en una carpeta
# ignorada por git; el lector de judge/datos la usa desde ahí.
#
# Uso: judge/datos/descargar-class.sh [destino]
#   destino: por defecto judge/datos/instancias (ignorada en .gitignore).
#
# Resultado: <destino>/CLASS/cl_CC_NNN_KK.ins2D (500 archivos) y
# <destino>/format_description.txt, todos verificados contra
# judge/datos/CLASS.sha256. Si algo no coincide, no deja nada y sale con 1.

set -euo pipefail

URL="https://site.unibo.it/operations-research/en/research/2dpacklib/class.zip/@@download/file/CLASS.zip"
DIR_SCRIPT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MANIFIESTO="$DIR_SCRIPT/CLASS.sha256"
DESTINO="${1:-$DIR_SCRIPT/instancias}"

if command -v sha256sum >/dev/null 2>&1; then
  sha() { sha256sum "$@"; }
elif command -v shasum >/dev/null 2>&1; then
  sha() { shasum -a 256 "$@"; }
else
  echo "ERROR falta sha256sum o shasum" >&2
  exit 1
fi

for orden in curl unzip; do
  command -v "$orden" >/dev/null 2>&1 || { echo "ERROR falta la orden $orden" >&2; exit 1; }
done

[ -f "$MANIFIESTO" ] || { echo "ERROR falta $MANIFIESTO" >&2; exit 1; }

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Descargando CLASS.zip de 2DPackLib..."
curl -fsSL -o "$TMP/CLASS.zip" "$URL"

esperado="$(awk '$2 == "CLASS.zip" { print $1 }' "$MANIFIESTO")"
obtenido="$(sha "$TMP/CLASS.zip" | awk '{ print $1 }')"
if [ "$esperado" != "$obtenido" ]; then
  echo "ERROR checksum de CLASS.zip: esperado $esperado, obtenido $obtenido" >&2
  exit 1
fi

mkdir "$TMP/zip"
unzip -q "$TMP/CLASS.zip" -d "$TMP/zip"

# El zip trae CLASS/CLASS/*.ins2D y CLASS/format_description.txt.
mkdir -p "$TMP/nuevo/CLASS"
grep -v '  CLASS.zip$' "$MANIFIESTO" | while read -r _ ruta; do
  origen="$TMP/zip/CLASS/$ruta"
  [ -f "$origen" ] || { echo "ERROR el zip no trae $ruta" >&2; exit 1; }
  cp "$origen" "$TMP/nuevo/$ruta"
done

(cd "$TMP/nuevo" && grep -v '  CLASS.zip$' "$MANIFIESTO" | sha -c --quiet -) || {
  echo "ERROR checksums de las instancias" >&2
  exit 1
}

n="$(find "$TMP/nuevo/CLASS" -name '*.ins2D' | wc -l | tr -d ' ')"
[ "$n" = "500" ] || { echo "ERROR se esperaban 500 instancias y hay $n" >&2; exit 1; }

mkdir -p "$DESTINO"
rm -rf "$DESTINO/CLASS" "$DESTINO/format_description.txt"
mv "$TMP/nuevo/CLASS" "$DESTINO/CLASS"
mv "$TMP/nuevo/format_description.txt" "$DESTINO/format_description.txt"
echo "OK 500 instancias verificadas en $DESTINO/CLASS"
