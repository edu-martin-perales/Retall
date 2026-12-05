# judge/validator-b/NOTAS.md — Decisiones que REGLAS.md y FORMATO.md no fijan

Cada punto indica qué hace el validador B. Si el validador A decide otra cosa, la comparación de 3.5 lo mostrará como desacuerdo.

## JSON (FORMATO.md §1 y §5.2)

1. **Doble comprobación sintáctica.** Además del analizador propio, el documento debe ser aceptado por `serde_json` (como `IgnoredAny`); si no, es `F`. No se conoce ningún caso en que esto cambie el veredicto: es una red de seguridad.
2. **Números.** Cualquier número con parte decimal o exponente es `F` en cualquier posición del documento, porque ningún campo admite no enteros y los campos desconocidos ya son `F`. Lo mismo con `null`. Por eso el analizador los rechaza al leerlos.

## Reglas

3. **R16 en cualquier profundidad.** R16 se comprueba en todos los nodos internos, también en los de profundidad mayor que 2. Un nodo interno de profundidad 3 mal particionado se informa como R16, no como R18.
4. **R17 en profundidad ≥ 3.** R17 no impone orientación a los nodos internos de profundidad 3 o mayor; esos casos los rechaza R18.
5. **R19, «no supera la hoja».** Como la huella empieza en el inicio de la hoja, se comprueba como `x_p + a_p ≤ x1` (o `y_p + b_p ≤ y1`) de la hoja.
6. **R19 antes que R20 en referencias dobles.** Si dos hojas «pieza» apuntan a la misma colocación, al menos una no empieza donde empieza la huella (con R16 cumplida, dos hojas distintas nunca tienen el mismo inicio), así que siempre se informa R19, nunca R20. R20 solo se ve con un índice no válido o con una colocación sin hoja.
7. **R21.** `num` y `den` se comparan como enteros exactos; un valor negativo o cero que no coincida es R21.
8. **R22** solo se comprueba si R1–R21 se cumplen, con `⌈num / (Wu × Hu)⌉` calculado en i128.

## Contrato de la CLI (FORMATO.md §5)

9. **Líneas de la lista.** Una línea solo con espacios no es vacía, así que es error de uso (no tiene TAB). La última línea puede no acabar en LF.
10. **Motivo.** Los caracteres de control del motivo se sustituyen por `?`, para que cada caso ocupe una sola línea.
11. **Archivos ilegibles.** Un directorio pasado como pedido o solución es un archivo ilegible (`F`). La solución solo se intenta leer si el pedido cumple su formato y R1–R6; si no se puede leer, es `F` de la solución.
11b. **Stdout cerrado (ataque-1).** Antes de `main`, el runtime de Rust reabre un descriptor 1 cerrado sobre `/dev/null` en lectura y escritura. B lo detecta (descriptor 1 que es `/dev/null` y admite lecturas) y sale con 2 sin escribir; también sale con 2 si stdout es de solo lectura. Así `1<>/dev/null` da 2, y `>/dev/null`, el código normal.

## Construcción

12. **Desbordamientos.** `overflow-checks = true` en los perfiles `dev`, `release` y `test` del Cargo.toml propio. La aritmética de las reglas se hace en i128 (FORMATO.md §5.4).
13. **clippy.toml propio** con `allow-unwrap-in-tests` y `allow-expect-in-tests`, para no depender del de la raíz.
14. **R22 no se puede provocar con datos.** Si R1–R21 se cumplen, R22 también se cumple (las huellas son disjuntas y caben en U). Por eso solo hay un test unitario de la comprobación de R22, sin caso de extremo a extremo para el código de salida 2 con `RESUMEN`.
