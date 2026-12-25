# común: tests del motor (petición 1 de la revisión 8.2)

Qué: (a) huge_sheets_are_not_searched discriminante; (b) check_tree con semillas y 200 iteraciones;
(c) medidas hasta MAX_LENGTH y 100 000 piezas; (d) iterations u64::MAX con expired en la llamada k.
Solo crates/core/tests/; src/ no cambia.

Funciona si: los tests pasan, (a) falla con MAX_PIECES_PER_SHEET = usize::MAX (probado y deshecho),
y cargo test --locked tarda como mucho 30 s más.
