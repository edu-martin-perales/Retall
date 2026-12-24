# Estado

Capa actual: búsqueda local o metaheurística (SPEC.md §3), en curso. Cuándo está terminada la parte de cada dueño: AGENT_PROMPT.md. Estado e intentos de cada uno: intentos/<AGENT_ID>.md.

## Hecho

- CLI con el contrato del solver (`crates/cli`): lectura estricta del pedido y escritura de la solución, con árbol de corte en g2.
- `retall-core`: modelo (`Order`, `Solution`, `CutNode`) y heurística por estantes (FFDH, `shelf.rs`). La colocación es la misma en corte libre y en g2 (cada estante es una franja); en g2 se añade el árbol.
- Módulos por tipo de corte: `solve` (`solve.rs`) usa `free.rs` o `guillotine2.rs` (el árbol de corte está ahora aquí).
- Tests de propiedades: `crates/core/tests/free.rs` (R7, R9, R10, R12–R14, R21) y `tests/guillotine2.rs` (además R15–R20); lo que comparten, en `tests/common/mod.rs` (común).
- 4000 pedidos aleatorios, unos 3000 de ellos g2, con kerf y márgenes: válidos en los dos validadores (comprobación manual, no queda en el repositorio).
- Juez terminado y congelado en `judge/`.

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

- La petición «común» de abajo. Después, los dueños.
- Para los dueños: en tu módulo puedes llamar a `shelf::pack(order)` (común; da planchas y estantes) o sustituirlo por lo tuyo; `Solution::new(order, sheets)` calcula las áreas. Si ya ningún módulo usa `shelf.rs` o `first_fit.rs`, clippy fallará por código muerto: pide a «común» que lo quite.
- Corte libre todavía no aprovecha que no necesita guillotina (coloca igual que g2).

## Problemas

- Ninguno.

## Peticiones

La atiende "común" y la pide la persona. Es lo primero de la capa 2.

1. Que las 4 variantes iteren y respeten `--semilla`, `--iteraciones` y `--limite-ms` (judge/ejecutor/NOTAS.md), sin dar nunca un resultado peor que el actual y con la misma solución para la misma semilla e iteraciones. Basta una búsqueda sencilla: mejorarla es de los dueños. Cada módulo recibe la semilla y los límites, y las dependencias que necesite quedan ya declaradas. `judge/regression.sh` completo no debe pasar de unos 8 minutos en el contenedor. Anota aquí qué es una iteración y cuánto tarda: la persona fija después el presupuesto (SPEC.md A4a).

## Para el humano

- La salida SVG de la v1 (SPEC.md §1.2) está sin hacer; no forma parte del criterio de esta capa.
- `SolveError::UnsupportedCut` se ha quitado: ya no queda ningún tipo de corte sin implementar.
- En el contenedor, las descargas de crates fallan a ratos («Could not connect» a `static.crates.io` e `index.crates.io`); reintentando funcionan. Puede ser el firewall.
