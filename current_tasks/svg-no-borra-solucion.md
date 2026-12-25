# Petición 7 (común): `--svg` no puede borrar la solución en ningún disco

Qué haré: en `crates/cli/src/main.rs`, repetir la comprobación de archivo único entre `--solucion` y `--svg` con la solución ya escrita y antes del dibujo; ayuda de `--svg`; test en `tests/cli.rs` con sonda del disco.

Cómo sabré que funciona: tests y clippy pasan; soluciones y SVG idénticos; en Linux, con la primera comprobación desactivada en local, `a.json` y `./a.json` dan código 1 y la solución intacta.
