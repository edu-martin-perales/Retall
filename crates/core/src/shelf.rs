//! Heurística por estantes, primer hueco y altura decreciente (FFDH).

use std::cmp::Reverse;
use std::error::Error;
use std::fmt;

use crate::first_fit::FirstFit;
use crate::{Area, CutType, Length, Order, Placement, Rotation, Sheet, Solution};

/// Motivo por el que no se ha podido resolver un pedido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolveError {
    /// El tipo de corte del pedido todavía no está implementado.
    UnsupportedCut,
    /// Una magnitud no cabe en su tipo.
    Overflow,
}

impl fmt::Display for SolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnsupportedCut => "tipo de corte sin implementar",
            Self::Overflow => "desbordamiento aritmético",
        })
    }
}

impl Error for SolveError {}

/// Huella de un tipo de pieza en una orientación.
#[derive(Clone, Copy)]
struct Footprint {
    width: u64,
    height: u64,
    rotated: bool,
}

struct Item {
    piece: usize,
    /// Orientación que cabe con menor alto: fija el orden y los estantes.
    flat: Footprint,
    /// La otra orientación, si está permitida y cabe.
    tall: Option<Footprint>,
}

struct Shelf {
    sheet: usize,
    y: u64,
    height: u64,
}

/// Coloca todas las piezas del pedido. El resultado es determinista.
///
/// # Errors
///
/// [`SolveError::UnsupportedCut`] con guillotina de 2 etapas, todavía sin
/// implementar; [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub fn solve(order: &Order) -> Result<Solution, SolveError> {
    if order.cut() != CutType::Free {
        return Err(SolveError::UnsupportedCut);
    }
    let kerf = u64::from(order.kerf().0);
    let usable_width = u64::from(order.usable_width().0);
    let usable_height = u64::from(order.usable_height().0);
    let items = sorted_items(order);

    // La capacidad libre incluye un kerf de más, así que una pieza cabe si su
    // medida más el kerf no la supera.
    let mut shelves: Vec<Shelf> = Vec::new();
    let mut shelf_width = FirstFit::new(items.len());
    let mut sheet_height = FirstFit::new(items.len());
    let mut sheets: Vec<Sheet> = Vec::new();
    let mut used: u64 = 0;

    for item in &items {
        let flat = item.flat;
        // Los estantes se abren en orden de alto no creciente, así que todos
        // admiten `flat`, y los que admiten `tall` son los primeros.
        let in_flat = shelf_width.first(flat.width + kerf);
        let in_tall = item.tall.and_then(|tall| {
            let shelf = shelf_width.first(tall.width + kerf)?;
            (shelves[shelf].height >= tall.height).then_some((shelf, tall))
        });
        let (shelf, footprint) = match (in_tall, in_flat) {
            // En el mismo estante, la orientación alta gasta menos ancho.
            (Some((t, tall)), f) if f.is_none_or(|f| t <= f) => (t, tall),
            (_, Some(f)) => (f, flat),
            _ => {
                let need = flat.height + kerf;
                let sheet = sheet_height.first(need).unwrap_or_else(|| {
                    sheets.push(Sheet::default());
                    sheet_height.push(usable_height + kerf);
                    sheet_height.len() - 1
                });
                let free = sheet_height.free(sheet);
                shelves.push(Shelf {
                    sheet,
                    y: usable_height + kerf - free,
                    height: flat.height,
                });
                sheet_height.set(sheet, free - need);
                shelf_width.push(usable_width + kerf);
                (shelves.len() - 1, flat)
            }
        };
        let free = shelf_width.free(shelf);
        let Shelf { sheet, y, .. } = shelves[shelf];
        sheets[sheet].placements.push(Placement {
            piece: item.piece,
            x: position(order.margins().left, usable_width + kerf - free)?,
            y: position(order.margins().bottom, y)?,
            rotated: footprint.rotated,
        });
        shelf_width.set(shelf, free - (footprint.width + kerf));
        used = footprint
            .width
            .checked_mul(footprint.height)
            .and_then(|area| used.checked_add(area))
            .ok_or(SolveError::Overflow)?;
    }

    let available = u64::try_from(sheets.len())
        .ok()
        .and_then(|n| n.checked_mul(usable_width))
        .and_then(|a| a.checked_mul(usable_height))
        .ok_or(SolveError::Overflow)?;
    Ok(Solution {
        sheets,
        used: Area(used),
        available: Area(available),
    })
}

fn position(margin: Length, offset: u64) -> Result<Length, SolveError> {
    u32::try_from(offset)
        .ok()
        .and_then(|o| margin.0.checked_add(o))
        .map(Length)
        .ok_or(SolveError::Overflow)
}

/// Una entrada por unidad pedida, de mayor a menor alto y ancho.
fn sorted_items(order: &Order) -> Vec<Item> {
    let mut items = Vec::new();
    for (piece, p) in order.pieces().iter().enumerate() {
        let fits = |f: &Footprint| {
            f.width <= u64::from(order.usable_width().0)
                && f.height <= u64::from(order.usable_height().0)
        };
        let straight = Footprint {
            width: u64::from(p.width.0),
            height: u64::from(p.height.0),
            rotated: false,
        };
        let turned =
            (p.rotation == Rotation::Quarter && p.width != p.height).then_some(Footprint {
                width: straight.height,
                height: straight.width,
                rotated: true,
            });
        let mut options: Vec<Footprint> = [Some(straight), turned]
            .into_iter()
            .flatten()
            .filter(fits)
            .collect();
        options.sort_by_key(|f| f.height);
        // `Order` garantiza que al menos una orientación cabe (R4).
        if let Some(&flat) = options.first() {
            for _ in 0..p.quantity {
                items.push(Item {
                    piece,
                    flat,
                    tall: options.get(1).copied(),
                });
            }
        }
    }
    // La ordenación es estable: los empates siguen el orden del pedido.
    items.sort_by_key(|i| (Reverse(i.flat.height), Reverse(i.flat.width)));
    items
}
