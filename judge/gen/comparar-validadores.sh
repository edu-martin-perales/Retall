#!/bin/bash
# Compara los validadores A y B sobre casos generados (docs/METODO.md, bloque 3.5).
#
# Uso: judge/gen/comparar-validadores.sh <casos> <semilla>
#
# Genera los casos en judge/gen/target/casos/<semilla>/, compila los dos
# validadores y el generador en release, ejecuta cada validador con --lista y
# compara por caso el veredicto y el código (F, R1…), no el motivo.
# Imprime cuántos casos hay de cada código y una línea DESACUERDO por caso en
# que difieren. Además, una línea AVISO por caso en que los dos coinciden pero
# no con lo que el generador pretendía provocar (informativo).
# Sale con 0 si no hay desacuerdos y aparecen F y R1–R21; si no, con 1.
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "uso: $0 <casos> <semilla>" >&2
  exit 2
fi
casos=$1
semilla=$2

gen_dir=$(cd "$(dirname "$0")" && pwd)
judge=$(dirname "$gen_dir")

for c in validator-a validator-b gen; do
  cargo build --release --locked --quiet --manifest-path "$judge/$c/Cargo.toml"
done
A="$judge/validator-a/target/release/validator-a"
B="$judge/validator-b/target/release/validator-b"

out="$gen_dir/target/casos/$semilla"
rm -rf "$out"
"$gen_dir/target/release/gen" "$casos" "$semilla" "$out"

cd "$out"
set +e
"$A" --lista lista.tsv > a.txt 2> a.err; ca=$?
"$B" --lista lista.tsv > b.txt 2> b.err; cb=$?
set -e
if [ "$ca" -gt 1 ]; then echo "FALLO: el validador A terminó con código $ca (ver $out/a.err)" >&2; exit 1; fi
if [ "$cb" -gt 1 ]; then echo "FALLO: el validador B terminó con código $cb (ver $out/b.err)" >&2; exit 1; fi

awk -F'\t' -v casos="$casos" -v semilla="$semilla" -v out="$out" '
  # Veredicto de una línea de validador: VALID o el código del ERROR.
  function veredicto(linea,   c) {
    split(linea, c, " ")
    return c[1] == "VALID" ? "VALID" : c[3]
  }
  FILENAME == "esperado.tsv" { esp[$1] = $2; orden[++n] = $1; next }
  FILENAME == "a.txt" && !/^RESUMEN / { split($0, c, " "); a[c[2]] = veredicto($0); next }
  FILENAME == "b.txt" && !/^RESUMEN / { split($0, c, " "); b[c[2]] = veredicto($0); next }
  END {
    print "CASOS " n " semilla " semilla " (en " out ")"
    des = 0; avi = 0
    for (i = 1; i <= n; i++) {
      k = orden[i]
      va = (k in a) ? a[k] : "SIN-LINEA"
      vb = (k in b) ? b[k] : "SIN-LINEA"
      cuenta_a[va]++; cuenta_b[vb]++
      if (va != vb) { print "DESACUERDO " k " A=" va " B=" vb; des++ }
      else if (va != esp[k]) { print "AVISO " k " esperado=" esp[k] " ambos=" va; avi++ }
    }
    printf "%-10s %8s %8s\n", "CODIGO", "A", "B"
    lista = "VALID F R1 R2 R3 R4 R5 R6 R7 R8 R9 R10 R11 R12 R13 R14 R15 R16 R17 R18 R19 R20 R21 R22 SIN-LINEA"
    m = split(lista, cod, " ")
    for (i = 1; i <= m; i++) {
      if (cuenta_a[cod[i]] + cuenta_b[cod[i]] > 0)
        printf "%-10s %8d %8d\n", cod[i], cuenta_a[cod[i]], cuenta_b[cod[i]]
      visto[cod[i]] = 1
    }
    for (cc in cuenta_a) if (!(cc in visto)) printf "%-10s %8d %8d\n", cc, cuenta_a[cc], cuenta_b[cc]
    faltan = ""
    m = split("F R1 R2 R3 R4 R5 R6 R7 R8 R9 R10 R11 R12 R13 R14 R15 R16 R17 R18 R19 R20 R21", cod, " ")
    for (i = 1; i <= m; i++) if (!cuenta_a[cod[i]] || !cuenta_b[cod[i]]) faltan = faltan " " cod[i]
    print "RESUMEN desacuerdos=" des " avisos=" avi " faltan=" (faltan == "" ? "ninguno" : substr(faltan, 2))
    exit (des > 0 || faltan != "") ? 1 : 0
  }
' esperado.tsv a.txt b.txt
