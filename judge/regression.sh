#!/bin/bash
# No regresión (SPEC.md §2.5): presupuesto fijo de iteraciones (2000 por
# semilla) y semillas fijas (1, 2 y 3), sobre las 500 instancias × 4 variantes
# (o, con --muestra, sobre la muestra de AGENT_ID). Escribe el resultado por
# instancia en JSON, sumando las semillas.
#
# Uso: judge/regression.sh <salida.json> [--muestra] [--variantes v1,v2]
#        [--iteraciones N] [--semillas a,b,c]
# Código: 0 si todo es válido; 1 si alguna solución es inválida; 2 si falla
# el juez. El JSON se escribe también si hay soluciones inválidas.
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
if [ $# -lt 1 ]; then
  echo "uso: $0 <salida.json> [--muestra] [--variantes v1,v2] [--iteraciones N] [--semillas a,b,c]" >&2
  exit 2
fi
salida=$1
shift
preparar
exec "$EJECUTOR" regresion --salida "$salida" "${COMUNES[@]}" "$@"
