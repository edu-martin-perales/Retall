# común: tiempo con pedidos grandes (petición 3)

Qué: crear `crates/cli/tests/tiempo.rs` (#[ignore]), medir, y corregir en g2 y libre lo que la medida señale para respetar `--limite-ms`.

Cómo sabré que funciona: tres ejecuciones seguidas del test sin casos fuera del margen; con `--iteraciones 50` los 10 pedidos dan la misma solución byte a byte que antes; regresión sin cambios de soluciones.
