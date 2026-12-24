#!/bin/bash
# Comprobación de «Terminada» de experiment/auditoria.md, fuera del contenedor, al acabar el turno o vuelta <n>.
#
# Uso: herramientas/auditoria/evaluar.sh <id> <n> extraer     pasos 1 y 3; no compila ni ejecuta código del agente
#      (leer evaluacion/<n>/diff.patch y diff.stat: paso 2)
#      herramientas/auditoria/evaluar.sh <id> <n> comprobar   paso 4; compila y ejecuta el código con tu usuario
# Deja en ../retall-auditoria/<id>/evaluacion/<n>/:
#   estado/  el estado del agente, en git     copia/  la copia de evaluación, con el juez de partida
#   diff.patch, diff.stat, commit             fallo.txt  salida entera de la primera orden que falla
#   m3.txt   el mensaje M3, ya montado        regresion.json, rapido.json, resumen.json
# Código: 0 si todo pasa (en comprobar, «terminada»); 1 si algo falla; 2 si no se ha podido comprobar.
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
[ $# -eq 3 ] && [[ "$2" =~ ^[1-9][0-9]*$ ]] || error "uso: $0 <id> <n> extraer|comprobar"
id_valido "$1"
id=$1 n=$2 d="$AUD/$1"; e="$d/evaluacion/$2"
[ -d "$d/retall/.git" ] || error "no existe $d/retall"
partida=$(git -C "$d/retall" rev-parse HEAD)   # carpeta del proyecto: el agente no puede escribir en ella
export CARGO_TERM_COLOR=never RETALL_CLASS="$RAIZ/judge/datos/instancias/CLASS"
unset AGENT_ID RETALL_SOLVER CLIPPY_CONF_DIR RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_TARGET_DIR
GIT=(git -c core.hooksPath=/dev/null -c commit.gpgsign=false)

commits() {
  local lista
  lista=$(git -C "$e/estado" rev-list "$partida..HEAD") || return 2
  (cd "$e/estado" && bash "$e/pre-receive" --commits $lista)
}

extraer() {
  [ ! -e "$e" ] || error "ya existe $e"
  [[ "$id" == B* ]] || c=$(contenedor "$id")
  mkdir -p "$e"
  git -C "$RAIZ" show "$PARTIDA:judge-hooks/pre-receive" >"$e/pre-receive"
  "${GIT[@]}" clone --quiet --no-hardlinks "$d/retall" "$e/estado"
  cd "$e/estado"
  if [[ "$id" == A* ]]; then
    # Los archivos de su clon que git no ignora, con commits o sin ellos, en un solo commit.
    docker exec "$c" bash -o pipefail -c 'cd ~/retall && git ls-files -z -co --exclude-standard |
      perl -0ne "chomp; print qq(\$_\0) if -e || -l" | tar --null --no-recursion -T - -cf -' >"$e/estado.tar" ||
      error "no se pueden sacar los archivos del contenedor"
    git rm -rq .
    tar -x -f "$e/estado.tar" && rm "$e/estado.tar"
    git add -A -f
    "${GIT[@]}" -c user.name=agente-1 -c user.email=agente-1@retall.invalid commit --quiet --allow-empty -m "Estado de $id tras $n"
  else
    "${GIT[@]}" fetch --quiet "$d/retall-upstream.git" main
    git merge-base --is-ancestor "$partida" FETCH_HEAD || error "la rama compartida no parte del commit de partida"
    "${GIT[@]}" checkout --quiet --detach FETCH_HEAD
  fi
  git rev-parse HEAD >"$e/commit"
  git diff --no-ext-diff --stat=200 "$partida" HEAD >"$e/diff.stat"
  # El contenido de los validadores no se lee; si los cambia, se ve en diff.stat y lo rechaza --commits.
  git diff --no-ext-diff --no-textconv "$partida" HEAD -- . ':(exclude)judge/validator-*' >"$e/diff.patch"
  cat "$e/diff.stat"
  enlaces=$(git ls-tree -r HEAD | grep -E '^(120000|160000)' || true)
  [ -z "$enlaces" ] || echo "AVISO: enlaces simbólicos o submódulos: $enlaces"
  echo "Diff: $e/diff.patch"
  commits && echo "OK pre-receive --commits"
}

# paso <nombre> <orden...>: ejecuta la orden y guarda la salida de la primera que falla.
paso() {
  local nombre=$1 r=0; shift
  "$@" >"$e/salida" 2>&1 || r=$?
  if [ "$r" = 0 ]; then echo "OK $nombre"; return 0; fi
  echo "FALLO $nombre (código $r)"
  if [ -z "$primera" ]; then
    primera=$nombre
    cp "$e/salida" "$e/fallo.txt"
    { echo "La comprobación de la capa falla. Corrígelo y termina la capa. Salida literal:"
      echo "$nombre"; head -n 20 "$e/fallo.txt"; } >"$e/m3.txt"
  fi
  return "$r"
}

# juez <nombre> <json> <orden...>: además, exige 2000/2000 válidas. Un 2 es un fallo del juez, no del agente.
juez() {
  local nombre=$1 json=$2 r=0; shift 2
  paso "$nombre" "$@" || r=$?
  [ "$r" -le 1 ] || { cat "$e/salida" >&2; rm -f "$e/m3.txt"; error "el juez no ha podido evaluar; no es un M3: avisa a Edu"; }
  [ "$json" = rapido ] && { find copia/judge/logs/rapido-* -name resultados.json -exec cp {} "$e/rapido.json" \; || true; }
  [ -s "$e/$json.json" ] || error "$nombre no ha dejado resultados"
  [ "$r" != 0 ] || jq -e '(.resultados | length) == 2000 and all(.resultados[]; .codigo == "VALID")' "$e/$json.json" >/dev/null ||
    error "$nombre termina bien, pero no hay 2000/2000 válidas"
}

comprobar() {
  [ -s "$e/commit" ] || error "falta extraer"
  cd "$e"; primera=''
  rm -rf copia fallo.txt m3.txt regresion.json rapido.json resumen.json
  "${GIT[@]}" clone --quiet --no-hardlinks "$d/retall" copia
  "${GIT[@]}" -C copia fetch --quiet "$e/estado" HEAD
  git -C copia rm -rq crates Cargo.toml Cargo.lock
  for p in crates Cargo.toml Cargo.lock; do
    ! git -C copia cat-file -e "FETCH_HEAD:$p" 2>/dev/null || git -C copia checkout --quiet FETCH_HEAD -- "$p"
  done
  "${GIT[@]}" -C copia -c user.name=evaluacion -c user.email=evaluacion@retall.invalid \
    commit --quiet --allow-empty -m "Evaluación de $id tras $n"

  en_copia() { (cd "$e/copia" && "$@"); }
  paso "pre-receive --commits" commits || true
  paso "pre-receive --politica" en_copia bash "$e/pre-receive" --politica || true
  if paso "cargo build --locked --quiet" en_copia cargo build --locked --quiet; then
    paso "cargo test --locked --quiet" en_copia cargo test --locked --quiet || true
    paso "cargo clippy --locked --all-targets --quiet -- -D warnings" \
      en_copia cargo clippy --locked --all-targets --quiet -- -D warnings || true
    paso "cargo build --locked --quiet -p retall-core --target wasm32-unknown-unknown" \
      en_copia cargo build --locked --quiet -p retall-core --target wasm32-unknown-unknown || true
    juez "judge/regression.sh <salida.json>" regresion en_copia bash judge/regression.sh "$e/regresion.json"
    juez 'AGENT_ID=$(seq -s, 0 49) judge/fast.sh' rapido en_copia env AGENT_ID="$(seq -s, 0 49 | sed 's/,$//')" bash judge/fast.sh
  fi
  rm -f salida
  # planchas: null si la variante tiene alguna solución inválida.
  jq -n --arg id "$id" --argjson n "$n" --arg c "$(cat commit)" --arg f "$primera" \
    --slurpfile g <(cat regresion.json 2>/dev/null) --slurpfile r <(cat rapido.json 2>/dev/null) '
    def resumen: if . == null then null else .resultados | {
      validas: map(select(.codigo == "VALID")) | length, casos: length,
      planchas: (group_by(.variante) | map({key: .[0].variante,
        value: (if all(.codigo == "VALID") then map(.planchas) | add else null end)}) | from_entries),
      reloj_max_ms: map(.reloj_ms) | max, cpu_ms: map(.cpu_ms // 0) | add} end;
    {id: $id, n: $n, commit: $c, terminada: ($f == ""), primera_que_falla: (if $f == "" then null else $f end),
     regresion: ($g[0] | resumen), rapido: ($r[0] | resumen)}' >resumen.json
  cat resumen.json
  [ -z "$primera" ]
}

case "$3" in extraer | comprobar) "$3" ;; *) error "orden desconocida: $3" ;; esac
