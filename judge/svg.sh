#!/bin/bash
# Dibuja en SVG cualquier solución, válida o no: un dibujo por plancha.
#
# Uso: judge/svg.sh <pedido.json> <solucion.json> [<salida.svg>]
# Sin <salida.svg>, escribe el SVG por la salida estándar.
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
if [ $# -lt 2 ] || [ $# -gt 3 ]; then
  echo "uso: $0 <pedido.json> <solucion.json> [<salida.svg>]" >&2
  exit 2
fi
mkdir -p "$JUDGE/logs"
compilar ejecutor
exec "$EJECUTOR" svg "$@"
