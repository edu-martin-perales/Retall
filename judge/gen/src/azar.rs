//! Aleatoriedad reproducible: todo sale de un ChaCha8 sembrado.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

/// Generador pseudoaleatorio determinista a partir de una semilla.
pub struct Azar(ChaCha8Rng);

impl Azar {
    /// Crea el generador a partir de la semilla.
    pub fn new(semilla: u64) -> Self {
        Self(ChaCha8Rng::seed_from_u64(semilla))
    }

    /// Entero uniforme en `[lo, hi]`. Si `hi < lo`, devuelve `lo`.
    pub fn rango(&mut self, lo: i64, hi: i64) -> i64 {
        if hi <= lo {
            return lo;
        }
        let span = (i128::from(hi) - i128::from(lo) + 1) as u128;
        let r = (u128::from(self.0.next_u64()) * span) >> 64;
        (i128::from(lo) + r as i128) as i64
    }

    /// Verdadero con probabilidad `permil / 1000`.
    pub fn pm(&mut self, permil: u64) -> bool {
        self.0.next_u64() % 1000 < permil
    }

    /// Índice uniforme en `0..n` (`n > 0`).
    pub fn indice(&mut self, n: usize) -> usize {
        self.rango(0, n.saturating_sub(1) as i64) as usize
    }

    /// Elemento uniforme de una lista no vacía.
    pub fn elegir<T: Clone>(&mut self, v: &[T]) -> T {
        let i = self.indice(v.len());
        v[i].clone()
    }

    /// Baraja la lista (Fisher-Yates).
    pub fn barajar<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.indice(i + 1);
            v.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rango_respeta_los_extremos() {
        let mut az = Azar::new(7);
        for _ in 0..1000 {
            let v = az.rango(-3, 4);
            assert!((-3..=4).contains(&v));
        }
        assert_eq!(az.rango(5, 5), 5);
        let v = az.rango(i64::MIN, i64::MAX);
        let _ = v;
    }

    #[test]
    fn misma_semilla_misma_secuencia() {
        let mut a = Azar::new(42);
        let mut b = Azar::new(42);
        for _ in 0..100 {
            assert_eq!(a.rango(0, 1_000_000), b.rango(0, 1_000_000));
        }
    }
}
