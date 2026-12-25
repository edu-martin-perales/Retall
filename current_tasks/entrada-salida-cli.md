# Entrada y salida de la CLI (petición 5, común)

Qué haré: (a) el lector rechaza arrays donde va un objeto y objetos donde va una cadena;
(b) `"piezas": []` da solución sin planchas; (c) error si dos de --pedido, --solucion y --svg
son el mismo archivo; (d) los errores de lectura y escritura dicen la ruta.

Cómo sabré que funciona: los tests de la petición pasan, `judge/compare.sh` sin errores,
soluciones idénticas (`diff`) y SVG de los cuatro pedidos idéntico al de antes.
