# Petición «común» 2: ramas inalcanzables de free.rs

Qué: quitar las ramas que no se pueden ejecutar de los `match` de `mode`, `by` y
`rule`, y `Rule::BottomLeft` de `free/rects.rs`, sin tocar los sorteos.

Funciona si: tests, clippy, wasm32 y el juez pasan, y las soluciones de las tres
semillas son idénticas a las de antes.
