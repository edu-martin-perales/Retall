# judge/validator-b/NOTAS.md — Decisiones que REGLAS.md y FORMATO.md no fijan

Cada punto indica qué hace el validador B. Si el validador A decide otra cosa, la comparación de 3.5 lo mostrará como desacuerdo.

## JSON (FORMATO.md §1 y §5.2)

1. **BOM.** Un documento que empieza por U+FEFF (BOM de UTF-8) es `F`. RFC 8259 permite ignorarlo, pero no lo exige.
2. **Sustitutos UTF-16 sueltos.** Un escape `\uD800`–`\uDFFF` sin su pareja (alto seguido de bajo) es `F`, porque no se puede representar en UTF-8.
3. **Claves duplicadas.** Se comparan después de desescapar: `"kerf"` y `"kerf"` en el mismo objeto son duplicadas (`F`).
4. **Escapes de control.** Una cadena puede contener caracteres de control escapados (por ejemplo `\u0000`). En `unidad` se aceptan; en un identificador fallan el patrón (`F`).
5. **Doble comprobación sintáctica.** Además del analizador propio, el documento debe ser aceptado por `serde_json` (como `IgnoredAny`); si no, es `F`. No se conoce ningún caso en que esto cambie el veredicto: es una red de seguridad.
6. **Números.** Cualquier número con parte decimal o exponente es `F` en cualquier posición del documento, porque ningún campo admite no enteros y los campos desconocidos ya son `F`. Lo mismo con `null`. Por eso el analizador los rechaza al leerlos.

## Reglas

7. **R1.** «No vacía» significa al menos un byte. Una unidad solo con espacios (`" "`) es válida.
8. **R16 en cualquier profundidad.** R16 se comprueba en todos los nodos internos, también en los de profundidad mayor que 2. Un nodo interno de profundidad 3 mal particionado se informa como R16, no como R18.
9. **R17 en profundidad ≥ 3.** R17 no impone orientación a los nodos internos de profundidad 3 o mayor; esos casos los rechaza R18.
10. **R19, «no supera la hoja».** Como la huella empieza en el inicio de la hoja, se comprueba como `x_p + a_p ≤ x1` (o `y_p + b_p ≤ y1`) de la hoja.
11. **R19 antes que R20 en referencias dobles.** Si dos hojas «pieza» apuntan a la misma colocación, al menos una no empieza donde empieza la huella (con R16 cumplida, dos hojas distintas nunca tienen el mismo inicio), así que siempre se informa R19, nunca R20. R20 solo se ve con un índice no válido o con una colocación sin hoja.
12. **R21.** `num` y `den` se comparan como enteros exactos; un valor negativo o cero que no coincida es R21.
13. **R22** solo se comprueba si R1–R21 se cumplen, con `⌈num / (Wu × Hu)⌉` calculado en i128.

## Contrato de la CLI (FORMATO.md §5)

14. **Rutas de `--lista`.** Las rutas relativas de la lista se resuelven desde el directorio de trabajo del validador, no desde el directorio del archivo de lista.
15. **`--lista` solo como primer argumento.** En cualquier otra posición es una ruta más (por ejemplo, `v a.json --lista` es un caso cuya solución es el archivo `--lista`).
16. **Lista sin casos.** Una lista sin líneas no vacías no es error de uso: escribe `RESUMEN validas=0 invalidas=0` y sale con 0.
17. **Líneas de la lista.** Una línea solo con espacios no es vacía, así que es error de uso (no tiene TAB). La última línea puede no acabar en LF.
18. **Nombre del caso.** Si la ruta de la solución no tiene nombre de archivo (por ejemplo, acaba en `..`), el nombre del caso es la ruta completa. Los nombres no UTF-8 se convierten con U+FFFD. Los caracteres de control del nombre y del motivo se sustituyen por `?`, para que cada caso ocupe una sola línea.
19. **Archivos ilegibles.** Un directorio pasado como pedido o solución es un archivo ilegible (`F`). La solución solo se intenta leer si el pedido cumple su formato y R1–R6; si no se puede leer, es `F` de la solución.
20. **Fallo al escribir en stdout.** Si no se puede escribir la salida (por ejemplo, tubería cerrada), el validador termina con código 2.

## Construcción

21. **Desbordamientos.** `overflow-checks = true` en los perfiles `dev`, `release` y `test` del Cargo.toml propio. La aritmética de las reglas se hace en i128 (FORMATO.md §5.4).
22. **clippy.toml propio** con `allow-unwrap-in-tests` y `allow-expect-in-tests`, para no depender del de la raíz.
23. **R22 no se puede provocar con datos.** Si R1–R21 se cumplen, R22 también se cumple (las huellas son disjuntas y caben en U). Por eso solo hay un test unitario de la comprobación de R22, sin caso de extremo a extremo para el código de salida 2 con `RESUMEN`.
