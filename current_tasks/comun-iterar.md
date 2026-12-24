# Petición común 1: que las 4 variantes iteren

Qué: `solve` recibe semilla y límites (`Budget`); búsqueda sencilla común sobre los estantes que
parte de FFDH y solo lo sustituye si mejora; `rand` y `rand_chacha` declaradas en core; la CLI
pasa `--semilla`, `--iteraciones` y `--limite-ms`.

Cómo sabré que funciona: tests de determinismo y de «nunca peor que 0 iteraciones»;
compare.sh sin regresiones; regression.sh completo por debajo de 8 min; fast.sh sin inválidas.
