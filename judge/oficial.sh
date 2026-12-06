#!/bin/bash
# Juez oficial (SPEC.md §2.5): 10 s y 1 s por instancia, una semilla aleatoria
# por ejecución (en el informe; --semilla N la reproduce) y el conjunto de
# control (SPEC.md §2.4). Solo en la máquina de referencia (SPEC.md §4.4).
#
# Uso: judge/oficial.sh [--semilla N] [--variantes v1,v2]
# Variables: RETALL_CONTROL_SEMILLA (archivo con la semilla secreta, fuera del
# repositorio) y RETALL_CONTROL_POR_GRUPO (A9). Los logs contienen los pedidos
# de control: van a logs/ junto al archivo de la semilla, nunca a judge/logs/.
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
for v in RETALL_CONTROL_SEMILLA RETALL_CONTROL_POR_GRUPO; do
  if [ -z "${!v:-}" ]; then echo "ERROR JUEZ falta $v"; exit 2; fi
done
if [ ! -f "$RETALL_CONTROL_SEMILLA" ]; then
  echo "ERROR JUEZ no existe la semilla de control $RETALL_CONTROL_SEMILLA"; exit 2
fi
dir_semilla=$(cd "$(dirname "$RETALL_CONTROL_SEMILLA")" && pwd -P)
raiz=$(cd "$RAIZ" && pwd -P)
case "$dir_semilla/" in
  "$raiz"/*) echo "ERROR JUEZ la semilla de control está dentro del repositorio"; exit 2 ;;
esac
if ! cambios=$(git -C "$raiz" status --porcelain) || [ -n "$cambios" ]; then
  echo "ERROR JUEZ hay cambios sin commit (o git falla): el informe no correspondería a su commit"; exit 2
fi
unset RETALL_SOLVER   # el juez oficial evalúa siempre el solver del repositorio
preparar
exec "$EJECUTOR" oficial "${COMUNES[@]}" --logs "$dir_semilla/logs" \
  --control-semilla "$RETALL_CONTROL_SEMILLA" --control-por-grupo "$RETALL_CONTROL_POR_GRUPO" "$@"
