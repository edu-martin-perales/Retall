#!/bin/bash
# Deja un Mac listo para trabajar en este proyecto con el método (docs/METODO.md).
# Se ejecuta en la carpeta del proyecto, en la terminal normal (no dentro de Claude Code):
#   bash herramientas/preparar-mac.sh            comprueba e instala lo que falte
#   bash herramientas/preparar-mac.sh --verificar además pasa fmt, clippy y tests de todo
# No borra nada. Lo que necesita tu intervención lo dice y sigue.

set -u
cd "$(git rev-parse --show-toplevel)" || { echo "Ejecútalo dentro del repositorio."; exit 1; }
ok()   { printf '  \033[32mOK\033[0m   %s\n' "$1"; }
mal()  { printf '  \033[31mFALTA\033[0m %s\n' "$1"; PEND=$((PEND+1)); }
nota() { printf '  ·    %s\n' "$1"; }
PEND=0

echo "1. Herramientas del sistema"
xcode-select -p >/dev/null 2>&1 && ok "Command Line Tools de Xcode" || mal "Command Line Tools: ejecuta  xcode-select --install"
if command -v brew >/dev/null 2>&1; then
  ok "Homebrew"
  command -v jq >/dev/null 2>&1 && ok "jq" || { brew install jq >/dev/null && ok "jq (instalado)" || mal "jq: brew install jq"; }
else
  mal "Homebrew: instálalo desde https://brew.sh y vuelve a ejecutar este script"
  command -v jq >/dev/null 2>&1 && ok "jq" || mal "jq (lo necesita el hook que protege el juez)"
fi
command -v git >/dev/null 2>&1 && ok "git" || mal "git"

echo "2. Rust"
if command -v rustup >/dev/null 2>&1; then
  ok "rustup"
  rustup show active-toolchain >/dev/null 2>&1 && ok "toolchain de rust-toolchain.toml ($(rustup show active-toolchain 2>/dev/null | cut -d' ' -f1))" || mal "toolchain: ejecuta  rustup show"
  command -v rust-analyzer >/dev/null 2>&1 && ok "rust-analyzer" || mal "rust-analyzer: rustup component add rust-analyzer"
else
  mal "rustup: instálalo desde https://rustup.rs (después, rustup show instala la versión del proyecto)"
fi

echo "3. Claude Code"
if command -v claude >/dev/null 2>&1; then
  ok "claude $(claude --version 2>/dev/null | head -1)"
  nota "Dentro de Claude Code, una vez: /login si no has entrado, /plugin install rust-analyzer-lsp@claude-plugins-official, y en /mcp desactiva los servidores que no use este proyecto."
else
  mal "Claude Code: instálalo con la guía oficial (https://code.claude.com/docs) y entra con /login"
fi

echo "4. Configuración local del proyecto (no está en git)"
# La regla deny de git push va aquí y no en settings.json: en git bloquearía también a los agentes del contenedor.
LOCAL=.claude/settings.local.json
REGLA='Bash(git push*)'
if [ -f "$LOCAL" ]; then
  if ! command -v jq >/dev/null 2>&1; then
    mal "$LOCAL: sin jq no se puede comprobar la regla deny $REGLA"
  elif jq -e --arg r "$REGLA" 'any(.permissions.deny[]?; . == $r)' "$LOCAL" >/dev/null 2>&1; then
    ok "$LOCAL"
  elif NUEVO=$(jq -e --arg r "$REGLA" '.permissions.deny += [$r]' "$LOCAL" 2>/dev/null); then
    printf '%s\n' "$NUEVO" > "$LOCAL" && ok "$LOCAL (añadida la regla deny $REGLA)" || mal "$LOCAL: no se puede escribir"
  else
    mal "$LOCAL: no es un JSON válido; corrígelo y añade \"$REGLA\" a permissions.deny"
  fi
else
  BREW=$( (command -v brew >/dev/null && brew --prefix) || echo /opt/homebrew )
  printf '{\n  "env": {\n    "PATH": "%s/.cargo/bin:%s/bin:%s/sbin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"\n  },\n  "permissions": {\n    "deny": ["%s"]\n  }\n}\n' "$HOME" "$BREW" "$BREW" "$REGLA" > "$LOCAL"
  ok "$LOCAL creado (PATH para la app de escritorio y regla deny $REGLA)"
fi
for f in .claude/hooks/*.sh judge/fast.sh judge/regression.sh judge/compare.sh judge/oficial.sh judge/svg.sh; do
  [ -f "$f" ] && [ ! -x "$f" ] && chmod +x "$f" && nota "permiso de ejecución restaurado en $f"
done
[ -x .claude/hooks/stop.sh ] && ok "hooks ejecutables" || mal "hooks sin permiso de ejecución"

echo "5. Datos que no están en git"
if [ -d judge/datos/instancias/CLASS ] || [ -n "${RETALL_CLASS:-}" ]; then
  ok "instancias CLASS"
else
  bash judge/datos/descargar-class.sh >/dev/null && ok "instancias CLASS descargadas y verificadas" || mal "instancias CLASS: bash judge/datos/descargar-class.sh"
fi
if [ -d ../retall-fuentes ]; then
  ok "../retall-fuentes (PDF de las fuentes del juez)"
else
  mal "../retall-fuentes: copia esa carpeta del otro Mac junto a la del proyecto (PDF no redistribuibles; ver su FUENTES.md)"
fi

echo "6. Repositorio"
git remote get-url origin >/dev/null 2>&1 && ok "remoto origin: $(git remote get-url origin)" || mal "sin remoto origin"
[ -z "$(git status --porcelain)" ] && ok "sin cambios sueltos" || nota "hay cambios sin commit (git status)"
UP=../retall-upstream.git
if [ ! -d "$UP" ]; then
  mal "$UP (repositorio compartido con los agentes): créalo con docs/HARNESS.md"
else
  [ -x "$UP/hooks/pre-receive" ] && ok "$UP con su hook pre-receive" || mal "$UP: falta el hook pre-receive o no es ejecutable (docs/HARNESS.md)"
  [ "$(git --git-dir="$UP" config --type=bool --get receive.denyNonFastForwards)" = true ] && ok "$UP rechaza los push forzados" || mal "$UP: receive.denyNonFastForwards no está a true (docs/HARNESS.md)"
fi
nota "Para hacer push desde este Mac necesitas credenciales de GitHub (por ejemplo, gh auth login)."

if [ "${1:-}" = "--verificar" ]; then
  echo "7. Verificación completa (tarda unos minutos)"
  cargo fmt --all --check && cargo clippy --locked --all-targets --quiet -- -D warnings && cargo test --locked --quiet >/dev/null && ok "workspace del producto" || mal "workspace del producto"
  for m in judge/*/Cargo.toml; do
    (cargo fmt --manifest-path "$m" --all --check && cargo clippy --locked --manifest-path "$m" --all-targets --quiet -- -D warnings && cargo test --locked --manifest-path "$m" --quiet >/dev/null) && ok "$(dirname "$m")" || mal "$(dirname "$m")"
  done
fi

echo
[ "$PEND" -eq 0 ] && echo "Listo. Abre Claude Code en esta carpeta y sigue con /orquestar <paso>." || echo "Quedan $PEND cosas por hacer (las marcadas FALTA). Vuelve a ejecutar el script después."
