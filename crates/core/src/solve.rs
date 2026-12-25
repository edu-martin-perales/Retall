//! Entrada del motor: elige el solver del tipo de corte del pedido.

use std::error::Error;
use std::fmt;

use crate::{Budget, CutType, Order, Solution, free, guillotine2};

/// Motivo por el que no se ha podido resolver un pedido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolveError {
    /// El pedido no tiene piezas: ninguna solución sería válida (R7).
    NoPieces,
    /// Una magnitud no cabe en su tipo.
    Overflow,
}

impl fmt::Display for SolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoPieces => "el pedido no tiene piezas",
            Self::Overflow => "desbordamiento aritmético",
        })
    }
}

impl Error for SolveError {}

/// Coloca todas las piezas del pedido con el solver de su tipo de corte, que
/// busca dentro de `budget`. El mismo pedido, semilla e iteraciones dan la misma
/// solución mientras no se cumpla [`Budget::expired`]; con guillotina, cada
/// plancha lleva además su árbol de corte.
///
/// # Errors
///
/// [`SolveError::NoPieces`] si el pedido no tiene piezas, y
/// [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub fn solve(order: &Order, budget: &Budget<'_>) -> Result<Solution, SolveError> {
    if order.pieces().is_empty() {
        return Err(SolveError::NoPieces);
    }
    match order.cut() {
        CutType::Free => free::solve(order, budget),
        CutType::Guillotine2 => guillotine2::solve(order, budget),
    }
}

#[cfg(test)]
mod tests {
    use super::{SolveError, solve};
    use crate::{Budget, CutType, Length, Margins, Order};

    #[test]
    fn rejects_an_order_without_pieces() {
        for cut in [CutType::Free, CutType::Guillotine2] {
            let side = Length(10);
            let order = Order::new(side, side, Margins::default(), Length(0), cut, vec![]).unwrap();
            let result = solve(&order, &Budget::iterations(1, 10));
            assert_eq!(result, Err(SolveError::NoPieces));
        }
    }
}
