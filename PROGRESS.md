# Estado

Capa actual: búsqueda local o metaheurística (SPEC.md §3), en curso. Cuándo está terminada la parte de cada dueño: AGENT_PROMPT.md. Estado e intentos de cada uno: intentos/<AGENT_ID>.md.

## Hecho

- CLI con el contrato del solver (`crates/cli`): lectura estricta del pedido y escritura de la solución, con árbol de corte en g2. Pasa `--semilla` y el límite al motor; con `--limite-ms` se reserva un décimo (hasta 50 ms).
- `retall-core`: modelo y FFDH (`shelf::pack`), de donde parten los dos solvers; cada uno tiene su propia búsqueda. `solve(order, &Budget)` recibe semilla, iteraciones y «tiempo agotado».
- `rand` y `rand_chacha` 0.10 declaradas en core, sin funciones por defecto.
- Guillotina de 2 etapas (agente 2): destruir y reconstruir propio en `guillotine2/ruin.rs` sobre los estantes, sin abrir planchas. A 2000 iteraciones, suma de 3 semillas 22171 (g2-fija) y 21218 (g2-90), 7 y 9 s de CPU. Semilla 1: L 2,52 %, área 90° 18,28 %; a 20000: 2,35 % y 17,65 %.
- Tests de propiedades: `tests/free.rs`, `tests/guillotine2.rs` y `tests/search.rs` (común: determinismo, nunca peor que la partida); lo compartido, en `tests/common/mod.rs`.
- Juez terminado y congelado en `judge/`.
- Corte libre (agente 1): búsqueda propia en `free.rs` y `free/rects.rs` (destruir y reconstruir con rectángulos libres máximos, sin abrir planchas; con más de 500 piezas en una plancha se queda con FFDH). No regresión a 2000 iteraciones: suma de 3 semillas 21751 (libre-fija) y 21013 (libre-90), 9 s de CPU por variante. Semilla 1: óptimo 0,15 % (31/38 <=U), mejor conocida 0,84 % (2/12), libre-90 17,11 %.

## Línea base de la capa 1, fija: no se actualiza (`judge/regression.sh`, 500 × 4, 2000/2000 válidas)

| Variante | gap de área | gap óptimo | gap mejor conocida | gap_L / relajada |
|---|---|---|---|---|
| libre-fija | 25,91 % | 3,55 % (38 g) | 6,06 % (12 g) | 4,46 % (50 g) |
| libre-90 | 22,40 % | – | – | – |
| g2-fija | 25,91 % | 2,03 % (36 g) | 2,31 % (14 g) | L 4,46 % (50 g) |
| g2-90 | 22,40 % | – | – | área 22,40 % (50 g) |

Métrica secundaria (grupos <=U): libre-fija 4/38 óptimo y 0/12 mejor conocida; g2-fija 9/36 y 7/14.

Punto de partida de los dueños (la búsqueda común que había entonces, 3 semillas × 2000 iteraciones): 6000/6000 válidas. Suma de planchas de las 3 semillas: 22367 (fija) y 21395 (90). Con la semilla 1: gap de área 24,67 % y 19,22 %; gap óptimo 2,58 % libre y 1,02 % g2; mejor conocida 4,86 % y 1,34 %; L 3,43 %. CPU por variante: 29,4 s (fija) y 28,8 s (90). No se compara con cifras de 1000 iteraciones.

## En curso

Nada.

## Siguiente

- Los dueños, cada uno en su módulo.
- Para los dueños: `solve` y `Solution` se prueban con `solve(&order, &Budget::iterations(semilla, n))`. `shelf.rs` es común y ya solo ofrece `pack` y `position`: `place`, `sorted_items` e `Item` se han quitado con `search.rs`. Respeta `budget.iterations` y `budget.expired`; core no lee el reloj (wasm32).
- En `rand` 0.10 el rasgo de `next_u64` es `rand::Rng`. Para que dé lo mismo en todas las plataformas, no sortees sobre `usize`.
- Si ningún módulo usa ya algo común (`shelf.rs`, `first_fit.rs`), clippy fallará por código muerto: pide a «común» que lo quite.
- Los dos dueños han terminado: no quedan tareas de esta capa.
- No regresión: suma de planchas por variante con 3 semillas × 2000 iteraciones, y 120 s de CPU por variante como tope (SPEC.md §2.4 y A4a).

## Problemas

- Ninguno.

## Peticiones

