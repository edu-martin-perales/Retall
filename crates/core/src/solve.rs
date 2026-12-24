//! Entrada del motor: elige el solver del tipo de corte del pedido.

use std::error::Error;
use std::fmt;

use crate::{CutType, Order, Solution, free, guillotine2};

/// Motivo por el que no se ha podido resolver un pedido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolveError {
    /// Una magnitud no cabe en su tipo.
    Overflow,
}

impl fmt::Display for SolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Overflow => "desbordamiento aritmético",
        })
    }
}

impl Error for SolveError {}

/// Coloca todas las piezas del pedido con el solver de su tipo de corte. El
/// resultado es determinista; con guillotina, cada plancha lleva además su árbol
/// de corte.
///
/// # Errors
///
/// [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub fn solve(order: &Order) -> Result<Solution, SolveError> {
    match order.cut() {
        CutType::Free => free::solve(order),
        CutType::Guillotine2 => guillotine2::solve(order),
    }
}
