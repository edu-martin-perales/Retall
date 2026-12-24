# comun: petición 1, módulos por tipo de corte

Qué: crear `free.rs` y `guillotine2.rs` con sus tests, `solve` usa el de cada tipo, y los tests de cada tipo pasan de `properties.rs` a los suyos.

Funciona si: `cargo test`, wasm32 y `judge/fast.sh` pasan, `compare.sh` sin errores y `diff -r` de las soluciones de la no regresión no muestra diferencias.
