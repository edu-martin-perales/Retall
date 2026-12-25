# comun: tests de la CLI intermitentes en macOS

Qué: en `crates/cli/tests/cli.rs`, compilar cada validador una sola vez por ejecución
(`LazyLock`, `cargo build --locked --quiet` sin `CARGO_TARGET_DIR`) y llamar después a
su ejecutable directamente.

Funciona si: `cargo test --locked` pasa varias veces seguidas (también compilando los
validadores desde cero), los tests siguen en paralelo y comprueban lo mismo, y las
soluciones no cambian (`diff -r` de las regresiones de antes y después).
