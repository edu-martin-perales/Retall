//! Búsqueda sencilla sobre los estantes, común a los dos tipos de corte: cambia
//! el orden y el giro de las piezas y vuelve a colocarlas.
//!
//! Una **iteración** es un cambio y la colocación completa de todas las piezas
//! del pedido con él.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::shelf::{self, Item, Packing};
use crate::{Budget, Order, SolveError};

/// Calidad de un empaquetado; mayor es mejor: primero menos planchas y, a
/// igualdad, más desigual su ocupación (suma de los cuadrados del área usada),
/// que acerca a vaciar alguna.
type Score = (std::cmp::Reverse<usize>, u128);

/// Parte de [`shelf::pack`] y devuelve lo mejor que encuentra dentro del
/// presupuesto; nunca usa más planchas. Para antes si llega a la cota de área.
///
/// # Errors
///
/// [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub(crate) fn search(order: &Order, budget: &Budget<'_>) -> Result<Packing, SolveError> {
    let mut best = shelf::pack(order)?;
    let bound = area_bound(order);
    let mut items = shelf::sorted_items(order);
    let mut best_score = score(order, &best)?;
    // La búsqueda camina desde el orden de `pack`, colocado a su manera.
    let Some(mut current_score) = shelf::place(order, &items, budget.expired)?
        .map(|p| score(order, &p))
        .transpose()?
    else {
        return Ok(best);
    };
    let mut rng = ChaCha8Rng::seed_from_u64(budget.seed);
    let mut candidate = items.clone();
    for _ in 0..budget.iterations {
        if best.sheets.len() <= bound || (budget.expired)() {
            break;
        }
        candidate.clone_from(&items);
        perturb(&mut candidate, &mut rng);
        let Some(packing) = shelf::place(order, &candidate, budget.expired)? else {
            break;
        };
        let new_score = score(order, &packing)?;
        if new_score >= current_score {
            std::mem::swap(&mut items, &mut candidate);
            current_score = new_score;
            if new_score > best_score {
                best_score = new_score;
                best = packing;
            }
        }
    }
    Ok(best)
}

/// Uno a tres cambios al azar: intercambiar dos piezas, adelantar una o girarla.
fn perturb(items: &mut [Item], rng: &mut ChaCha8Rng) {
    let len = items.len();
    if len == 0 {
        return;
    }
    for _ in 0..=below(rng, 3) {
        let (a, b) = (below(rng, len), below(rng, len));
        match below(rng, 3) {
            0 => items.swap(a, b),
            1 => items[a.min(b)..=a.max(b)].rotate_right(1),
            _ => items[a].turn(),
        }
    }
}

/// Un índice menor que `n` (`n` ≥ 1). Se calcula en 64 bits para que dé lo
/// mismo en todas las plataformas.
fn below(rng: &mut ChaCha8Rng, n: usize) -> usize {
    // El resto es menor que `n`, así que cabe en `usize`.
    (rng.next_u64() % n as u64) as usize
}

/// Planchas que hacen falta como mínimo por área.
fn area_bound(order: &Order) -> usize {
    let sheet = u128::from(order.usable_width().0) * u128::from(order.usable_height().0);
    let pieces: u128 = order
        .pieces()
        .iter()
        .map(|p| u128::from(p.width.0) * u128::from(p.height.0) * u128::from(p.quantity))
        .sum();
    usize::try_from(pieces.div_ceil(sheet)).unwrap_or(usize::MAX)
}

fn score(order: &Order, packing: &Packing) -> Result<Score, SolveError> {
    let mut squares = 0u128;
    for sheet in &packing.sheets {
        let used: u128 = sheet
            .placements
            .iter()
            .map(|p| {
                let piece = order.pieces()[p.piece];
                u128::from(piece.width.0) * u128::from(piece.height.0)
            })
            .sum();
        squares = used
            .checked_mul(used)
            .and_then(|s| squares.checked_add(s))
            .ok_or(SolveError::Overflow)?;
    }
    Ok((std::cmp::Reverse(packing.sheets.len()), squares))
}
