#!/bin/bash
# Cada fallo escribe una línea en stdout y en stderr antes de exit 2: con stdout
# vacío y "No such file" o "can't open" en stderr, Claude Code no bloquea el Stop.
falla() { echo "stop.sh: falla $1" >&2; echo "stop.sh: falla $1 (detalle en stderr)"; exit 2; }
cd "$(git rev-parse --show-toplevel)" || exit 0
[ -f Cargo.toml ] || exit 0
case "$(git config user.name)" in agente-*) [ -z "$(git status --porcelain -- judge judge-hooks)" ] || falla "judge/ o judge-hooks/ con cambios sin commit (congelados)" ;; esac
fp=$( { git rev-parse HEAD 2>/dev/null
        git diff HEAD -- '*.rs' '*Cargo.toml' '*Cargo.lock' '*clippy.toml' '*.cargo/*' rust-toolchain.toml
        git ls-files -o --exclude-standard -z -- '*.rs' '*Cargo.toml' '*Cargo.lock' '*clippy.toml' '*.cargo/*' | xargs -0 cat 2>/dev/null
      } | git hash-object --stdin )
[ "$fp" = "$(cat .git/stop-ok 2>/dev/null)" ] && exit 0
cargo clippy --locked --all-targets --quiet -- -D warnings 1>&2 || falla clippy
cargo test --locked --quiet 1>&2 || falla tests
for m in judge/*/Cargo.toml; do   # crates del juez: workspace propio
  [ -f "$m" ] || continue
  cargo clippy --locked --manifest-path "$m" --all-targets --quiet -- -D warnings 1>&2 || falla "clippy de $m"
  cargo test --locked --manifest-path "$m" --quiet 1>&2 || falla "tests de $m"
done
# Juez del producto (SPEC.md §2.6): solo si los cambios sin commit tocan crates/.
if [ -n "$(git diff HEAD --name-only -- crates/)$(git ls-files -o --exclude-standard -- crates/)" ]; then
  unset RETALL_SOLVER   # el juez usa siempre el solver del repositorio
  bash judge/fast.sh 1>&2 || falla "judge/fast.sh"
  # No regresión sobre la muestra: se añade aquí en el bloque 6.1.
fi
echo "$fp" > .git/stop-ok
exit 0
