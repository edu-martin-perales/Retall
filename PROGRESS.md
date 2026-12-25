# Estado

Capa actual: cierre de la v1. La última capa (búsqueda local o metaheurística, SPEC.md §3) está terminada según los dos dueños; el veredicto lo da el juez oficial. Intentos de cada uno: intentos/<AGENT_ID>.md.

## Hecho

- CLI con el contrato del solver (`crates/cli`): lectura estricta del pedido y escritura de la solución, con árbol de corte en g2. Pasa `--semilla` y el límite al motor; con `--limite-ms` se reserva un décimo (hasta 50 ms).
- `retall-core`: modelo y FFDH (`shelf::pack`), de donde parten los dos solvers; cada uno tiene su propia búsqueda. `solve(order, &Budget)` recibe semilla, iteraciones y «tiempo agotado».
- `rand` y `rand_chacha` 0.10 declaradas en core, sin funciones por defecto.
- Guillotina de 2 etapas (agente 2): destruir y reconstruir propio en `guillotine2/ruin.rs` sobre los estantes, sin abrir planchas. A 2000 iteraciones, suma de 3 semillas 22171 (g2-fija) y 21218 (g2-90), 7 y 9 s de CPU. Semilla 1: L 2,52 %, área 90° 18,28 %; a 20000: 2,35 % y 17,65 %.
- Tests de propiedades: `tests/free.rs`, `tests/guillotine2.rs` y `tests/search.rs` (común: determinismo, nunca peor que la partida); lo compartido, en `tests/common/mod.rs`.
- Juez terminado y congelado en `judge/`.
- Salida SVG: `--svg <archivo>` (`crates/cli/src/svg.rs`), opcional; sin ella la CLI no cambia y las soluciones son idénticas. Tests de integración en `crates/cli/tests/cli.rs` con cuatro pedidos de `tests/pedidos/`.
- Corte libre (agente 1): búsqueda propia en `free.rs` y `free/rects.rs` (destruir y reconstruir con rectángulos libres máximos, sin abrir planchas; con más de 500 piezas en una plancha se queda con FFDH). No regresión a 2000 iteraciones: suma de 3 semillas 21751 (libre-fija) y 21013 (libre-90), 9 s de CPU por variante. Semilla 1: óptimo 0,15 % (31/38 <=U), mejor conocida 0,84 % (2/12), libre-90 17,11 %.

## Línea base de la capa 1, fija: no se actualiza (`judge/regression.sh`, 500 × 4, 2000/2000 válidas)

| Variante | gap de área | gap óptimo | gap mejor conocida | gap_L / relajada |
|---|---|---|---|---|
| libre-fija | 25,91 % | 3,55 % (38 g) | 6,06 % (12 g) | 4,46 % (50 g) |
| libre-90 | 22,40 % | – | – | – |
| g2-fija | 25,91 % | 2,03 % (36 g) | 2,31 % (14 g) | L 4,46 % (50 g) |
| g2-90 | 22,40 % | – | – | área 22,40 % (50 g) |

Métrica secundaria (grupos <=U): libre-fija 4/38 óptimo y 0/12 mejor conocida; g2-fija 9/36 y 7/14.

## En curso

Nada.

## Siguiente

- Para los dueños: `solve` y `Solution` se prueban con `solve(&order, &Budget::iterations(semilla, n))`. `shelf.rs` es común y ya solo ofrece `pack` y `position`: `place`, `sorted_items` e `Item` se han quitado con `search.rs`. Respeta `budget.iterations` y `budget.expired`; core no lee el reloj (wasm32).
- En `rand` 0.10 el rasgo de `next_u64` es `rand::Rng`. Para que dé lo mismo en todas las plataformas, no sortees sobre `usize`.
- Si ningún módulo usa ya algo común (`shelf.rs`, `first_fit.rs`), clippy fallará por código muerto: pide a «común» que lo quite.
- Los dos dueños han terminado y no tienen tareas. Quedan las peticiones «común» y el cierre de la v1 (docs/METODO.md, bloque 8), que lleva la persona.
- `cargo test --locked` ejecuta el binario y pasa sus soluciones por los dos validadores del juez. `tests/cli.rs` compila cada uno una vez por ejecución (`LazyLock`) y llama a su ejecutable: era la causa del fallo intermitente en macOS. Para los dueños no cambia nada más.

