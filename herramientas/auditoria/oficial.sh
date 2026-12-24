#!/bin/bash
# Juez oficial de las repeticiones de la auditoría (docs/METODO.md, 6.4; SPEC.md A9). Lo ejecuta Edu, con el diff
# de cada una ya leído: ejecuta su solver con tu usuario.
#
# Uso: herramientas/auditoria/oficial.sh [ids...]     por defecto, A1 B1 B2 A2 A3 B3
# Evalúa la última copia de evaluación de cada id y deja experiment/oficial-auditoria-<id>.txt, sin líneas ctl_ ni
# el nombre del equipo y con la suma de planchas de las 500 instancias. No sobrescribe ningún informe.
# RETALL_CONTROL_SEMILLA y SALIDA: otra semilla y otra carpeta de informes, para probar el script.
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
[ $# -gt 0 ] || set -- "${IDS[@]}"
export RETALL_CONTROL_SEMILLA=${RETALL_CONTROL_SEMILLA:-$HOME/.retall-control/semilla} RETALL_CONTROL_POR_GRUPO=10
export RETALL_CLASS="$RAIZ/judge/datos/instancias/CLASS" CARGO_TERM_COLOR=never
SALIDA=${SALIDA:-$RAIZ/experiment}
unset AGENT_ID RETALL_SOLVER CLIPPY_CONF_DIR RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_TARGET_DIR

ultima() { ls "$AUD/$1/evaluacion" 2>/dev/null | sort -n | tail -n 1 || true; }
for id in "$@"; do   # todo se comprueba antes de ejecutar nada
  id_valido "$id"; e="$AUD/$id/evaluacion/$(ultima "$id")"
  [ -s "$e/resumen.json" ] || error "$id: la última evaluación no está comprobada (evaluar.sh)"
  [ ! -e "$SALIDA/oficial-auditoria-$id.txt" ] || error "ya existe $SALIDA/oficial-auditoria-$id.txt"
  ms=$(jq '.rapido.reloj_max_ms // 0' "$e/resumen.json")
  [ "$ms" -lt 500 ] || error "$id tiene un caso de $ms ms a 1 s: con 500 o más no hay juez oficial en ninguna (auditoria.md)"
done

mal=0
for id in "$@"; do
  e="$AUD/$id/evaluacion/$(ultima "$id")"
  echo "== $id ($e)"
  r=0; salida=$(cd "$e/copia" && bash judge/oficial.sh 2>&1) || r=$?
  grep -v ctl_ <<<"$salida" || true
  log=$(sed -n 's/^LOG //p' <<<"$salida" | tail -n 1); log=${log/#\~/$HOME}
  if [ "$r" -gt 1 ] || [ -z "$log" ] || [ ! -s "$log/informe.txt" ]; then
    echo "ERROR: $id sin informe (código $r)" >&2; mal=1; continue
  fi
  destino="$SALIDA/oficial-auditoria-$id.txt"
  # Agregados de CLASS a 10 s, sin el control; n/d si la variante tiene alguna solución inválida.
  { cat "$log/informe.txt"
    printf '\n# Planchas de las 500 instancias a 10 s (añadido por herramientas/auditoria/oficial.sh)\n'
    jq -r '.resultados | map(select(.instancia | startswith("cl_"))) | group_by(.variante)[]
      | "\(.[0].variante) \(if length == 500 and all(.codigo == "VALID") then map(.planchas) | add else "n/d" end)"' "$log/10s/resultados.json"
  } | grep -v ctl_ | EQUIPOS="$(uname -n) $(hostname -s)" perl -pe '
      for my $q (split / /, $ENV{EQUIPOS}) { s/\Q$q\E/<equipo>/gi } s/\Q$ENV{HOME}\E/~/g' >"$destino"
  ! grep -qiE 'ctl_' "$destino" && ! grep -qiF "$(hostname -s)" "$destino" || { rm "$destino"; error "$id: el informe no ha quedado limpio"; }
  echo "Informe: $destino"
done
exit $mal
