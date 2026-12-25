# Petición 4 (común): tipos de longitud, área y número de planchas

Qué: `SheetCount` público en `retall-core` (`Solution::sheet_count`), usado en el aprovechamiento, las cotas y la CLI; `Length` y `Area` en vez de `u64` en el motor.

Cómo sabré que funciona: no quedan magnitudes sueltas en `crates/core/src`; tests y juez en verde; soluciones idénticas; CPU por variante no sube más de un 10 %; `tests/tiempo.rs` pasa.