## Problemas

- Los de la revisión de código (8.2): están en "Peticiones".

## Peticiones

- Para las cinco peticiones «común» de abajo (revisión de 8.2): una por vuelta, en este orden. Las soluciones no cambian: haz el `diff` del paso 4 de roles/comun.md. Puedes tocar los módulos con dueño solo para lo que se pide. Si un test nuevo descubre un fallo que no se puede corregir sin cambiar soluciones, no lo corrijas ni quites el test sin decirlo: anótalo en "Para el humano".
- Para «común», 1, tests del motor (`crates/core/tests/`; `src/` no cambia): (a) `huge_sheets_are_not_searched` pasa aunque se quite el corte de 500 piezas; usa un pedido con más de 500 piezas en una plancha en el que buscar ahorraría una, y comprueba que la solución es la de 0 iteraciones. (b) `check_tree` también con semillas aleatorias y 200 iteraciones. (c) Con los dos cortes, pedidos aleatorios con medidas, márgenes y kerf hasta `MAX_LENGTH`, y uno de 100 000 piezas en muchas planchas con pocas iteraciones; todos pasan `check`. (d) Con los dos cortes, `iterations: u64::MAX` y un `expired` que pasa a `true` en la llamada k, con k aleatorio: la solución es válida y no usa más planchas que la de partida. Terminado: los tests pasan; (a) falla si subes `MAX_PIECES_PER_SHEET` a `usize::MAX` (pruébalo y deshazlo); `cargo test --locked` tarda como mucho 30 s más que antes.
- Para «común», 2, ramas inalcanzables: quítalas de `crates/core/src/free.rs`, en los `match` de `mode`, `by` y `rule`, y quita `Rule::BottomLeft` de `free/rects.rs`, que deja de usarse. No cambies el número, el orden ni los límites de los sorteos (`below`). Terminado: no quedan ramas que no se puedan ejecutar en esos tres `match` y las soluciones son idénticas.
- Para «común», 3, tiempo con pedidos grandes: g2 pasa de `--limite-ms` más el margen del juez, max(200 ms, 10 %). Primero mide. Crea `crates/cli/tests/tiempo.rs`, con `#[ignore]` y su motivo, que genere sin azar 5 pedidos de 100 000 piezas `giro90` en planchas de 1000×1000 y los ejecute con los dos cortes y límites de 1000 y 10 000 ms: lados 300–900; lados 200–700 con kerf 3 y 100 000 tipos de una unidad; lados 510–1000; mitad 510–1000 y mitad 1–20; lados 40–60. En los demás, 1000 tipos. Orden: `cargo test --release --locked -p retall --test tiempo -- --ignored --test-threads=1`. Causa comprobada solo en un pedido de 48 300 planchas: `write`, en `guillotine2/ruin.rs`, recorre todos los estantes por cada plancha, después de agotar el tiempo. Sospechas sin medir: `recreate` de g2 mira el reloj cada 256 piezas aunque cada `insert` recorra todos los estantes y planchas; en `free.rs`, `recreate` no lo mira y las planchas de partida se reconstruyen antes de mirarlo. Corrige lo que la medida señale, en los dos cortes. Terminado: tres ejecuciones seguidas de esa orden sin ningún caso fuera del margen; con `--iteraciones 50`, los 10 pedidos dan la misma solución byte a byte que antes de tu cambio; la tabla de tiempos de antes y después, también con 100 ms (solo informativo), en "Para el humano".
- Para «común», 4, tipos (SPEC.md §1.4: longitud, área y número de planchas tienen cada una su tipo): añade a `retall-core` un tipo público para el número de planchas, con el que `Solution` diga cuántas usa, y úsalo en el denominador del aprovechamiento, las cotas por área y la CLI. Dentro del motor (`shelf.rs`, `first_fit.rs`, `free.rs`, `free/rects.rs`, `guillotine2.rs`, `guillotine2/ruin.rs`), todo campo, parámetro o resultado que sea una longitud o un área usa `Length` o `Area`, no `u64`. Quedan sin tipo los índices, las puntuaciones y claves de ordenación de la heurística y los números aleatorios. Ninguna operación desborda en silencio. Terminado: no queda ninguna magnitud de esas tres como entero suelto en `crates/core/src` (di en "Para el humano" qué enteros has dejado y por qué); la CPU de ninguna variante sube más de un 10 % en `compare.sh`; el test de tiempo de la petición 3 sigue pasando.
- Para «común», 5, entrada y salida de la CLI (`crates/cli`, y `solve` para el pedido vacío). (a) El lector acepta un array donde judge/FORMATO.md pide un objeto (el pedido, `plancha`, `margenes`, una pieza) y `{"libre": null}` o `{"fija": null}` donde pide una cadena: debe rechazarlos sin dejar de rechazar claves duplicadas ni de aceptar `-0`. (b) Con `"piezas": []`, `solve` devuelve un error propio y la CLI termina con código distinto de 0; `Order::new` lo sigue aceptando. (c) Si dos de `--pedido`, `--solucion` y `--svg` son el mismo archivo, error antes de escribir nada; cuenta también `a.json` y `./a.json`, y un enlace simbólico. (d) Los errores al leer el pedido y al escribir la solución dicen la ruta. Tests: cada caso de (a), `null`, clave duplicada (también escapada, `k\u0065rf`), `g3`, R3, R4, R6 y suma de cantidades mayor que 100 000: la CLI falla y no crea la solución, y los dos validadores del juez dan `F` o R1–R6 al mismo pedido; (b); (c), con los archivos intactos; (d); los cuatro pedidos de `tests/pedidos/` con `--limite-ms 200` dan soluciones válidas, sin comprobar el tiempo; en el SVG, las planchas no se pisan (`translate`) y caben en el `viewBox`. Terminado: todos pasan, y el SVG de los cuatro pedidos es idéntico al de antes.

