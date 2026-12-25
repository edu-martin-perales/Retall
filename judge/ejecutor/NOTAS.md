# Ejecutor del juez: uso, contrato con el solver y decisiones

Crate independiente (su propio `[workspace]`), bloque 3.8 de `docs/METODO.md`. Dependencias: `serde_json` y `judge/datos` (lector de CLASS, referencias y generadores).

## Órdenes

| Orden | Qué hace |
| --- | --- |
| `judge/fast.sh [--variantes v1,v2]` | Modo rápido sobre la muestra de `AGENT_ID`. |
| `judge/regression.sh <salida.json> [--muestra] [--variantes ...] [--iteraciones N] [--semillas a,b,c]` | No regresión; escribe el resultado por instancia en JSON, sumando las semillas. |
| `judge/compare.sh [--sin-tope-cpu] [--a-igual-cpu] <antes.json> <despues.json>` | Compara dos salidas de `regression.sh`. |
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
- El solver escribe la solución (FORMATO.md §3) en la ruta de `--solucion` y termina con código 0. Usa un solo hilo y un solo proceso: no crea hilos ni procesos.
- Su salida estándar y de errores se guardan en `judge/logs/<ejecución>/<límite>/solver/<caso>.log`; en la no regresión, en `judge/logs/<ejecución>/s<semilla>/it<N>/solver/<caso>.log`. Si el caso se repite, queda el del segundo intento.
- Cuenta como solución inválida (código `SOLVER`, SPEC.md §2.4): terminar con otro código o por una señal, no escribir la solución, o no terminar en límite + margen (en el modo rápido, con la única repetición de «Modos»).
- Si su tiempo de CPU supera su tiempo de reloj en más de 50 ms, ha usado más de un hilo: solución inválida con código `HILOS`. También lo es si termina con código 0 y no se puede medir su tiempo de CPU, o si al terminar queda vivo algún proceso de su grupo. El ejecutor mata siempre el grupo al terminar el solver.
- Directorio de trabajo: el del que lanza el script. Las rutas que recibe son absolutas.

## Modos

| Modo | Instancias | Límite | Semilla |
| --- | --- | --- | --- |
| Oficial | Las 500 × variantes, más el conjunto de control si se da | 10 s y, en otra ronda, 1 s | Aleatoria (`/dev/urandom`), en el informe; `--semilla` para reproducir |
| Rápido | Muestra de `AGENT_ID` | 1 s | 1 |
| No regresión | Las 500 × variantes; con `--muestra`, la de `AGENT_ID` | `PRESUPUESTO_ITERACIONES` (2000 por semilla, SPEC.md A4a) | 1, 2 y 3 |

