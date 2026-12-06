# Funciones comunes de los scripts del juez (fast.sh, regression.sh,
# compare.sh, svg.sh). Se carga con `source`; no se ejecuta sola.
#
# Variables de entorno:
#   RETALL_SOLVER  ejecutable del solver; si no está, se compila el binario
#                  `retall` del workspace (cargo build --release --locked).
#   RETALL_CLASS   carpeta de las instancias CLASS (por defecto
#                  judge/datos/instancias/CLASS).

set -euo pipefail

JUDGE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
RAIZ=$(dirname "$JUDGE")
EJECUTOR="$JUDGE/ejecutor/target/release/ejecutor"
LOG_COMPILACION="$JUDGE/logs/compilacion.log"

# compilar <crate de judge>...: compila en release, con la salida en el log.
compilar() {
  mkdir -p "$JUDGE/logs"
  for c in "$@"; do
    if ! cargo build --release --locked --quiet --manifest-path "$JUDGE/$c/Cargo.toml" >>"$LOG_COMPILACION" 2>&1; then
      echo "ERROR JUEZ no compila judge/$c (detalle en $LOG_COMPILACION)"
      exit 2
    fi
  done
}

# preparar: compila validadores, ejecutor y solver, y deja en COMUNES los
# argumentos comunes del ejecutor.
preparar() {
  mkdir -p "$JUDGE/logs"
  : >"$LOG_COMPILACION"
  compilar validator-a validator-b ejecutor
  local solver
  if [ -n "${RETALL_SOLVER:-}" ]; then
    solver=$RETALL_SOLVER
  else
    if ! cargo build --release --locked --quiet --manifest-path "$RAIZ/Cargo.toml" -p retall >>"$LOG_COMPILACION" 2>&1; then
      echo "ERROR SOLVER no compila (detalle en $LOG_COMPILACION)"
      exit 1
    fi
    solver="$RAIZ/target/release/retall"
  fi
  COMUNES=(
    --solver "$solver"
    --validador-a "$JUDGE/validator-a/target/release/validator-a"
    --validador-b "$JUDGE/validator-b/target/release/validator-b"
    --instancias "${RETALL_CLASS:-$JUDGE/datos/instancias/CLASS}"
    --manifiesto "$JUDGE/datos/CLASS.sha256"
    --logs "$JUDGE/logs"
  )
}
