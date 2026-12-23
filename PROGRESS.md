# Estado

Capa actual: heurística constructiva, la línea base (SPEC.md §3).

## Hecho

- CLI con el contrato del solver (`crates/cli`): lectura estricta del pedido y escritura de la solución.
- `retall-core`: modelo (`Order`, `Solution`) y heurística por estantes (FFDH, `shelf.rs`) para corte libre, fija y de 90°. O(n log n); 100 000 piezas en menos de 0,1 s.
- Muestra `--fast` 0: libre-fija 10/10 (gap de área 19,00 %), libre-90 10/10 (26,25 %).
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

- libre-90 da más gap que libre-fija (girar las piezas para tumbarlas empeora FFDH). Es válido; mejorarlo es calidad.

## Para el humano

- En el contenedor, las descargas de crates fallan a ratos («Could not connect» a `static.crates.io` e `index.crates.io`); reintentando funcionan. Puede ser el firewall.
