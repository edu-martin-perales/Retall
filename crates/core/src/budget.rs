/// Semilla y límites de la búsqueda de un pedido.
///
/// El motor no lee el reloj (en `wasm32-unknown-unknown` no hay): quien llama
/// decide con [`Budget::expired`] cuándo se ha acabado el tiempo.
#[derive(Clone, Copy)]
pub struct Budget<'a> {
    /// Semilla del generador aleatorio.
    pub seed: u64,
    /// Máximo de iteraciones; [`u64::MAX`] si solo limita el tiempo.
    pub iterations: u64,
    /// Devuelve `true` cuando hay que terminar con lo mejor encontrado.
    pub expired: &'a dyn Fn() -> bool,
}

impl Budget<'_> {
    /// Presupuesto de iteraciones, sin límite de tiempo: el resultado solo
    /// depende del pedido, la semilla y `iterations`.
    #[must_use]
    pub fn iterations(seed: u64, iterations: u64) -> Self {
        Self {
            seed,
            iterations,
            expired: &|| false,
        }
    }
}
