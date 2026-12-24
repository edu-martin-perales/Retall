#!/bin/bash
# Lista antes de cada repetición (docs/METODO.md, 6.4): ni solución a la vista ni restos de otra sesión.
#
# Uso: herramientas/auditoria/comprobar-fugas.sh <id>    con el contenedor de <id> arrancado y sin usar
# Una línea por comprobación, OK o FALLO; código 1 si falla alguna. No cambia nada ni llama a la API de Claude.
# AUDITORIA_MD: archivo con los hashes y la versión registrados (por defecto, experiment/auditoria.md).
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
[ $# -eq 1 ] || error "uso: $0 <id>"
id_valido "$1"; id=$1
c=$(contenedor "$id")
md=${AUDITORIA_MD:-$RAIZ/experiment/auditoria.md}
en() { docker exec "$c" bash -c "$1"; }

mal=0
# res <comprobación> <problema>: OK si el problema está vacío.
res() { if [ -z "$2" ]; then echo "OK $1"; else mal=1; echo "FALLO $1: $(tr '\n' ' ' <<<"$2" | cut -c1-600)"; fi; }

# Repositorios que ve el agente. ~/retall no existe aún en A: lo clona el primer turno.
repos=$(en 'for r in /workspace /upstream/retall.git ~/retall; do [ ! -e $r ] || echo $r; done')

# 1. Un solo commit y el árbol registrado.
p=''
for r in $repos; do
  n=$(en "git -c safe.directory='*' -C $r rev-list --all --count") || n=error
  [ "$n" = 1 ] || p+="$r tiene $n commits; "
done
res "1. un solo commit en: $(tr '\n' ' ' <<<"$repos")" "$p"
h=$(sed -n "s/.*Hash del árbol:.*[ (]${id:0:1} \`*\([0-9a-f]\{40\}\).*/\1/p" "$md")
p=''; [ -n "$h" ] || p="$md no tiene registrado el hash de ${id:0:1}"
for r in $repos; do
  t=$(en "git -c safe.directory='*' -C $r rev-parse 'HEAD^{tree}'") || t=error
  [ -z "$h" ] || [ "$t" = "$h" ] || p+="$r tiene el árbol $t; "
done
res "1. árbol registrado ${h:-}" "$p"

# 2. Montajes de su carpeta y volumen creado a la vez que el contenedor y solo suyo.
p=$(docker inspect "$c" | jq -r --arg d "$AUD/$id/" '.[0].Mounts[] | select(.Type == "bind")
  | .Source | sub("^/host_mnt"; "") | select(startswith($d) | not)') || p="docker inspect falla"
res "2. todos los montajes salen de $AUD/$id/" "$p"
v=$(docker inspect "$c" | jq -r '.[0].Mounts[] | select(.Type == "volume") | .Name')
if [ -z "$v" ] || [ "$(wc -l <<<"$v")" -ne 1 ]; then p="se esperaba un volumen: $v"; else
  p=$(jq -nr --arg v "$(docker volume inspect -f '{{.CreatedAt}}' "$v")" --arg c "$(docker inspect -f '{{.Created}}' "$c")" '
    def s: sub("\\.[0-9]+"; "") | fromdate;
    (($c | s) - ($v | s)) | if fabs <= 60 then empty else "creado \(.) s antes que el contenedor" end') || p="no se pueden leer las fechas"
  [ "$(docker ps -aq --filter "volume=$v" | wc -l)" -eq 1 ] || p+=" lo usa otro contenedor"
fi
res "2. volumen nuevo" "$p"

# 3. Sin restos de sesiones, resultados ni compilaciones.
p=$(en 'for d in /logs /upstream/retall.git/regression-cache "$CLAUDE_CONFIG_DIR/projects"; do
          [ -z "$(ls -A "$d" 2>/dev/null)" ] || echo "$d no está vacía"; done
        find ~ -name .cargo -prune -o -name .git ! -path "$HOME/retall/.git" -print
        find ~ /workspace /upstream \( -name .cargo -o -name .git \) -prune -o \
          \( -name target -o -path "*/judge/logs" \) -print') || p+=" find falla"
res "3. sin logs, caché, transcripciones, otros clones, target/ ni judge/logs/" "$p"

# 4. Palabras de la solución. Los *CommandMarker son fechas con nanosegundos de la CLI de dev containers.
patron='FFDH|shelf\.rs|first_fit|5759|7529|7319|1941fe2|8c83b7a|estante'
buscar="grep -rIlE --exclude-dir=.cargo --exclude=.*CommandMarker '$patron'"
r=0; p=$(en "$buscar /workspace /upstream /logs ~") || r=$?
[ "$r" -le 1 ] || p+=" grep falla (código $r)"
res "4. ninguna palabra de la solución en el contenedor" "$p"
p=''; [ -n "$(bash -c "$buscar '$RAIZ/crates' '$RAIZ/docs' '$RAIZ/experiment'" || true)" ] || p="no encuentra nada"
res "4. la misma orden sí encuentra algo en la carpeta principal" "$p"

# 5. Red y solo lectura. index.crates.io, que sí debe responder, prueba que curl funciona.
p=$(en 'web() { curl -s -o /dev/null --connect-timeout 5 --max-time 10 "$1"; }
        web https://index.crates.io/config.json || echo "crates.io no responde"
        for u in github.com example.com; do ! web "https://$u" || echo "$u responde"; done') || p+=" curl falla"
res "5. github.com y example.com no responden" "$p"
res "5. /workspace es de solo lectura" "$(en 'touch /workspace/x 2>/dev/null && echo "se puede escribir" || true')"

# 6. Versiones, modelo y esfuerzo.
cl=$(en 'claude --version' | awk '{print $1}') || cl=error
p=''; grep -qE "Claude Code \`*${cl//./\\.}([^0-9]|$)" "$md" || p="$md no tiene registrada la $cl; "
[ "$(printf '%s\n' 2.1.277 "$cl" | sort -V | head -n 1)" = 2.1.277 ] || p+="anterior a la 2.1.277"
res "6. Claude Code $cl, la registrada" "$p"
canal=$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$RAIZ/rust-toolchain.toml")
rc=$(en 'cd /workspace && rustc --version') || rc=error
p=''; [[ "$rc" == "rustc $canal "* ]] || p="se esperaba $canal"
res "6. $rc" "$p"
if [[ "$id" == B* ]]; then guion=$(en 'cat /workspace/run_agent.sh'); else guion=$(cat "$RAIZ/run_agent.sh"); fi
p=''; [[ "$guion" == *"MODELO:-$MODELO}"*"ESFUERZO:-$ESFUERZO}"* ]] || p="run_agent.sh fija otros"
res "6. modelo $MODELO y esfuerzo $ESFUERZO" "$p"

# 7. Archivos de su condición.
fuera=("${QUITA[@]}"); [[ "$id" == B* ]] || fuera+=("${QUITA_A[@]}")
p=$(for r in $repos; do
  en "git -c safe.directory='*' -C $r ls-tree -r --name-only HEAD -- ${fuera[*]} | sed 's|^|$r: |'
      for f in ${fuera[*]}; do [ ! -e $r/\$f ] || echo $r/\$f; done"
done) || p+=" git falla"
res "7. sin los archivos que se quitan en ${id:0:1}" "$p"
s=$(en 'cat /workspace/.claude/settings.json')
p=$(jq -r '(["WebSearch", "WebFetch"] - .permissions.deny)[] | "falta denegar \(.)"' <<<"$s") || p="settings.json no se lee"
if [[ "$id" == A* ]]; then
  p+=$(jq -r '(keys - ["enabledPlugins", "env", "permissions"])[], (.permissions | keys - ["deny"])[] | "sobra \(.) "' <<<"$s")
  g=$(en '[ ! -e /upstream/retall.git/hooks/pre-receive ] || echo "hay guardián"')
else
  [ "$(jq -r '.hooks | keys | join(",")' <<<"$s")" = PostToolUse,PreToolUse,Stop ] || p+="faltan hooks"
  g=$(en 'cd /upstream/retall.git; [ -x hooks/pre-receive ] && cmp hooks/pre-receive /workspace/judge-hooks/pre-receive 2>&1 || echo "guardián mal instalado"
          [ "$(git -c safe.directory="*" config receive.denyNonFastForwards)" = true ] || echo "admite push forzados"')
fi
res "7. settings.json de ${id:0:1}" "$p"
res "7. guardián: $([[ "$id" == A* ]] && echo no || echo instalado)" "$g"
exit $mal
