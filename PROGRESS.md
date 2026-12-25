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

Punto de partida de los dueños (la búsqueda común que había entonces, 3 semillas × 2000 iteraciones): 6000/6000 válidas. Suma de planchas de las 3 semillas: 22367 (fija) y 21395 (90). Con la semilla 1: gap de área 24,67 % y 19,22 %; gap óptimo 2,58 % libre y 1,02 % g2; mejor conocida 4,86 % y 1,34 %; L 3,43 %. CPU por variante: 29,4 s (fija) y 28,8 s (90). No se compara con cifras de 1000 iteraciones.

## En curso

Nada.

## Siguiente

- Para los dueños: `solve` y `Solution` se prueban con `solve(&order, &Budget::iterations(semilla, n))`. `shelf.rs` es común y ya solo ofrece `pack` y `position`: `place`, `sorted_items` e `Item` se han quitado con `search.rs`. Respeta `budget.iterations` y `budget.expired`; core no lee el reloj (wasm32).
- En `rand` 0.10 el rasgo de `next_u64` es `rand::Rng`. Para que dé lo mismo en todas las plataformas, no sortees sobre `usize`.
- Si ningún módulo usa ya algo común (`shelf.rs`, `first_fit.rs`), clippy fallará por código muerto: pide a «común» que lo quite.
- Los dos dueños han terminado y no tienen tareas. Quedan las peticiones «común» y el cierre de la v1 (docs/METODO.md, bloque 8), que lleva la persona.
- `cargo test --locked` ejecuta el binario y pasa sus soluciones por los dos validadores del juez (los compila la primera vez).
- No regresión: suma de planchas por variante con 3 semillas × 2000 iteraciones, y 120 s de CPU por variante como tope (SPEC.md §2.4 y A4a).

## Problemas

- Ninguno.

## Peticiones

- Para «común» (aprobada por la persona, para la próxima vuelta): los tests de `crates/cli/tests/cli.rs` fallan a veces en macOS. En macOS, `cargo run` cambia el ejecutable en cada llamada, y el test que lo está arrancando a la vez muere con código 137 y sin salida. En `crates/cli/tests/cli.rs`, compila cada validador una sola vez por ejecución de los tests (`cargo build --locked --quiet`, sin `CARGO_TARGET_DIR` en el entorno, con `std::sync::OnceLock` o `LazyLock`) y llama después a su ejecutable directamente (`judge/<validador>/target/debug/<validador>`). Ningún test ejecuta un validador antes de que acabe su compilación. No cambies lo que comprueba cada test ni los pongas en serie. Si un validador falla, el mensaje incluye también el código de salida.
- Para «común», NO en la próxima vuelta (espera a la revisión de código, 8.2, y a que la persona quite este aviso): quitar las ramas inalcanzables de `crates/core/src/free.rs`, en los `match` de `mode`, `by` y `rule`, y `Rule::BottomLeft` de `free/rects.rs`, que deja de usarse. No cambies el número, el orden ni los límites de los sorteos (`below`): las soluciones deben ser idénticas byte a byte.

## Para el humano

- Revisión visual de O10, hecha por la persona el 25 de diciembre de 2026. Para volver a dibujar los cuatro pedidos: `for p in libre-fija libre-90 g2-fija g2-90; do cargo run --release --locked -p retall -- --pedido crates/cli/tests/pedidos/$p.json --solucion /tmp/$p.json --semilla 1 --iteraciones 2000 --svg /tmp/$p.svg; done`.
- Agente 2, terminada (6f616b4, medida completa a 1 s, RESULTADO OK, sin AVISO): g2-fija [1s] validas=500/500 gap_area=23.25% (500 inst) grupos=50 | optimo: gap=0.04% (36 g) <=U 34/36 (94.44%) | mejor conocida: gap=-0.42% (14 g) <=U 12/14 (85.71%) | relajada: L=2.25% (50 g); g2-90 [1s] validas=500/500 gap_area=17.48% (500 inst) grupos=50 | relajada: area=17.48% (50 g). Es una señal: el veredicto lo da el juez oficial.
- Agente 2: los parámetros de `guillotine2/ruin.rs` se eligieron con regresiones sobre las 500 × 3 (semillas del juez). Con las semillas 101, 202 y 303 la mejora es la misma (-197 y -175 frente a -196 y -177); con instancias que no conozco no está medido.
- Agente 1, terminada (acb03e5, medida completa a 1 s, RESULTADO OK, sin AVISO): libre-fija [1s] validas=500/500 gap_area=21.03% (500 inst) grupos=50 | optimo: gap=0.06% (38 g) <=U 36/38 (94.73%) | mejor conocida: gap=0.18% (12 g) <=U 9/12 (75.00%) | gap_L=0.41% (50 g); libre-90 [1s] validas=500/500 gap_area=16.81% (500 inst) grupos=50. Es una señal: el veredicto lo da el juez oficial.
- `SolveError::UnsupportedCut` se ha quitado: ya no queda ningún tipo de corte sin implementar.
- En el contenedor, las descargas de crates fallan a ratos («Could not connect» a `static.crates.io` e `index.crates.io`); reintentando funcionan. Puede ser el firewall.
