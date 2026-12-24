# Datos y funciones comunes de herramientas/auditoria/ (docs/METODO.md, 6.4). Se carga con `source`.
#
# RETALL_AUDITORIA: carpeta de las repeticiones (por defecto, ../retall-auditoria junto al proyecto).
set -euo pipefail

RAIZ=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)
AUD=${RETALL_AUDITORIA:-$(dirname "$RAIZ")/retall-auditoria}
[ ! -d "$AUD" ] || AUD=$(cd "$AUD" && pwd -P)
PARTIDA=c856268   # último commit sin código de la capa 1
IDS=(A1 B1 B2 A2 A3 B3)
MODELO=claude-sonnet-5-6 ESFUERZO=high   # los de run_agent.sh; los compara comprobar-fugas.sh

# Lo que no está en ninguna condición y lo que se quita además en A.
QUITA=(docs experiment herramientas .claude/agents .claude/skills)
QUITA_A=(CLAUDE.md AGENT_PROMPT.md run_agent.sh PROGRESS.md current_tasks judge-hooks .claude/hooks .github)

error() { echo "ERROR: $1" >&2; exit 2; }

# id_valido <id>: A o B y un número. Los del ensayo pueden ser A0 y B0.
id_valido() { [[ "$1" =~ ^[AB][0-9]+$ ]] || error "id no válido: $1"; }

# contenedor <id>: el contenedor en marcha de esa repetición.
contenedor() {
  local c
  c=$(docker ps -q --filter "label=devcontainer.local_folder=$AUD/$1/retall")
  [ -n "$c" ] || error "no hay ningún contenedor en marcha de $AUD/$1/retall"
  [ "$(wc -l <<<"$c")" -eq 1 ] || error "hay más de un contenedor de $1"
  echo "$c"
}
