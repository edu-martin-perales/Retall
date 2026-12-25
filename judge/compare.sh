#!/bin/bash
# Compara dos salidas de regression.sh (SPEC.md §2.4, nivel 4, y A4a).
#
# Uso: judge/compare.sh [--sin-tope-cpu] [--a-igual-cpu] <antes.json> <despues.json>
#   --sin-tope-cpu  no comprueba el tope de CPU por variante.
#   --a-igual-cpu   admite un presupuesto de iteraciones distinto en cada uno.
# Una línea ERROR por par (instancia, variante) de antes que falta después, por
# par válido antes que es inválido después y por variante cuya suma de planchas
# sube; un par suelto que empeora no es una regresión (empeoran=). Un par
# inválido antes y después tampoco, y se cuenta aparte (invalidas=).
# Una línea ERROR CPU por variante que gasta después más de 120000 ms, solo
# sobre las 500 instancias.
# Código: 0 si no hay ninguna regresión ni se pasa del tope; 1 si la hay o se
# pasa; 2 si no son comparables o hay un error de uso.
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
mkdir -p "$JUDGE/logs"
: >"$LOG_COMPILACION"
compilar ejecutor
exec "$EJECUTOR" comparar "$@"
