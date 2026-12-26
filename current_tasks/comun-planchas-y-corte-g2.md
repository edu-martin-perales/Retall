Rol común, petición 9: `Search::keep` y `replaces` comparan `SheetCount`; test en
`tests/search.rs` del corte por tiempo dentro de `recreate` (g2).

Funciona si: tests, clippy y wasm32 pasan; el test falla en local cuando las
piezas que faltan al agotarse el tiempo no vuelven a las pendientes; las 6000
soluciones de la no regresión son idénticas y `compare.sh` da RESULTADO OK.
