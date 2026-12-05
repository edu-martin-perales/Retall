# retall

Motor de nesting 2D en Rust. `SPEC.md` es la definición de terminado; `docs/METODO.md`, el método.

## Comandos

- Compilar: `cargo build --locked`
- Tests (incluye doctests): `cargo test --locked`
- Lints: `cargo clippy --locked --all-targets -- -D warnings`
- Formato: `cargo fmt --all` (lo aplica el hook `PostToolUse`)
- WASM: `cargo build --locked -p retall-core --target wasm32-unknown-unknown`

## Convenciones (SPEC.md §1.4 y §4)

- Medidas enteras en la unidad del pedido; sin coma flotante en el modelo. Un tipo por magnitud (longitud, área, planchas).
- Aritmética sin desbordamientos silenciosos (`checked_*` o tipos que lo garanticen).
- Determinismo: en `retall-core`, nada de `HashMap`/`HashSet` con hasher por defecto; el PRNG siempre desde una semilla, nunca del sistema operativo.
- Sin `unwrap`/`expect` fuera de tests. `#[allow]`/`#[expect]` de lints del workspace solo con `reason` y si figura en `judge/EXCEPCIONES.md`.
- Dependencias directas: solo las de la lista blanca de SPEC.md §4.1. Prohibido cualquier crate de packing/nesting. SVG sin crates.
- No toques `judge/`, `judge-hooks/`, `SPEC.md`, `.claude/`, `.github/workflows/`, `.devcontainer/`, `rust-toolchain.toml`, `clippy.toml`, ni `[workspace.lints]`/`[profile.*]` de `Cargo.toml`.
