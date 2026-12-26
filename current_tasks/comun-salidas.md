# común, petición 8: ninguna salida destruye el pedido ni la otra salida

Qué: una sola función para escribir las dos salidas en `crates/cli`, que abre sin truncar, compara dispositivo e inodo de los archivos abiertos y escribe después. El pedido sigue abierto desde que se lee. `check_distinct` queda como aviso previo.

Funciona si: la tabla nueva de `tests/cli.rs` (redirecciones de stdin/stdout) pasa, también con el aviso previo desactivado en local; tests y clippy pasan; soluciones y SVG idénticos.

Referencia: /tmp/antes.json, LOG judge/logs/regresion-1798305836-1122844.
