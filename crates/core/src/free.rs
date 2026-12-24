//! Solver del corte libre: por ahora, el empaquetado por estantes, que no
//! aprovecha que no hace falta guillotina.

use crate::{Order, Solution, SolveError, shelf};

/// Resuelve un pedido de corte libre. El resultado es determinista.
///
/// # Errors
///
/// [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub(crate) fn solve(order: &Order) -> Result<Solution, SolveError> {
    Solution::new(order, shelf::pack(order)?.sheets)
}
