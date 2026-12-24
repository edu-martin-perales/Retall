//! Solver del corte libre: por ahora, la búsqueda sobre estantes, que no
//! aprovecha que no hace falta guillotina.

use crate::{Budget, Order, Solution, SolveError, search};

/// Resuelve un pedido de corte libre. Con un presupuesto de iteraciones, el resultado es determinista.
///
/// # Errors
///
/// [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub(crate) fn solve(order: &Order, budget: &Budget<'_>) -> Result<Solution, SolveError> {
    Solution::new(order, search::search(order, budget)?.sheets)
}
