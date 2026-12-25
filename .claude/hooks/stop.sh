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
# Juez del producto (SPEC.md §2.6): solo si el solver cambia, con commit o sin él, frente
# al último commit aceptado (el de origin/main del que parte HEAD).
base=$(git merge-base HEAD origin/main 2>/dev/null) || falla "la búsqueda del último commit aceptado: no hay origin/main. No es un fallo de tu cambio: ejecuta git fetch origin"
rutas=(crates/ Cargo.toml Cargo.lock)
if [ -n "$(git diff "$base" --name-only -- "${rutas[@]}")$(git ls-files -o --exclude-standard -- "${rutas[@]}")" ]; then
  unset RETALL_SOLVER CARGO_TARGET_DIR   # el juez usa siempre el solver del repositorio
  ajeno="No parece un fallo de tu cambio: no toques judge/. Si se repite, anótalo en PROGRESS.md, en 'Para el humano', y termina"
  d=$(mktemp -d) || falla "mktemp. $ajeno"
  trap 'rm -rf "$d"' EXIT
  # juez <orden...>: salida en $d/log y código en r (0 bien, 1 inválidas; más, fallo del juez).
  juez() {
    "$@" >"$d/log" 2>&1; r=$?
    [ "$r" -le 1 ] || { cat "$d/log" >&2; falla "el juez, que no pudo ejecutarse ($*). $ajeno"; }
  }
  # Solo validez, en las 4 variantes: con 40 pares, el azar de la búsqueda pesa más que un
  # cambio real de calidad. La no regresión la comprueba el pre-receive (SPEC.md §2.6).
  juez bash judge/regression.sh "$d/muestra.json" --muestra
  [ "$r" = 0 ] || { cat "$d/log" >&2; falla "la validez de la muestra con iteraciones fijas (o la compilación del solver en release)"; }
  juez bash judge/fast.sh
  [ "$r" = 0 ] || { cat "$d/log" >&2; falla "judge/fast.sh"; }
fi
echo "$fp" > .git/stop-ok
exit 0
