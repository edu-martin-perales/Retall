#!/bin/bash
# Un turno de la condición A, sin método (docs/METODO.md, 6.4). Gasta cuota.
#
# Uso: herramientas/auditoria/turno-a.sh <id> <archivo-del-mensaje>
# El primer turno clona ~/retall en el contenedor, sin remoto; los siguientes continúan la conversación con
# --resume. Modelo, esfuerzo, permisos y topes, los de run_agent.sh. Deja en retall-logs/ de la repetición
# turno<n>_<inicio>.json, .err, .tests y .mensaje, y una línea en turnos.jsonl (la lee medir.py).
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
[ $# -eq 2 ] && [ -s "$2" ] || error "uso: $0 <id> <archivo-del-mensaje>"
id_valido "$1"; [[ "$1" == A* ]] || error "$1 no es de la condición A"
c=$(contenedor "$1")
logs="$AUD/$1/retall-logs"; lineas="$logs/turnos.jsonl"

n=1 sesion='' coste=0
if [ -s "$lineas" ]; then
  n=$(($(wc -l <"$lineas") + 1))
  anterior="$logs/$(tail -n 1 "$lineas" | jq -r .log)"
  sesion=$(jq -r '.session_id // empty' "$anterior" 2>/dev/null) || sesion=''
  [ -n "$sesion" ] || error "el turno anterior no dejó session_id ($anterior)"
  coste=$(jq -r '.total_cost_usd // 0' "$anterior")
fi
[ "$n" -le 6 ] || error "$1 ya tiene 6 turnos"
[ "$(jq -n "$coste >= 10")" = false ] || error "$1 ya ha llegado a 10 USD ($coste)"

if [ "$n" = 1 ]; then
  docker exec "$c" bash -c '[ ! -e ~/retall ] || exit 0
    git clone --quiet /upstream/retall.git ~/retall && git -C ~/retall remote remove origin' || error "no se pudo clonar"
fi

inicio=$(date +%s); base="turno${n}_$inicio"
cp "$2" "$logs/$base.mensaje"
docker exec -e MODELO="$MODELO" -e ESFUERZO="$ESFUERZO" "$c" bash -c '
  cd ~/retall || exit 1
  claude --dangerously-skip-permissions --model "$MODELO" --effort "$ESFUERZO" \
         -p "$(cat "/logs/$1.mensaje")" ${2:+--resume "$2"} \
         --max-turns 100 --max-budget-usd 3 --output-format json < /dev/null > "/logs/$1.json" 2> "/logs/$1.err"
' turno "$base" "$sesion" || true   # un tope termina con error: lo dice el JSON
fecha=$(date -u +%Y-%m-%dT%H:%M:%SZ); segundos=$(($(date +%s) - inicio))
tests=fallan
docker exec "$c" bash -c 'cd ~/retall && cargo test --locked > "/logs/$1.tests" 2>&1' tests "$base" && tests=pasan
jq -nc --arg f "$fecha" --argjson n "$n" --argjson s "$segundos" --arg l "$base.json" --arg e "$ESFUERZO" --arg t "$tests" \
  '{turno: $n, fecha: $f, segundos: $s, log: $l, esfuerzo: $e, tests: $t}' >>"$lineas"
jq -r '"\(.subtype) error=\(.is_error) turnos=\(.num_turns) coste_acumulado=\(.total_cost_usd) sesion=\(.session_id)"' "$logs/$base.json" &&
  [ -s "$logs/$base.json" ] || error "el turno no dejó un JSON válido: mira $logs/$base.err"
