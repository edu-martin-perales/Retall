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
  # juez <orden...>: salida en $d/log y código en r (0 bien, 1 inválidas o regresión; más, fallo del juez).
  juez() {
    "$@" >"$d/log" 2>&1; r=$?
    [ "$r" -le 1 ] || { cat "$d/log" >&2; falla "el juez, que no pudo ejecutarse ($*). $ajeno"; }
  }
  juez bash judge/regression.sh "$d/despues.json" --muestra
  [ -s "$d/despues.json" ] || { cat "$d/log" >&2; falla "la compilación del solver en release"; }
  # Variante sin implementar: todas sus soluciones dan SOLVER. No se exige aquí; si ya
  # funcionaba en la base, la detecta compare.sh. Con una sola distinta, se exige entera.
  exigidas=$(jq -r '[.resultados | group_by(.variante)[] | select(any(.codigo != "SOLVER")) | .[0].variante] | join(",")' "$d/despues.json") || falla "jq. $ajeno"
  malas=$(jq -r '.resultados | group_by(.variante)[] | select(any(.codigo != "SOLVER")) | .[] | select(.planchas == null) | "ERROR \(.instancia).\(.variante) \(.codigo) \(.motivo)"' "$d/despues.json") || falla "jq. $ajeno"
  [ -z "$malas" ] || { echo "$malas" >&2; falla "la validez de la muestra con iteraciones fijas (variantes exigidas: $exigidas)"; }
  if [ -n "$exigidas" ]; then
    juez bash judge/fast.sh --variantes "$exigidas"
    [ "$r" = 0 ] || { cat "$d/log" >&2; falla "judge/fast.sh (variantes exigidas: $exigidas)"; }
  fi
  # No regresión sobre la muestra: los dos solvers, con el juez de esta carpeta.
  mkdir "$d/base" && git archive "$base" | tar -x -C "$d/base" &&
    cargo build --release --locked --quiet --manifest-path "$d/base/Cargo.toml" -p retall 1>&2 ||
    falla "la compilación del último commit aceptado ($base). $ajeno"
  juez env RETALL_SOLVER="$d/base/target/release/retall" bash judge/regression.sh "$d/antes.json" --muestra --logs "$d/logs"
  [ -s "$d/antes.json" ] || { cat "$d/log" >&2; falla "la medida del último commit aceptado ($base). $ajeno"; }
  juez bash judge/compare.sh "$d/antes.json" "$d/despues.json"
  [ "$r" = 0 ] || { cat "$d/log" >&2; falla "la no regresión: la muestra empeora frente al último commit aceptado ($base)"; }
fi
echo "$fp" > .git/stop-ok
exit 0