## Para el humano

- Revisión visual de O10, hecha por la persona el 25 de diciembre de 2026. Para volver a dibujar los cuatro pedidos: `for p in libre-fija libre-90 g2-fija g2-90; do cargo run --release --locked -p retall -- --pedido crates/cli/tests/pedidos/$p.json --solucion /tmp/$p.json --semilla 1 --iteraciones 2000 --svg /tmp/$p.svg; done`.
- Agente 2, terminada (6f616b4, medida completa a 1 s, RESULTADO OK, sin AVISO): g2-fija [1s] validas=500/500 gap_area=23.25% (500 inst) grupos=50 | optimo: gap=0.04% (36 g) <=U 34/36 (94.44%) | mejor conocida: gap=-0.42% (14 g) <=U 12/14 (85.71%) | relajada: L=2.25% (50 g); g2-90 [1s] validas=500/500 gap_area=17.48% (500 inst) grupos=50 | relajada: area=17.48% (50 g). Es una señal: el veredicto lo da el juez oficial.
- Agente 2: los parámetros de `guillotine2/ruin.rs` se eligieron con regresiones sobre las 500 × 3 (semillas del juez). Con las semillas 101, 202 y 303 la mejora es la misma (-197 y -175 frente a -196 y -177); con instancias que no conozco no está medido.
- Agente 1, terminada (acb03e5, medida completa a 1 s, RESULTADO OK, sin AVISO): libre-fija [1s] validas=500/500 gap_area=21.03% (500 inst) grupos=50 | optimo: gap=0.06% (38 g) <=U 36/38 (94.73%) | mejor conocida: gap=0.18% (12 g) <=U 9/12 (75.00%) | gap_L=0.41% (50 g); libre-90 [1s] validas=500/500 gap_area=16.81% (500 inst) grupos=50. Es una señal: el veredicto lo da el juez oficial.
- En el contenedor, las descargas de crates fallan a ratos («Could not connect» a `static.crates.io` e `index.crates.io`); reintentando funcionan. Puede ser el firewall.
