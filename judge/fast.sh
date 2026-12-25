#!/bin/bash
# Juez rápido (SPEC.md §2.5): muestra fija del agente AGENT_ID (sin AGENT_ID,
# la muestra 0; con una lista separada por comas, la unión), 1 s por
# instancia, semilla fija. Valida con los dos validadores y calcula las
# métricas (gap orientativo). Un caso que supera su límite más el margen se
# repite una sola vez, al final, salvo que les pase a más del 1 % de los casos
# (uno siempre se admite).
#
# Uso: judge/fast.sh [--variantes v1,v2]
# Salida: líneas ERROR (una por fallo), líneas AVISO (una por caso repetido) y
# un resumen de 15 líneas como mucho; el detalle, en judge/logs/rapido-*/.
# Código: 0 si todo es válido; 1 si alguna solución es inválida; 2 si falla el juez.
source "$(dirname "${BASH_SOURCE[0]}")/comun.sh"
preparar
exec "$EJECUTOR" rapido "${COMUNES[@]}" "$@"
