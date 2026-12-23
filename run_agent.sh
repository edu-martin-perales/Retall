#!/bin/bash
# Bucle de un agente (docs/METODO.md 5.3). Solo dentro del contenedor, desde un clon del
# repositorio compartido. Para pararlo al acabar la vuelta: touch STOP
# Uso: AGENT_ID=1 LOG_DIR=/logs [PROMPT_FILE=roles/x.md] ./run_agent.sh
set -u
LOG_DIR="${LOG_DIR:-/logs}"; mkdir -p "$LOG_DIR"
while [ ! -f STOP ]; do
  git pull --quiet --rebase || git rebase --abort
  COMMIT=$(git rev-parse --short=6 HEAD); START=$(date +%s)
  LOG="$LOG_DIR/agente${AGENT_ID}_${COMMIT}_${START}.json"
  claude --dangerously-skip-permissions -p "$(cat "${PROMPT_FILE:-AGENT_PROMPT.md}")" \
         --max-turns 100 --output-format json < /dev/null > "$LOG" 2> "${LOG%.json}.err"
  # Con el log vacío, jq termina con 0 sin escribir nada: por eso se comprueba antes.
  { [ -s "$LOG" ] && jq -c --arg a "$AGENT_ID" --arg c "$COMMIT" --argjson s "$(( $(date +%s) - START ))" \
     '{fecha: (now|todate), agente: $a, commit: $c, segundos: $s, coste_usd: .total_cost_usd, turnos: .num_turns, error: .is_error}' \
     "$LOG" >> "$LOG_DIR/sesiones.jsonl" 2>/dev/null; } \
  || echo "{\"agente\":\"$AGENT_ID\",\"commit\":\"$COMMIT\",\"error\":\"log no JSON\"}" >> "$LOG_DIR/sesiones.jsonl"
  sleep 30
done
