//! Solver de la guillotina de 2 etapas: parte de la heurística de estantes,
//! la mejora destruyendo y reconstruyendo, con cada estante como franja, y
//! hace el árbol de corte de cada plancha.

mod ruin;

use crate::search::search;
use crate::shelf::{Shelf, position};
use crate::{Budget, CutDirection, CutNode, CutPart, Length, Order, Sheet, Solution, SolveError};

/// Resuelve un pedido con guillotina de 2 etapas. Con un presupuesto de iteraciones, el resultado es determinista.
///
/// # Errors
///
/// [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub(crate) fn solve(order: &Order, budget: &Budget<'_>) -> Result<Solution, SolveError> {
    // Sin iteraciones, `search` devuelve su partida: la heurística de estantes.
    let start = search(
        order,
        &Budget {
            iterations: 0,
            ..*budget
        },
    )?;
    let mut packing = ruin::improve(order, start, budget)?;
    add_cut_trees(order, packing.shelves, &mut packing.sheets)?;
    Solution::new(order, packing.sheets)
}

/// Árbol de dos etapas de cada plancha: cortes horizontales entre estantes y,
/// dentro de cada uno, cortes verticales entre piezas (R15–R20).
fn add_cut_trees(
    order: &Order,
    shelves: Vec<Shelf>,
    sheets: &mut [Sheet],
) -> Result<(), SolveError> {
    let margins = order.margins();
    let right = position(margins.left, u64::from(order.usable_width().0))?;
    let top = position(margins.bottom, u64::from(order.usable_height().0))?;
    let mut strips: Vec<Vec<CutPart>> = vec![Vec::new(); sheets.len()];
    // Los estantes de cada plancha se abrieron de abajo arriba.
    for shelf in shelves {
        let mut parts = shelf.parts;
        add_waste(&mut parts, right, order.kerf());
        // Un nodo necesita al menos dos partes (R16).
        let node = match <[CutPart; 1]>::try_from(parts) {
            Ok([only]) => only.node,
            Err(parts) => CutNode::Split {
                cuts: CutDirection::Vertical,
                parts,
            },
        };
        strips[shelf.sheet].push(CutPart {
            start: position(margins.bottom, shelf.y)?,
            end: position(margins.bottom, shelf.y + shelf.height)?,
            node,
        });
    }
    for (sheet, mut parts) in sheets.iter_mut().zip(strips) {
        add_waste(&mut parts, top, order.kerf());
        sheet.cut_tree = Some(CutNode::Split {
            cuts: CutDirection::Horizontal,
            parts,
        });
    }
    Ok(())
}

/// Añade como desperdicio lo que queda hasta `end`, el fin de la región, si no
/// lo cubre el kerf del último corte (R16).
fn add_waste(parts: &mut Vec<CutPart>, end: Length, kerf: Length) {
    if let Some(last) = parts.last()
        && end.0 - last.end.0 > kerf.0
    {
        let start = Length(last.end.0 + kerf.0);
        parts.push(CutPart {
            start,
            end,
            node: CutNode::Waste,
        });
    }
}
