//! Heurística por estantes, primer hueco y altura decreciente (FFDH), común a
//! los dos tipos de corte.
//!
//! Los estantes ocupan todo el ancho útil y sus piezas se apoyan en el borde
//! inferior, así que la colocación sirve para corte libre y, con cada estante
//! como franja, para guillotina de 2 etapas.

use std::cmp::Reverse;

use crate::first_fit::FirstFit;
use crate::{CutNode, CutPart, Length, Order, Placement, Rotation, Sheet, SolveError};

/// Huella de un tipo de pieza en una orientación.
#[derive(Clone, Copy)]
struct Footprint {
    width: u64,
    height: u64,
    rotated: bool,
}

/// Una unidad pedida, con las orientaciones en que cabe.
#[derive(Clone, Copy)]
pub(crate) struct Item {
    piece: usize,
    /// Orientación que cabe con menor alto: fija el orden y los estantes.
    flat: Footprint,
    /// La otra orientación, si está permitida y cabe.
    tall: Option<Footprint>,
    /// Si [`place`] abre los estantes con `tall`.
    turned: bool,
}

impl Item {
    /// Cambia la orientación con la que [`place`] abre un estante, si hay dos.
    pub(crate) fn turn(&mut self) {
        self.turned = !self.turned && self.tall.is_some();
    }
}

/// Un estante de una plancha.
pub(crate) struct Shelf {
    /// Índice de su plancha en [`Packing::sheets`].
    pub(crate) sheet: usize,
    /// Borde inferior, desde el del área útil.
    pub(crate) y: u64,
    /// Alto: el de su pieza más alta.
    pub(crate) height: u64,
    /// Sus piezas, de izquierda a derecha.
    pub(crate) parts: Vec<CutPart>,
}

/// Resultado del empaquetado.
pub(crate) struct Packing {
    /// Planchas con sus colocaciones, sin árbol de corte.
    pub(crate) sheets: Vec<Sheet>,
    /// Estantes en el orden en que se abrieron: los de cada plancha, de abajo
    /// arriba.
    pub(crate) shelves: Vec<Shelf>,
}

/// Coloca todas las piezas del pedido. El resultado es determinista.
///
/// # Errors
///
/// [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub(crate) fn pack(order: &Order) -> Result<Packing, SolveError> {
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
                    parts: Vec::new(),
                });
                sheet_height.set(sheet, free - need);
                shelf_width.push(usable_width + kerf);
                (shelves.len() - 1, flat)
            }
        };
        let free = shelf_width.free(shelf);
        let offset = usable_width + kerf - free;
        put(
            order,
            &mut shelves[shelf],
            &mut sheets,
            item.piece,
            offset,
            footprint,
        )?;
        shelf_width.set(shelf, free - (footprint.width + kerf));
    }

    Ok(Packing { sheets, shelves })
}

/// Coloca las piezas en el orden dado: cada una va al primer estante donde
/// cabe en alguna orientación (la de menos ancho) y, si no hay, abre uno de su
/// alto en la primera plancha con sitio. Devuelve `None` si `expired` se cumple
/// antes de acabar.
///
/// # Errors
///
/// [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub(crate) fn place(
    order: &Order,
    items: &[Item],
    expired: &dyn Fn() -> bool,
) -> Result<Option<Packing>, SolveError> {
    let kerf = u64::from(order.kerf().0);
    let usable_width = u64::from(order.usable_width().0);
    let usable_height = u64::from(order.usable_height().0);
    let mut shelves: Vec<Shelf> = Vec::new();
    // Ancho libre de cada estante, con un kerf de más.
    let mut widths: Vec<u64> = Vec::new();
    let mut sheet_height = FirstFit::new(items.len());
    let mut sheets: Vec<Sheet> = Vec::new();

    for (i, item) in items.iter().enumerate() {
        // Con muchas piezas, una colocación puede agotar el tiempo ella sola.
        if i % 256 == 255 && expired() {
            return Ok(None);
        }
        let found = shelves.iter().enumerate().find_map(|(s, shelf)| {
            [Some(item.flat), item.tall]
                .into_iter()
                .flatten()
                .filter(|f| f.height <= shelf.height && f.width + kerf <= widths[s])
                .min_by_key(|f| f.width)
                .map(|f| (s, f))
        });
        let (shelf, footprint) = found.unwrap_or_else(|| {
            let footprint = item.tall.filter(|_| item.turned).unwrap_or(item.flat);
            let need = footprint.height + kerf;
            let sheet = sheet_height.first(need).unwrap_or_else(|| {
                sheets.push(Sheet::default());
                sheet_height.push(usable_height + kerf);
                sheet_height.len() - 1
            });
            let free = sheet_height.free(sheet);
            shelves.push(Shelf {
                sheet,
                y: usable_height + kerf - free,
                height: footprint.height,
                parts: Vec::new(),
            });
            sheet_height.set(sheet, free - need);
            widths.push(usable_width + kerf);
            (shelves.len() - 1, footprint)
        });
        let offset = usable_width + kerf - widths[shelf];
        put(
            order,
            &mut shelves[shelf],
            &mut sheets,
            item.piece,
            offset,
            footprint,
        )?;
        widths[shelf] -= footprint.width + kerf;
    }

    Ok(Some(Packing { sheets, shelves }))
}

/// Pone una pieza en un estante, a `offset` del margen izquierdo.
fn put(
    order: &Order,
    shelf: &mut Shelf,
    sheets: &mut [Sheet],
    piece: usize,
    offset: u64,
    footprint: Footprint,
) -> Result<(), SolveError> {
    let placements = &mut sheets[shelf.sheet].placements;
    let x = position(order.margins().left, offset)?;
    shelf.parts.push(CutPart {
        start: x,
        end: position(order.margins().left, offset + footprint.width)?,
        node: CutNode::Piece(placements.len()),
    });
    placements.push(Placement {
        piece,
        x,
        y: position(order.margins().bottom, shelf.y)?,
        rotated: footprint.rotated,
    });
    Ok(())
}

/// Coordenada en la plancha de un desplazamiento desde un margen.
///
/// # Errors
///
/// [`SolveError::Overflow`] si no cabe en [`Length`].
pub(crate) fn position(margin: Length, offset: u64) -> Result<Length, SolveError> {
    u32::try_from(offset)
        .ok()
        .and_then(|o| margin.0.checked_add(o))
        .map(Length)
        .ok_or(SolveError::Overflow)
}

/// Una entrada por unidad pedida, de mayor a menor alto y ancho.
pub(crate) fn sorted_items(order: &Order) -> Vec<Item> {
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
                    turned: false,
                });
            }
        }
    }
    // La ordenación es estable: los empates siguen el orden del pedido.
    items.sort_by_key(|i| (Reverse(i.flat.height), Reverse(i.flat.width)));
    items
}
