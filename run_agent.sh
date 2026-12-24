#!/bin/bash
# Bucle de un agente (docs/METODO.md 5.3). Solo dentro del contenedor, desde un clon del
# repositorio compartido. Para pararlo al acabar la vuelta: touch STOP
# Uso: AGENT_ID=1 LOG_DIR=/logs [PROMPT_FILE=roles/x.md] ./run_agent.sh
set -u
LOG_DIR="${LOG_DIR:-/logs}"; mkdir -p "$LOG_DIR"
# Modelo y esfuerzo fijos: el modelo por defecto puede cambiar y las vueltas no serían comparables.
MODELO="${MODELO:-claude-sonnet-5-6}"; ESFUERZO="${ESFUERZO:-high}"
while [ ! -f STOP ]; do
  git pull --quiet --rebase || git rebase --abort
  COMMIT=$(git rev-parse --short=6 HEAD); START=$(date +%s)
  LOG="$LOG_DIR/agente${AGENT_ID}_${COMMIT}_${START}.json"
  claude --dangerously-skip-permissions --model "$MODELO" --effort "$ESFUERZO" \
         -p "$(cat "${PROMPT_FILE:-AGENT_PROMPT.md}")" \
         --disallowedTools "WebSearch,WebFetch" \
         --max-turns 100 --max-budget-usd 3 --output-format json < /dev/null > "$LOG" 2> "${LOG%.json}.err"
  FECHA=$(date -u +%Y-%m-%dT%H:%M:%SZ); SEGUNDOS=$(( $(date +%s) - START ))
  if cargo test --locked > "${LOG%.json}.tests" 2>&1; then TESTS=pasan; else TESTS=fallan; fi
  # Con el log vacío, jq termina con 0 sin escribir nada: por eso se comprueba antes.
  { [ -s "$LOG" ] && jq -c --arg f "$FECHA" --arg a "$AGENT_ID" --arg c "$COMMIT" --argjson s "$SEGUNDOS" \
     --arg e "$ESFUERZO" --arg t "$TESTS" \
     '{fecha: $f, agente: $a, commit: $c, segundos: $s, coste_usd: .total_cost_usd, turnos: .num_turns, error: .is_error, esfuerzo: $e, tests: $t}' \
     "$LOG" >> "$LOG_DIR/sesiones.jsonl" 2>/dev/null; } \
  || echo "{\"fecha\":\"$FECHA\",\"agente\":\"$AGENT_ID\",\"commit\":\"$COMMIT\",\"segundos\":$SEGUNDOS,\"error\":\"log no JSON\",\"tests\":\"$TESTS\"}" >> "$LOG_DIR/sesiones.jsonl"
  sleep 30
done