- Para «común» (aprobada por la persona): salida SVG y tests de integración de la CLI (SPEC.md §7, O1, O6, O9 y O10); las soluciones no cambian. (1) Opción voluntaria `--svg <archivo>` en `crates/cli`, con el código en `crates/cli/src/svg.rs`, sin crates nuevos y con aritmética entera comprobada. Sin ella, la CLI hace lo mismo que ahora. Con ella, escribe primero la solución y después el SVG; si el SVG no se puede escribir, sale con código distinto de 0, un mensaje con la ruta en stderr y la solución ya escrita. La ayuda de la opción dice que el dibujo se hace después de `--limite-ms`. (2) Un solo archivo, con un `<g class="plancha" transform="translate(0 N)">` por plancha, uno debajo de otro, en las unidades del pedido y sin escalar (`viewBox`, `width="800"` y `height` proporcional). Dentro, un elemento por línea: `<rect class="lamina" .../>` (plancha entera), `<rect class="util" .../>` (área útil, según los márgenes) y, por cada colocación, exactamente un `<rect class="pieza" x="415" y="285" width="300" height="400"><title>A x=415 y=15 girada</title></rect>`, con y = H − y_p − b_p (judge/FORMATO.md §1); este es el de la A girada de su §3.3. El `<title>` lleva las coordenadas del JSON y «girada» solo si lo está. Etiqueta visible: el id, con « (90°)» si va girada, sin salirse de la pieza; si no cabe, se omite. Arriba del todo: id del pedido, número de planchas y aprovechamiento (judge/FORMATO.md §4). Encima de cada plancha, su número desde 0. No dibujes el árbol de corte ni la unidad. No leas ni copies judge/ejecutor/src/svg.rs: es del juez y se compara con el tuyo. (3) Cuatro pedidos inventados, no del benchmark, en `crates/cli/tests/pedidos/`: `libre-fija.json`, `libre-90.json`, `g2-fija.json` y `g2-90.json`, cada uno con kerf mayor que 0, cuatro márgenes distintos, 40 piezas o más de 5 tipos o más y una solución de 2 planchas o más; en los de 90, algún tipo que solo quepa girado. (4) `crates/cli/tests/cli.rs`, que ejecuta el binario (`env!("CARGO_BIN_EXE_retall")`) con `--iteraciones 2000` y escribe en `env!("CARGO_TARGET_TMPDIR")`. Para cada pedido: a) los dos validadores del juez aceptan la solución, llamados como programas con `env!("CARGO")` y `run --quiet --locked --manifest-path <raíz>/judge/validator-a/Cargo.toml --bin validator-a -- <pedido> <solución> ...` (igual con validator-b), con código 0 y todas válidas en RESUMEN; no los declares como dependencia ni leas su código; b) dos ejecuciones iguales dan la misma solución y el mismo SVG byte a byte, y la solución es la misma con `--svg` y sin él; c) por plancha, los `<rect class="pieza">` son exactamente los que se calculan en el test a partir del pedido y de la solución en JSON (posición y tamaño, contando repetidos), hay tantos `<g class="plancha"` como planchas y el porcentaje es el de la fracción. Además, un test con `--svg` en una carpeta que no existe. Clippy prohíbe `Command` también en los tests: usa `#![expect(clippy::disallowed_methods, clippy::disallowed_types, reason = "...")]` solo en ese archivo. (5) En `crates/core/Cargo.toml`, la descripción pasa a «Motor de nesting 2D de retall: modelo y solver.». Terminada cuando pasan el paso 4 de tu prompt, incluida la comparación de soluciones idénticas, y has visto fallar el test c) al quitar una pieza del dibujo y al sumar 1 a su y (deshaz los dos cambios). Anota en «Para el humano» la orden exacta para dibujar los cuatro pedidos: la persona hace la revisión visual de O10.

## Para el humano

- Agente 2, terminada (6f616b4, medida completa a 1 s, RESULTADO OK, sin AVISO): g2-fija [1s] validas=500/500 gap_area=23.25% (500 inst) grupos=50 | optimo: gap=0.04% (36 g) <=U 34/36 (94.44%) | mejor conocida: gap=-0.42% (14 g) <=U 12/14 (85.71%) | relajada: L=2.25% (50 g); g2-90 [1s] validas=500/500 gap_area=17.48% (500 inst) grupos=50 | relajada: area=17.48% (50 g). Es una señal: el veredicto lo da el juez oficial.
- Agente 2: los parámetros de `guillotine2/ruin.rs` se eligieron con regresiones sobre las 500 × 3 (semillas del juez). Con las semillas 101, 202 y 303 la mejora es la misma (-197 y -175 frente a -196 y -177); con instancias que no conozco no está medido.
- Agente 1, terminada (acb03e5, medida completa a 1 s, RESULTADO OK, sin AVISO): libre-fija [1s] validas=500/500 gap_area=21.03% (500 inst) grupos=50 | optimo: gap=0.06% (38 g) <=U 36/38 (94.73%) | mejor conocida: gap=0.18% (12 g) <=U 9/12 (75.00%) | gap_L=0.41% (50 g); libre-90 [1s] validas=500/500 gap_area=16.81% (500 inst) grupos=50. Es una señal: el veredicto lo da el juez oficial.
- `SolveError::UnsupportedCut` se ha quitado: ya no queda ningún tipo de corte sin implementar.
- En el contenedor, las descargas de crates fallan a ratos («Could not connect» a `static.crates.io` e `index.crates.io`); reintentando funcionan. Puede ser el firewall.
