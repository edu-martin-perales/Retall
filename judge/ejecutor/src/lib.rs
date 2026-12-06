//! Ejecutor del juez de retall (bloque 3.8 de `docs/METODO.md`).
//!
//! Lanza el solver sobre las instancias CLASS en los modos de SPEC.md §2.5
//! (oficial, rápido y no regresión), valida cada solución con los dos
//! validadores, calcula las métricas de SPEC.md §2.4 y escribe un resumen
//! corto con el detalle en `judge/logs/`. Además compara dos resultados de
//! no regresión y dibuja cualquier solución en SVG. El contrato con el
//! solver y las decisiones están en `judge/ejecutor/NOTAS.md`.

pub mod comparar;
pub mod conjunto;
pub mod juez;
pub mod metricas;
pub mod proceso;
pub mod sha256;
pub mod svg;
pub mod trivial;
pub mod variante;
