# Validador A: uso y decisiones

Crate independiente (su propio `[workspace]`), escrito solo a partir de `judge/REGLAS.md` y `judge/FORMATO.md`. Dependencias: `serde` y `serde_json`.

```bash
cargo build --release --locked
target/release/validator-a <pedido.json> <solucion.json> [...]
target/release/validator-a --lista <archivo>
cargo test --locked
```

## Dónde FORMATO.md no entra en detalle

1. **`-0`.** RFC 8259 y FORMATO.md §1 lo tratan como un entero sin parte decimal ni exponente, así que vale 0. serde_json lo devuelve como el f64 −0.0; el lector lo normaliza antes. `-0.0` y `-0e0` son F.
2. **R16 en nodos profundos.** R16 se comprueba en todos los nodos internos, también los de profundidad > 2. Así, un nodo profundo que además incumple R16 se informa como R16 (antes que R18).
3. **R17 en profundidad ≥ 3.** R17 no restringe la orientación ahí; esos nodos los rechaza R18.
4. **Hojas repetidas.** Dos hojas que apuntan a la misma colocación no pueden empezar las dos en su esquina, así que ese caso sale como R19, que va antes que R20.
5. **Errores de uso** (código 2): sin argumentos, número impar de rutas, `--lista` sin archivo o con más argumentos, una lista que no se puede leer o no es UTF-8, o una línea de la lista sin exactamente un TAB que separe dos rutas no vacías. El mensaje va a stderr y no se escribe `RESUMEN`.
6. **Lista.** Se separa por `\n`; un `\r` final forma parte de la ruta de la solución.
7. **Nombre del caso.** Solo se quita la extensión `.json` en minúsculas; otras extensiones se conservan (`caso.txt`).
8. **Profundidad.** Un documento con más anidamiento que el límite de recursión de serde_json (128) también es F.
