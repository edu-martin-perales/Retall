# Estado

Capa actual: heurística constructiva, la línea base (SPEC.md §3).

## Hecho

- Workspace con `crates/core` (`retall-core`) y `crates/cli` (`retall`), los dos vacíos.
- Juez terminado y congelado en `judge/`.

## En curso

Nada.

## Siguiente

- Contrato del solver en la CLI (`judge/ejecutor/NOTAS.md`) y lectura y escritura de pedidos y soluciones (`judge/FORMATO.md`).
- Heurística constructiva para corte libre, con rotación fija y de 90°.
- Heurística constructiva para guillotina de 2 etapas, con rotación fija y de 90°.

## Problemas

- El solver no escribe ninguna solución todavía: `judge/fast.sh` da todas las instancias por inválidas.

## Para el humano

Nada.
