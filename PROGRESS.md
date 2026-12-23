# Estado

Capa actual: heurística constructiva, la línea base (SPEC.md §3).

## Hecho

- CLI con el contrato del solver (`crates/cli`): lectura estricta del pedido y escritura de la solución.
- `retall-core`: modelo (`Order`, `Solution`) y heurística por estantes (FFDH, `shelf.rs`) para corte libre, fija y de 90°. O(n log n); 100 000 piezas en menos de 0,1 s.
- Las 500 instancias (push de 1941fe2): libre-fija 500/500 (gap de área 25,91 %; 3,55 % en grupos óptimos, 6,06 % en mejor conocida), libre-90 500/500 (gap de área 22,40 %).
- Tests de propiedades (`crates/core/tests/properties.rs`), solo de corte libre.
- Juez terminado y congelado en `judge/`.

## En curso

Nada.

## Siguiente

- Guillotina de 2 etapas, fija y de 90° (hoy `solve` devuelve `UnsupportedCut`). Los estantes de `shelf.rs` ya son franjas; falta:
  - El árbol de corte en `Solution` y en `crates/cli/src/format.rs` (`judge/FORMATO.md` §3.2).
  - Hojas «desperdicio» cuando el sobrante supera el kerf (R16).
  - Franja de una sola pieza sin sitio para el desperdicio: hoja «pieza», no nodo (un nodo necesita 2 hijos).
  - Ampliar los tests de propiedades a g2 (R15–R20).

## Problemas

- Ninguno en las variantes implementadas. g2 da `SOLVER` (código de salida 1) hasta que se implemente.

## Para el humano

- En el contenedor, las descargas de crates fallan a ratos («Could not connect» a `static.crates.io` e `index.crates.io`); reintentando funcionan. Puede ser el firewall.
