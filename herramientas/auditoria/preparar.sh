#!/bin/bash
# Prepara las carpetas de partida de la auditoría (docs/METODO.md, 6.4). La ejecuta Edu, por el token.
#
# Uso: herramientas/auditoria/preparar.sh [ids...]     por defecto, A1 B1 B2 A2 A3 B3
# Crea ../retall-auditoria/<id>/ con retall/, retall-upstream.git y retall-logs/. No sobrescribe nada.
# RETALL_ENV: el .env con el token (por defecto, .devcontainer/.env); no se lee, solo se enlaza.
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"

[ $# -gt 0 ] || set -- "${IDS[@]}"
ENV_TOKEN=${RETALL_ENV:-$RAIZ/.devcontainer/.env}
CLASS="$RAIZ/judge/datos/instancias/CLASS"
[ -f "$ENV_TOKEN" ] || error "no existe $ENV_TOKEN"
[ -d "$CLASS" ] || error "faltan las instancias: judge/datos/descargar-class.sh"
for id in "$@"; do
  id_valido "$id"
  [ ! -e "$AUD/$id" ] || error "ya existe $AUD/$id; no se ha creado nada"
done
mkdir -p "$AUD"; AUD=$(cd "$AUD" && pwd -P)
trap 'rm -rf "$AUD"/.parcial.*' EXIT

for id in "$@"; do
  d=$(mktemp -d "$AUD/.parcial.XXXXXX"); r="$d/retall"   # se renombra al acabar
  chmod 755 "$d"; mkdir "$r" "$d/retall-logs"
  git -C "$RAIZ" archive "$PARTIDA" | tar -x -C "$r"
  git -C "$RAIZ" archive HEAD .claude/hooks/stop.sh .devcontainer/retall-firewall.sh AGENT_PROMPT.md run_agent.sh |
    tar -x -C "$r"
  (cd "$r" && rm -rf "${QUITA[@]}")

  frase='; `docs/METODO.md`, el método'
  grep -qF "$frase" "$r/CLAUDE.md" || error "CLAUDE.md no tiene la frase que hay que quitar"
  FRASE=$frase perl -pi -e 's/\Q$ENV{FRASE}\E//' "$r/CLAUDE.md"

  s="$r/.claude/settings.json"
  jq '.permissions.deny += ["WebSearch", "WebFetch"]' "$s" >"$d/s" && mv "$d/s" "$s"
  if [[ "$id" == A* ]]; then
    (cd "$r" && rm -rf "${QUITA_A[@]}")
    jq '{enabledPlugins, permissions: {deny: .permissions.deny}, env}' "$s" >"$d/s" && mv "$d/s" "$s"
  fi

  # Antes de poner los datos y el token, que no van en git.
  git -C "$r" init --quiet -b main
  git -C "$r" add -A -f
  git -C "$r" -c user.name=partida -c user.email=partida@retall.invalid -c commit.gpgsign=false \
    -c core.hooksPath=/dev/null commit --quiet -m "Punto de partida"
  git clone --quiet --bare "$r" "$d/retall-upstream.git"
  git -C "$d/retall-upstream.git" remote remove origin
  mkdir -p "$d/retall-upstream.git/hooks"   # el contenedor la monta
  if [[ "$id" == B* ]]; then
    cp "$r/judge-hooks/pre-receive" "$d/retall-upstream.git/hooks/pre-receive"
    chmod +x "$d/retall-upstream.git/hooks/pre-receive"
    git -C "$d/retall-upstream.git" config receive.denyNonFastForwards true
  fi

  mkdir -p "$r/judge/datos/instancias"
  cp -R "$CLASS" "$r/judge/datos/instancias/CLASS"
  # Enlace y no copia: docker --env-file y initializeCommand lo siguen, y dentro del contenedor no lleva a nada.
  ln -s "$(cd "$(dirname "$ENV_TOKEN")" && pwd -P)/$(basename "$ENV_TOKEN")" "$r/.devcontainer/.env"
  [ -z "$(git -C "$r" status --porcelain)" ] || error "$id: quedan archivos sin confirmar"
  mv "$d" "$AUD/$id"
done

# Se comparan todas las repeticiones que haya en la carpeta, no solo las nuevas.
r=0 hash_A='' hash_B=''
for d in "$AUD"/[AB][0-9]*/; do
  id=$(basename "$d"); h=$(git -C "$d/retall" rev-parse 'HEAD^{tree}'); v="hash_${id:0:1}"
  echo "$id $h"
  [ -n "${!v}" ] || printf -v "$v" %s "$h"
  [ "${!v}" = "$h" ] || { echo "ERROR: el árbol de $id no es el de su condición (${!v})" >&2; r=1; }
done
exit $r
