# Estado

Capa actual: búsqueda local o metaheurística (SPEC.md §3), en curso. Cuándo está terminada la parte de cada dueño: AGENT_PROMPT.md. Estado e intentos de cada uno: intentos/<AGENT_ID>.md.

## Hecho

- CLI con el contrato del solver (`crates/cli`): lectura estricta del pedido y escritura de la solución, con árbol de corte en g2. Pasa `--semilla` y el límite al motor; con `--limite-ms` se reserva un décimo (hasta 50 ms).
- `retall-core`: modelo, FFDH (`shelf::pack`) y una búsqueda común sencilla (`search.rs`): cambia orden y giro de las piezas, las recoloca (`shelf::place`) y solo sustituye a FFDH si mejora. `free.rs` y `guillotine2.rs` la usan; `solve(order, &Budget)` recibe semilla, iteraciones y «tiempo agotado».
- `rand` y `rand_chacha` 0.10 declaradas en core, sin funciones por defecto.
- Tests de propiedades: `tests/free.rs`, `tests/guillotine2.rs` y `tests/search.rs` (común: determinismo, nunca peor que la partida); lo compartido, en `tests/common/mod.rs`.
- Juez terminado y congelado en `judge/`.

## Línea base de la capa 1, fija: no se actualiza (`judge/regression.sh`, 500 × 4, 2000/2000 válidas)

| Variante | gap de área | gap óptimo | gap mejor conocida | gap_L / relajada |
|---|---|---|---|---|
| libre-fija | 25,91 % | 3,55 % (38 g) | 6,06 % (12 g) | 4,46 % (50 g) |
| libre-90 | 22,40 % | – | – | – |
| g2-fija | 25,91 % | 2,03 % (36 g) | 2,31 % (14 g) | L 4,46 % (50 g) |
| g2-90 | 22,40 % | – | – | área 22,40 % (50 g) |

Métrica secundaria (grupos <=U): libre-fija 4/38 óptimo y 0/12 mejor conocida; g2-fija 9/36 y 7/14.

Con la búsqueda (1000 iteraciones): 2000/2000 válidas, 444 mejoran y ninguna empeora. gap de área 24,77 % (fija) y 19,37 % (90); gap óptimo 2,67 % libre y 1,12 % g2; mejor conocida 4,92 % y 1,34 %; L 3,51 %.

## En curso

Nada.

## Siguiente

- Los dueños, cada uno en su módulo.
- Para los dueños: `solve` y `Solution` se prueban ahora con `solve(&order, &Budget::iterations(semilla, n))`. `search.rs` y `shelf.rs` son comunes: para cambiar la búsqueda, escribe la tuya en tu módulo (o pide el cambio a «común»). Respeta `budget.iterations` y `budget.expired`; core no lee el reloj (wasm32).
- En `rand` 0.10 el rasgo de `next_u64` es `rand::Rng`. Para que dé lo mismo en todas las plataformas, no sortees sobre `usize`.
- Si ningún módulo usa ya algo común (`search.rs`, `shelf.rs`, `first_fit.rs`), clippy fallará por código muerto: pide a «común» que lo quite.
- Corte libre todavía no aprovecha que no necesita guillotina (coloca igual que g2).

## Problemas

- Ninguno.

## Peticiones

Ninguna pendiente.

## Para el humano

- La salida SVG de la v1 (SPEC.md §1.2) está sin hacer; no forma parte del criterio de esta capa.
- `SolveError::UnsupportedCut` se ha quitado: ya no queda ningún tipo de corte sin implementar.
- En el contenedor, las descargas de crates fallan a ratos («Could not connect» a `static.crates.io` e `index.crates.io`); reintentando funcionan. Puede ser el firewall.
- **Presupuesto (SPEC.md A4a):** una iteración es un cambio al azar (1 a 3 movimientos) y la recolocación de todas las piezas. Cuesta unos 7 µs de media en CLASS y 25–35 µs con 100 piezas (contenedor). Con 1000, `regression.sh` completo tarda 21 s y gasta 16 s de CPU (antes 1,2 s). La búsqueda para antes si llega a la cota de área.
