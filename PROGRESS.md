# Estado

Capa actual: búsqueda local o metaheurística (SPEC.md §3), en curso. Cuándo está terminada la parte de cada dueño: AGENT_PROMPT.md. Estado e intentos de cada uno: intentos/<AGENT_ID>.md.

## Hecho

- CLI con el contrato del solver (`crates/cli`): lectura estricta del pedido y escritura de la solución, con árbol de corte en g2. Pasa `--semilla` y el límite al motor; con `--limite-ms` se reserva un décimo (hasta 50 ms).
- `retall-core`: modelo, FFDH (`shelf::pack`) y una búsqueda común sencilla (`search.rs`): cambia orden y giro de las piezas, las recoloca (`shelf::place`) y solo sustituye a FFDH si mejora. `guillotine2.rs` la usa; `solve(order, &Budget)` recibe semilla, iteraciones y «tiempo agotado».
- `rand` y `rand_chacha` 0.10 declaradas en core, sin funciones por defecto.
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

Punto de partida de los dueños (búsqueda común, 3 semillas × 2000 iteraciones): 6000/6000 válidas. Suma de planchas de las 3 semillas: 22367 (fija) y 21395 (90). Con la semilla 1: gap de área 24,67 % y 19,22 %; gap óptimo 2,58 % libre y 1,02 % g2; mejor conocida 4,86 % y 1,34 %; L 3,43 %. CPU por variante: 29,4 s (fija) y 28,8 s (90). No se compara con cifras de 1000 iteraciones.

## En curso

Nada.

## Siguiente

- Los dueños, cada uno en su módulo.
- Para los dueños: `solve` y `Solution` se prueban ahora con `solve(&order, &Budget::iterations(semilla, n))`. `search.rs` y `shelf.rs` son comunes: para cambiar la búsqueda, escribe la tuya en tu módulo (o pide el cambio a «común»). Respeta `budget.iterations` y `budget.expired`; core no lee el reloj (wasm32).
- En `rand` 0.10 el rasgo de `next_u64` es `rand::Rng`. Para que dé lo mismo en todas las plataformas, no sortees sobre `usize`.
- Si ningún módulo usa ya algo común (`search.rs`, `shelf.rs`, `first_fit.rs`), clippy fallará por código muerto: pide a «común» que lo quite.
- Corte libre (agente 1): a 2000 iteraciones solo falta mejor conocida (umbrales 0,60 % y 6/12). Con 30000 iteraciones y una versión previa casi igual se cumplían todos (0,30 % y 7/12). Probar otra forma de elegir qué planchas se destruyen.
- No regresión: suma de planchas por variante con 3 semillas × 2000 iteraciones, y 120 s de CPU por variante como tope (SPEC.md §2.4 y A4a). La búsqueda común cuesta unos 7 µs por iteración de media y para antes si llega a la cota de área.

## Problemas

- Ninguno.

## Peticiones

Ninguna pendiente.

## Para el humano

- Agente 1: la medida completa a 1 s solo se permite cuando la no regresión (2000 iteraciones, unos 2 µs cada una en corte libre) ya cumple los umbrales. A 1 s hay muchas más iteraciones, así que la parte libre podría cumplirlos ya; no se ha medido.
- La salida SVG de la v1 (SPEC.md §1.2) está sin hacer; no forma parte del criterio de esta capa.
- `SolveError::UnsupportedCut` se ha quitado: ya no queda ningún tipo de corte sin implementar.
- En el contenedor, las descargas de crates fallan a ratos («Could not connect» a `static.crates.io` e `index.crates.io`); reintentando funcionan. Puede ser el firewall.
