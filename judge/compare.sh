#!/bin/bash
# Compara dos salidas de regression.sh (SPEC.md §2.4, nivel 4).
#
# Uso: judge/compare.sh <antes.json> <despues.json>
# Una línea ERROR por par (instancia, variante) de antes que falta después, y
# por cada par válido antes que es inválido después o usa más planchas. Un par
# inválido antes y después no es una regresión y se cuenta aparte (invalidas=).
# Código: 0 si no hay ninguna regresión; 1 si hay alguna; 2 si no son
# comparables.
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
if [ $# -ne 2 ]; then
  echo "uso: $0 <antes.json> <despues.json>" >&2
  exit 2
fi
mkdir -p "$JUDGE/logs"
: >"$LOG_COMPILACION"
compilar ejecutor
exec "$EJECUTOR" comparar "$1" "$2"
