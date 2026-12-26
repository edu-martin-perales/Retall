//! Solver del corte libre: parte de la heurística por estantes y la mejora
//! destruyendo y reconstruyendo, con rectángulos libres máximos.
//!
//! Con una solución completa se quita una plancha y sus piezas quedan
//! pendientes. Cada **iteración** vacía parte de unas pocas planchas y vuelve a
//! colocar esas piezas y las pendientes, sin abrir planchas nuevas; se conserva
//! si no aumenta lo pendiente. Cuando no queda nada pendiente, hay una solución
//! con una plancha menos.

mod rects;

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::shelf;
use crate::{
    Area, Budget, Length, Order, Placement, Rotation, Sheet, SheetCount, Solution, SolveError,
};
use rects::{Bin, Placed, Rule, Size};

/// Una unidad pedida. Las medidas llevan un kerf de más, como las de la
/// plancha: así dos piezas que se tocan quedan separadas por el kerf.
#[derive(Clone, Copy)]
struct Item {
    piece: usize,
    size: Size,
    turnable: bool,
}

impl Item {
    fn area(&self) -> Area {
        self.size.area()
    }
}

/// Con más piezas que estas en una plancha no se busca: mantener sus huecos
/// tarda demasiado sin mirar el reloj.
const MAX_PIECES_PER_SHEET: usize = 500;

/// Resuelve un pedido de corte libre. Con un presupuesto de iteraciones, el resultado es determinista.
///
/// # Errors
///
/// [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub(crate) fn solve(order: &Order, budget: &Budget<'_>) -> Result<Solution, SolveError> {
    let start = shelf::pack(order)?.sheets;
    if start
        .iter()
        .any(|s| s.placements.len() > MAX_PIECES_PER_SHEET)
    {
        return Solution::new(order, start);
    }
    let kerf = order.kerf();
    let sheet = Size {
        width: order.usable_width() + kerf,
        height: order.usable_height() + kerf,
    };
    let mut items = Vec::new();
    // Siguiente unidad sin colocar de cada tipo.
    let mut next = Vec::new();
    for (piece, p) in order.pieces().iter().enumerate() {
        next.push(items.len());
        let item = Item {
            piece,
            size: Size {
                width: p.width + kerf,
                height: p.height + kerf,
            },
            turnable: p.rotation == Rotation::Quarter && p.width != p.height,
        };
        items.extend((0..p.quantity).map(|_| item));
    }
    let left = order.margins().left;
    let bottom = order.margins().bottom;
    let mut bins = Vec::with_capacity(start.len());
    for shelf_sheet in &start {
        let mut placed = Vec::with_capacity(shelf_sheet.placements.len());
        for p in &shelf_sheet.placements {
            placed.push(Placed {
                item: next[p.piece],
                x: p.x - left,
                y: p.y - bottom,
                size: oriented(items[next[p.piece]].size, p.rotated),
                rotated: p.rotated,
            });
            next[p.piece] += 1;
        }
        bins.push(Bin::new(sheet, placed));
    }

    let best = Search {
        items,
        sheet,
        bins,
        pool: Vec::new(),
    }
    .run(budget);

    let mut sheets = Vec::with_capacity(best.len());
    for bin in best {
        let mut placements = Vec::with_capacity(bin.len());
        for p in bin {
            placements.push(Placement {
                piece: p.piece,
                x: shelf::position(order.margins().left, p.x)?,
                y: shelf::position(order.margins().bottom, p.y)?,
                rotated: p.rotated,
            });
        }
        sheets.push(Sheet {
            placements,
            cut_tree: None,
        });
    }
    Solution::new(order, sheets)
}

fn oriented(size: Size, rotated: bool) -> Size {
    if rotated {
        Size {
            width: size.height,
            height: size.width,
        }
    } else {
        size
    }
}

/// Una pieza de una solución completa.
struct Done {
    piece: usize,
    x: Length,
    y: Length,
    rotated: bool,
}

/// Solución en construcción.
struct Search {
    items: Vec<Item>,
    sheet: Size,
    bins: Vec<Bin>,
    /// Piezas pendientes de colocar.
    pool: Vec<usize>,
}

impl Search {
    /// La solución completa con menos planchas que encuentra.
    fn run(mut self, budget: &Budget<'_>) -> Vec<Vec<Done>> {
        let mut rng = ChaCha8Rng::seed_from_u64(budget.seed);
        let mut best = self.snapshot();
        let area = self.items.iter().map(Item::area).sum();
        // Si la cota no cupiera, cero no corta la búsqueda antes de tiempo.
        let bound = SheetCount::needed(area, self.sheet.area()).unwrap_or_default();
        let mut journal = Vec::new();
        let mut previous_pool = Vec::new();
        for _ in 0..budget.iterations {
            if (budget.expired)() {
                break;
            }
            if self.pool.is_empty() {
                self.keep(&mut best);
                if SheetCount::of(best.len()).is_some_and(|n| n <= bound) {
                    break;
                }
                self.drop_bin(&mut rng);
            }
            previous_pool.clone_from(&self.pool);
            journal.clear();
            self.ruin_and_recreate(&mut rng, &mut journal);
            if self.area_of(&self.pool) > self.area_of(&previous_pool) {
                for (b, bin) in journal.drain(..).rev() {
                    self.bins[b] = bin;
                }
                self.pool.clone_from(&previous_pool);
            }
        }
        if self.pool.is_empty() {
            self.keep(&mut best);
        }
        best
    }

