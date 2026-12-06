# Ejecutor del juez: uso, contrato con el solver y decisiones

Crate independiente (su propio `[workspace]`), bloque 3.8 de `docs/METODO.md`. Dependencias: `serde_json` y `judge/datos` (lector de CLASS, referencias y generadores).

## Órdenes

| Orden | Qué hace |
| --- | --- |
| `judge/fast.sh [--variantes v1,v2]` | Modo rápido sobre la muestra de `AGENT_ID`. |
| `judge/regression.sh <salida.json> [--muestra] [--variantes ...]` | No regresión; escribe el resultado por instancia en JSON. |
| `judge/compare.sh <antes.json> <despues.json>` | Compara dos salidas de `regression.sh`. |
| `judge/svg.sh <pedido.json> <solucion.json> [<salida.svg>]` | Dibuja cualquier solución, válida o no. |
| `judge/oficial.sh [--semilla N] [--variantes ...]` | Juez oficial. Lee `RETALL_CONTROL_SEMILLA` y `RETALL_CONTROL_POR_GRUPO`; no arranca sin ellas, con la semilla dentro del repositorio ni con cambios sin commit. Escribe los logs en `logs/` junto al archivo de la semilla. |

Los scripts compilan en release, con `--locked`, los validadores, el ejecutor y el solver (`cargo build -p retall`), con la salida de compilación en `judge/logs/compilacion.log`. Variables: `RETALL_SOLVER` (otro ejecutable de solver; por ejemplo, `judge/ejecutor/target/release/trivial`), `RETALL_CLASS` (carpeta de las instancias) y `AGENT_ID`.

Argumentos comunes del ejecutor: `--solver`, `--validador-a`, `--validador-b`, `--instancias`, `--manifiesto`, `--logs`, `--variantes` (`libre-fija,libre-90,g2-fija,g2-90`).

## Contrato con el solver

```text
<solver> --pedido <pedido.json> --solucion <solucion.json> --semilla <u64> --limite-ms <ms>
<solver> --pedido <pedido.json> --solucion <solucion.json> --semilla <u64> --iteraciones <n>
```

- `--limite-ms` en los modos oficial y rápido; `--iteraciones` en la no regresión. Siempre una sola de las dos.
- El solver escribe la solución (FORMATO.md §3) en la ruta de `--solucion` y termina con código 0. Usa un solo hilo.
- Su salida estándar y de errores se guardan en `judge/logs/<ejecución>/<límite>/solver/<caso>.log`.
- Cuenta como solución inválida (código `SOLVER`, SPEC.md §2.4): terminar con otro código o por una señal, no escribir la solución, o no terminar en límite + margen.
- Si su tiempo de CPU supera su tiempo de reloj en más de 50 ms, ha usado más de un hilo: solución inválida con código `HILOS`. También lo es si termina con código 0 y no se puede medir su tiempo de CPU.
- Directorio de trabajo: el del que lanza el script. Las rutas que recibe son absolutas.

## Modos

| Modo | Instancias | Límite | Semilla |
| --- | --- | --- | --- |
| Oficial | Las 500 × variantes, más el conjunto de control si se da | 10 s y, en otra ronda, 1 s | Aleatoria (`/dev/urandom`), en el informe; `--semilla` para reproducir |
| Rápido | Muestra de `AGENT_ID` | 1 s | 1 |
| No regresión | Las 500 × variantes; con `--muestra`, la de `AGENT_ID` | `PRESUPUESTO_ITERACIONES` (1000, provisional) | 1 |

- **Muestra `--fast`:** una instancia por clase y variante (40). Para la clase c y la variante v (0–3 en el orden de arriba), la instancia j = (agente + 13·c + 29·v) mod 50 del grupo de la clase (tamaño `TAMANOS[j / 10]`, índice `j mod 10 + 1`). Dos agentes que difieren módulo 50 no comparten ningún par (instancia, variante); los agentes 0–49 cubren las 2000. Sin `AGENT_ID`, la muestra 0. `AGENT_ID=1,2,3` ejecuta la unión (para la CI).
- **Margen del ejecutor (O13):** max(200 ms, 10 % del límite). Al llegar a límite + margen se mata el grupo de procesos del solver.
- **Tiempo de CPU:** usuario + sistema del solver, medido con `times` de bash, que lo envuelve. Va en el JSON de cada modo.
- **Salvaguarda de la no regresión:** 300 s por instancia. Superarla cuenta como inválida.
- **Límite de cada validador:** 600 s por invocación. Superarlo es un fallo del juez.
- **Conjunto de control (oficial):** `--control-semilla` lee un u64 de un archivo y genera `--control-por-grupo` instancias por grupo con `judge/datos` (`ctl_CC_NNN_KK`). Se informa aparte, solo frente a la cota de área. La semilla no se escribe en ningún log; los pedidos generados sí, y por eso `oficial.sh` escribe los logs fuera del repositorio, junto al archivo de la semilla.