- **Muestra `--fast`:** una instancia por clase y variante (40). Para la clase c y la variante v (0–3 en el orden de arriba), la instancia j = (agente + 13·c + 29·v) mod 50 del grupo de la clase (tamaño `TAMANOS[j / 10]`, índice `j mod 10 + 1`). Dos agentes que difieren módulo 50 no comparten ningún par (instancia, variante); los agentes 0–49 cubren las 2000. Sin `AGENT_ID`, la muestra 0. `AGENT_ID=1,2,3` ejecuta la unión (para la CI).
- **Margen del ejecutor (O13):** max(200 ms, 10 % del límite). Al llegar a límite + margen se mata el grupo de procesos del solver. El modo rápido repite el caso una vez (viñeta siguiente); los demás lo dan por inválido.
- **Repetición de casos lentos (solo en el modo rápido, SPEC.md §2.5):** al acabar todos los casos y antes de validar, se vuelve a lanzar una vez cada caso que superó límite + margen, con el mismo límite y margen y borrando antes su solución. No se repite ningún otro fallo: ni `HILOS` (aunque también pase del límite), ni otro código de salida, ni una solución inválida. Máximo de casos a repetir: max(1, casos / 100, hacia abajo); si lo superan más, no se repite ninguno y todos son inválidos. Cuenta el segundo resultado: la solución, el log, `reloj_ms`, `cpu_ms`, `codigo` y `progreso.tsv` son los suyos. Si vuelve a superarlo, es inválido con código `SOLVER` y el motivo «supera el límite más el margen (<x> ms), también al repetirlo». El código de salida no cambia por repetir.
- **Semillas de la no regresión:** cada semilla ejecuta y valida todas las tareas. `--semillas a,b,c` las cambia (lista de u64 no vacía y sin repetidos). Las métricas, el resumen y el desglose por clase son los de la primera; los fallos del juez de «Métricas» se comprueban en todas.
- **Tiempo de CPU:** usuario + sistema del solver, medido con `times` de bash, que lo envuelve. Va en el JSON de cada modo. Igual que `getrusage`, solo cuenta los procesos que terminan y se esperan. Escapan los que el solver no espera o saca de su grupo de procesos (por ejemplo, con `setsid`) y, al menos en macOS, los hijos que espera antes de hacer `exec` (comprobado: un envoltorio de `dos_hilos` dio 9 ms de CPU con 1294 ms de reloj). Sin dependencias nuevas no se puede medir mejor. Lo cubre Clippy, que prohíbe crear hilos y procesos en el workspace del producto (`clippy.toml`, SPEC.md §2.4) y que ejecutan el hook `Stop`, la CI y el `pre-receive`. El solver del repositorio es el único que evalúan el juez oficial, el hook `Stop` y el `pre-receive`. Con `RETALL_SOLVER`, el agujero sigue abierto.
- **Envoltorio con `exec` (prueba manual, 2026-12-06):** un script que espera a `dos_hilos` y luego hace `exec` de `trivial`, con `RETALL_SOLVER` y `judge/fast.sh --variantes libre-fija`. En macOS (Darwin 25.2.0, arm64) dio 9 de 10 válidas, con 2–5 ms de CPU por unos 515 ms de reloj (el `dos_hilos` de entonces ocupaba dos hilos 500 ms, unos 1000 ms de CPU; hoy ocupa un hilo por núcleo hasta que la CPU supera al reloj en 500 ms): ni `HILOS` ni los procesos vivos lo detectan. La décima superó límite + margen en la primera ejecución. En Linux (contenedor, aarch64, 2026-12-23) sí se detecta: 10 de 10 con `HILOS`, unos 600 ms de CPU por 60 ms de reloj. En la CI (x86_64): sin probar.
- **Procesos vivos:** el ejecutor lanza `kill -s KILL -- -<pid>` cuando el solver termina, después de recogerlo con `try_wait`. Si en ese intervalo el grupo está vacío y su PID se reutiliza para el líder de un grupo nuevo, saldría un falso `HILOS` y se mataría un proceso ajeno. Exige dar la vuelta a todo el espacio de PID, así que es despreciable mientras las instancias se ejecuten en secuencia; hay que revisarlo si se paraleliza el juez. Si no se puede ejecutar `kill`, es un fallo del juez.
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

En el modo rápido, la muestra de un agente no completa ningún grupo, así que solo sale `gap_area` (orientativo). Con la unión de las muestras 0–49 los grupos están completos y salen todas las cifras.

## Salida

- Por la salida estándar: primero una línea `ERROR ...` por fallo (`ERROR JUEZ <motivo>` para los del juez; `ERROR <instancia>.<variante> <código> <motivo>` para cada solución inválida, con `[1s]` o `[10s]` en el oficial; en la no regresión, las dos clases de línea acaban en `[s<semilla>]`); después, en el modo rápido, una línea `AVISO <caso> repetido: <x> ms la primera vez, <y> ms la segunda` por caso repetido; y al final el resumen, de 15 líneas como mucho sin contar las `ERROR` ni las `AVISO`. En la no regresión, `casos=` y las `validas=` de `RESULTADO` cuentan ejecuciones (pares × semillas).
- Código de salida: 0 si todo es válido; 1 si alguna solución es inválida; 2 si falla el juez o hay un error de uso.
- `judge/logs/<modo>-<segundos>-<pid>/`: `pedidos/`, `informe.txt` (resumen, desglose por clase, máquina, errores y avisos) y una carpeta por límite (`10s/`, `1s/`) con `soluciones/`, `solver/`, `lista.tsv`, la salida de cada validador, `progreso.tsv` y `resultados.json`. En la no regresión, esas carpetas son `s<semilla>/it<N>/`, con lo mismo menos `resultados.json`: hay uno solo, con todas las semillas, en la raíz de la carpeta de la ejecución. `judge/logs/` está en `.gitignore`.
- `resultados.json` (y la salida de `regression.sh`): `formato` = `retall-resultados/1`, `modo`, `commit`, `semilla` (un número; en la no regresión, la lista), `limite`, `conjunto`, `control`, `resultados` (por instancia y variante: `codigo`, `motivo`, `planchas` o `null`, `cota_area`, `cpu_ms`, `reloj_ms`) y `metricas`. En el modo rápido, los casos repetidos llevan además `repetido: true`; en los demás casos no aparece.
- En la no regresión hay una fila por (instancia, variante). **`planchas` es la suma de las semillas** (`null` si alguna no es válida) y **`cota_area` es la de una sola semilla**, así que no se comparan entre sí. `cpu_ms` (`null` si falta el de alguna) y `reloj_ms` también son sumas. `codigo` y `motivo` son `VALID` y vacío, o los de la primera semilla inválida; si alguna semilla da `JUEZ`, los de esa. `por_semilla` es una lista con `semilla`, `codigo`, `planchas` y `cpu_ms` de cada una.