    /// Guarda la solución actual en `best` si no usa más planchas.
    fn keep(&self, best: &mut Vec<Vec<Done>>) {
        // `snapshot` no incluye las planchas vacías.
        let now = self.snapshot();
        if SheetCount::of(now.len()) <= SheetCount::of(best.len()) {
            *best = now;
        }
    }

    fn snapshot(&self) -> Vec<Vec<Done>> {
        self.bins
            .iter()
            .filter(|b| !b.placed.is_empty())
            .map(|b| {
                b.placed
                    .iter()
                    .map(|p| Done {
                        piece: self.items[p.item].piece,
                        x: p.x,
                        y: p.y,
                        rotated: p.rotated,
                    })
                    .collect()
            })
            .collect()
    }

    fn area_of(&self, pool: &[usize]) -> Area {
        pool.iter().map(|&i| self.items[i].area()).sum()
    }

    /// Quita la plancha menos ocupada de unas pocas al azar.
    fn drop_bin(&mut self, rng: &mut ChaCha8Rng) {
        if self.bins.is_empty() {
            return;
        }
        let mut chosen = below(rng, self.bins.len());
        for _ in 0..3 {
            let other = below(rng, self.bins.len());
            if self.bins[other].used < self.bins[chosen].used {
                chosen = other;
            }
        }
        let bin = self.bins.swap_remove(chosen);
        self.pool.extend(bin.placed.iter().map(|p| p.item));
    }

    /// Vacía parte de unas planchas y recoloca lo pendiente. Guarda en
    /// `journal` las planchas que cambia, como estaban.
    fn ruin_and_recreate(&mut self, rng: &mut ChaCha8Rng, journal: &mut Vec<(usize, Bin)>) {
        if self.bins.is_empty() {
            return;
        }
        for _ in 0..=2 + below(rng, 5) {
            let b = {
                let a = below(rng, self.bins.len());
                let c = below(rng, self.bins.len());
                if self.bins[c].used < self.bins[a].used {
                    c
                } else {
                    a
                }
            };
            journal.push((b, self.bins[b].clone()));
            let bin = &mut self.bins[b];
            let mode = below(rng, 4);
            // Una línea al azar: se quita lo que queda a un lado.
            let cut_x = below_length(rng, self.sheet.width);
            let cut_y = below_length(rng, self.sheet.height);
            let pool = &mut self.pool;
            let before = bin.placed.len();
            bin.placed.retain(|p| {
                let remove = match mode {
                    1 => p.x + p.size.width > cut_x,
                    2 => p.y + p.size.height > cut_y,
                    // 0 y 3: la plancha entera.
                    _ => true,
                };
                if remove {
                    pool.push(p.item);
                }
                !remove
            });
            if bin.placed.len() != before {
                bin.rebuild(self.sheet);
            }
        }
        self.recreate(rng, journal);
    }

    fn recreate(&mut self, rng: &mut ChaCha8Rng, journal: &mut Vec<(usize, Bin)>) {
        let by = below(rng, 2);
        let mut pending: Vec<(u64, usize)> = std::mem::take(&mut self.pool)
            .into_iter()
            .map(|i| {
                let size = self.items[i].size;
                let key = match by {
                    0 => size.area().0,
                    _ => u64::from(size.width.max(size.height).0),
                };
                // Ruido de hasta un 30 % para no repetir siempre el orden.
                let noise = 85 + below64(rng, 31);
                // La clave no pasa de 2⁴², así que el producto cabe.
                (key * noise, i)
            })
            .collect();
        pending.sort_unstable_by(|a, b| b.cmp(a));
        let rule = match below(rng, 3) {
            1 => Rule::ShortSide,
            _ => Rule::Area,
        };
        for (_, i) in pending {
            let item = self.items[i];
            let mut found: Option<(usize, rects::Fit)> = None;
            for (b, bin) in self.bins.iter().enumerate() {
                let fit = bin.fit(item.size, item.turnable, rule);
                if let Some(fit) = fit
                    && found.is_none_or(|(_, f)| fit.score < f.score)
                {
                    found = Some((b, fit));
                }
            }
            if let Some((b, fit)) = found {
                if !journal.iter().any(|(j, _)| *j == b) {
                    journal.push((b, self.bins[b].clone()));
                }
                self.bins[b].put(Placed {
                    item: i,
                    x: fit.x,
                    y: fit.y,
                    size: oriented(item.size, fit.rotated),
                    rotated: fit.rotated,
                });
            } else {
                self.pool.push(i);
            }
        }
    }
}

/// Un índice menor que `n` (`n` ≥ 1), el mismo en todas las plataformas.
fn below(rng: &mut ChaCha8Rng, n: usize) -> usize {
    // El resto es menor que `n`, así que cabe en `usize`.
    below64(rng, n as u64) as usize
}

/// Una longitud menor que `n` (`n` ≥ 1).
fn below_length(rng: &mut ChaCha8Rng, n: Length) -> Length {
    // El resto es menor que `n`, así que cabe en `u32`.
    Length(below64(rng, u64::from(n.0)) as u32)
}

fn below64(rng: &mut ChaCha8Rng, n: u64) -> u64 {
    rng.next_u64() % n
}
