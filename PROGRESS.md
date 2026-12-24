# Estado

Capa actual: heurística constructiva, la línea base (SPEC.md §3). **TERMINADA**: las 4 variantes dan el 100 % de soluciones válidas.

## Hecho

- CLI con el contrato del solver (`crates/cli`): lectura estricta del pedido y escritura de la solución, con árbol de corte en g2.
- `retall-core`: modelo (`Order`, `Solution`, `CutNode`) y heurística por estantes (FFDH, `shelf.rs`). La colocación es la misma en corte libre y en g2 (cada estante es una franja); en g2 se añade el árbol.
- Tests de propiedades (`crates/core/tests/properties.rs`): corte libre (R7, R9, R10, R12–R14, R21) y g2 (además R15–R20).
- 4000 pedidos aleatorios, unos 3000 de ellos g2, con kerf y márgenes: válidos en los dos validadores (comprobación manual, no queda en el repositorio).
- Juez terminado y congelado en `judge/`.

## Línea base (`judge/regression.sh`, 500 × 4, 2000/2000 válidas)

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

- Nada en esta capa. La siguiente (búsqueda local o metaheurística) no está abierta: espera a la persona.
- Para cuando se abra: corte libre todavía no aprovecha que no necesita guillotina (coloca igual que g2).

## Problemas

- Ninguno.

## Peticiones

Las dos las atiende "común", en este orden, y las pide la persona. Son lo primero de la capa 2.

1. Crear los módulos de la tabla de AGENT_PROMPT.md, con sus archivos de tests, y que `solve` use el de cada tipo de corte. Los tests propios de un tipo de corte pasan de `properties.rs` a los de su módulo. Las soluciones no cambian, byte a byte. Para qué: que cada dueño trabaje sin tocar código común.
2. Que las 4 variantes iteren y respeten `--semilla`, `--iteraciones` y `--limite-ms` (judge/ejecutor/NOTAS.md), sin dar nunca un resultado peor que el actual y con la misma solución para la misma semilla e iteraciones. Basta una búsqueda sencilla: mejorarla es de los dueños. Cada módulo recibe la semilla y los límites, y las dependencias que necesite quedan ya declaradas. `judge/regression.sh` completo no debe pasar de unos 8 minutos en el contenedor. Anota aquí qué es una iteración y cuánto tarda: la persona fija después el presupuesto (SPEC.md A4a).

## Para el humano

- La capa está terminada. Toca fijar los umbrales X e Y con la línea base de arriba (SPEC.md §2.4, A6) y decidir si se abre la capa siguiente.
- El archivo `STOP` ya existía (vacío) en la raíz del clon de esta vuelta; no lo creó esta sesión y sigue ahí.
- La salida SVG de la v1 (SPEC.md §1.2) está sin hacer; no forma parte del criterio de esta capa.
- `SolveError::UnsupportedCut` se ha quitado: ya no queda ningún tipo de corte sin implementar.
- En el contenedor, las descargas de crates fallan a ratos («Could not connect» a `static.crates.io` e `index.crates.io`); reintentando funcionan. Puede ser el firewall.