## Validación

Cada ronda escribe `lista.tsv` y llama a los dos validadores con `--lista`. Por caso se comparan el veredicto y el código (FORMATO.md §5.3). Son fallos del juez (código de salida 2), además de los de SPEC.md §2.4: que los validadores discrepen, que alguno dé R22, que termine con un código distinto de 0, 1 y 2, que termine con 2 sin R22, que no escriba `RESUMEN` o que su salida no tenga una línea por caso.

## Métricas (SPEC.md §2.4)

Por variante y por clase, nunca entre variantes:

- `gap_area`: (Σ planchas − Σ cotas de área) / Σ cotas, sobre las instancias válidas. Cota de área = ⌈Σ área / (W·H)⌉, que calcula el ejecutor.
- Solo sobre **grupos completos** (las 10 instancias, todas válidas): `optimo` (a), `mejor conocida` (b), `gap_L` (c) y la secundaria (`<=U`, grupos con Σ planchas ≤ U_g), cada una con su número de grupos y el tipo de grupo de `judge/datos`. En g2, `relajada`: `L` frente a L_g del problema libre con la misma rotación, y `area` frente a la suma de cotas de área en los demás grupos.
- Porcentajes con dos decimales, redondeados en el sentido desfavorable: los gaps hacia +∞ (`porcentaje_gap`); el aprovechamiento (FORMATO.md §4) y la métrica secundaria, hacia −∞.
- Fallos del juez: una instancia con menos planchas que su cota de área; un grupo que suma menos que L_g (el suyo o, en g2, el del libre con la misma rotación); un grupo de óptimo demostrado que suma menos que U_g.

En el modo rápido ningún grupo está completo, así que solo sale `gap_area` (orientativo).

## Salida

- Por la salida estándar: primero una línea `ERROR ...` por fallo (`ERROR JUEZ <motivo>` para los del juez; `ERROR <instancia>.<variante> <código> <motivo>` para cada solución inválida, con `[1s]` o `[10s]` en el oficial) y después el resumen, de 15 líneas como mucho.
- Código de salida: 0 si todo es válido; 1 si alguna solución es inválida; 2 si falla el juez o hay un error de uso.
- `judge/logs/<modo>-<segundos>-<pid>/`: `pedidos/`, y por límite `soluciones/`, `solver/`, `lista.tsv`, la salida de cada validador, `progreso.tsv` y `resultados.json`; además `informe.txt` (resumen, desglose por clase, máquina y errores). `judge/logs/` está en `.gitignore`.
- `resultados.json` (y la salida de `regression.sh`): `formato` = `retall-resultados/1`, `modo`, `commit`, `semilla`, `limite`, `conjunto`, `control`, `resultados` (por instancia y variante: `codigo`, `motivo`, `planchas` o `null`, `cota_area`, `cpu_ms`, `reloj_ms`) y `metricas`.

## Comparación

`compare.sh` exige el mismo `formato`, modo `regresion`, la misma `semilla`, el mismo `limite` y el mismo `conjunto` (si no, `ERROR JUEZ no comparables` y código 2). Escribe un `ERROR` por cada par de antes que falta después, y por cada par válido antes que es inválido después o usa más planchas; sale con 1 si hay alguno. Un par inválido antes y después no es una regresión (SPEC.md §2.4, nivel 4) y se cuenta aparte. Los pares nuevos de después se ignoran. Informa también el tiempo de CPU total de antes y de después.

## Pedidos de las instancias (FORMATO.md §2.3)

`<instancia>` es el nombre del archivo sin `.ins2D` (`cl_01_020_01`), como lo lee `judge/datos`. `cantidad` = d_i; si d_i ≠ b_i, la instancia no se puede representar y el ejecutor falla.

## Solución trivial

`target/release/trivial` cumple el contrato: cada pieza sola en su plancha, en (mI, mInf), sin girar si cabe. En g2 declara una franja con la pieza y, si sobra más que el kerf, una de desperdicio. Con las 500 × 4 es válida en los dos validadores y da un gap de cota de área del 401,68 %.
