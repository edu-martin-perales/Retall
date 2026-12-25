# común: borrar search.rs y corregir el control del reloj

Qué: (1) borrar `crates/core/src/search.rs`, partir de `shelf::pack` en `guillotine2.rs`
y quitar de `shelf.rs` lo que quede sin uso; (2) en `recreate` de
`guillotine2/ruin.rs`, conservar `late` entre vueltas.

Cómo sabré que funciona: tests, clippy, wasm32 y judge/fast.sh sin errores;
judge/compare.sh sin errores y las soluciones de la no regresión idénticas en las
3 semillas.