## Comparación

`compare.sh` exige el mismo `formato`, modo `regresion`, la misma `semilla` (la lista), el mismo `limite` y el mismo `conjunto` (si no, `ERROR JUEZ no comparables` y código 2). `--a-igual-cpu` admite un `limite` distinto, y nada más.

- **Regresión:** un par de antes que falta después; un par válido antes e inválido después; una variante cuya suma de `planchas`, sobre los pares válidos en los dos, sube. Un par suelto que empeora no lo es. Un par inválido antes y después tampoco (SPEC.md §2.4, nivel 4), y se cuenta aparte. Los pares nuevos de después no cuentan como pares ni en las sumas de planchas.
- **Tope de CPU (SPEC.md A4a):** por variante, la suma de `cpu_ms` de todas las filas de después (los nulos no suman) no puede ser mayor que 120 000 ms. Solo con `conjunto` = `todas` y sin `--sin-tope-cpu`. Lo de antes no se comprueba.
- **Mejora (SPEC.md A4a):** la suma de una variante, sobre los pares válidos en los dos, baja al menos `UMBRAL_MEJORA` (22). Solo con `conjunto` = `todas`.

Salida, en este orden:

```text
ERROR <instancia>.<variante> falta en el resultado de después
ERROR <instancia>.<variante> inválida después (<código>)
ERROR <variante> empeora: <x> -> <y> planchas en total
ERROR CPU <variante>: <x> ms de CPU, más que el tope de 120000 ms (SPEC.md A4a)
COMPARAR pares= mejoran= empeoran= iguales= invalidas= regresiones=
CPU antes=<x> ms despues=<y> ms
SUMA <variante> antes=<x> despues=<y> dif=<±n> cpu_antes=<x> ms cpu_despues=<y> ms [mejora=si|mejora=no]
RESULTADO OK | REGRESION | TOPE DE CPU
```

- `mejoran` cuenta los pares con menos planchas y los que pasan de inválido a válido; `empeoran`, los válidos en los dos con más planchas; `regresiones`, las líneas `ERROR` que no son de CPU.
- `CPU` suma solo los pares con medida en los dos resultados. En `SUMA`, `antes`, `despues` y `dif` son sobre los pares válidos en los dos, y `cpu_antes` y `cpu_despues`, sobre todas las filas de cada archivo. `mejora=` solo sale con `conjunto` = `todas`.
- `RESULTADO REGRESION` si hay alguna regresión, pase o no del tope; `RESULTADO TOPE DE CPU` si solo se pasa del tope.
- Código de salida: 0 bien; 1 regresión o tope; 2 no comparables o error de uso.

## Pedidos de las instancias (FORMATO.md §2.3)

`<instancia>` es el nombre del archivo sin `.ins2D` (`cl_01_020_01`), como lo lee `judge/datos`. `cantidad` = d_i; si d_i ≠ b_i, la instancia no se puede representar y el ejecutor falla.

## Solución trivial

`target/release/trivial` cumple el contrato: cada pieza sola en su plancha, en (mI, mInf), sin girar si cabe. En g2 declara una franja con la pieza y, si sobra más que el kerf, una de desperdicio. Con las 500 × 4 es válida en los dos validadores y da un gap de cota de área del 401,68 %.
