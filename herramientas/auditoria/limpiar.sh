#!/bin/bash
# Limpieza al acabar la auditoría (docs/METODO.md, 6.4): contenedores, volúmenes y token de sus repeticiones.
#
# Uso: herramientas/auditoria/limpiar.sh
# Solo los contenedores creados desde ../retall-auditoria/ y sus volúmenes. Pide confirmación. No toca los logs, las
# evaluaciones ni los clones de esa carpeta; los clones y las transcripciones que solo están dentro de un
# contenedor se pierden: antes, medir.py de cada id (copia las transcripciones).
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
[ -d "$AUD" ] || error "no existe $AUD"

contenedores=() volumenes=() tokens=()
while IFS=$'\t' read -r c carpeta; do
  [[ "$carpeta" == "$AUD"/[AB][0-9]*/retall ]] || continue
  contenedores+=("$c")
  echo "Contenedor $c de $carpeta"
  [ -d "${carpeta%/retall}/transcripciones" ] || echo "  AVISO: sus transcripciones no están copiadas (medir.py)"
  while read -r v; do
    [[ "$v" == retall-claude-config-* ]] || continue
    volumenes+=("$v"); echo "Volumen $v"
  done < <(docker inspect -f '{{range .Mounts}}{{if eq .Type "volume"}}{{println .Name}}{{end}}{{end}}' "$c")
done < <(docker ps -a --format '{{.ID}}\t{{.Label "devcontainer.local_folder"}}')
for t in "$AUD"/[AB][0-9]*/retall/.devcontainer/.env; do
  [ -e "$t" ] || [ -L "$t" ] || continue
  tokens+=("$t"); echo "Token $t"
done
[ $((${#contenedores[@]} + ${#tokens[@]})) -gt 0 ] || { echo "No hay nada que borrar."; exit 0; }

read -r -p "¿Borrar todo lo anterior? Escribe «si»: " respuesta || true
[ "${respuesta:-}" = si ] || { echo "No se ha borrado nada."; exit 1; }
[ ${#contenedores[@]} -eq 0 ] || docker rm -f "${contenedores[@]}"
[ ${#volumenes[@]} -eq 0 ] || docker volume rm "${volumenes[@]}"
[ ${#tokens[@]} -eq 0 ] || rm -f "${tokens[@]}"   # si es un enlace, borra el enlace, no tu .env
