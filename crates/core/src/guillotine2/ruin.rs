//! Destruir y reconstruir sobre los estantes, con las planchas fijas.
//!
//! Se parte de una solución completa y se le quita la plancha menos ocupada:
//! sus piezas quedan pendientes. Una **iteración** saca unos pocos estantes y
//! piezas, intenta recolocarlos junto con las pendientes sin abrir planchas y
//! se queda con el cambio si lo pendiente no pesa más. Cuando no queda nada
//! pendiente, hay una solución con una plancha menos y se repite. A igual área
//! pendiente, el cambio solo se acepta si no reparte más las piezas colocadas.

use std::cmp::Reverse;

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::shelf::{Packing, Shelf, position};
use crate::{
    Area, Budget, CutNode, CutPart, Length, Order, Placement, Rotation, Sheet, SheetCount,
    SolveError,
};

/// Una unidad pedida. Las medidas incluyen un kerf, igual que la plancha, así
/// que algo cabe si la suma de sus medidas no supera la del área útil.
#[derive(Clone, Copy)]
struct Unit {
    piece: usize,
    width: Length,
    height: Length,
    rotatable: bool,
}

/// Una unidad puesta en un estante.
#[derive(Clone, Copy)]
struct Placed {
    unit: usize,
    rotated: bool,
}

#[derive(Default)]
struct Strip {
    sheet: usize,
    /// El de su pieza más alta, con el kerf.
    height: Length,
    /// Suma de los anchos, con sus kerfs.
    width: Length,
    items: Vec<Placed>,
}

impl Clone for Strip {
    fn clone(&self) -> Self {
        Self {
            items: self.items.clone(),
            ..*self
        }
    }

    fn clone_from(&mut self, other: &Self) {
        self.sheet = other.sheet;
        self.height = other.height;
        self.width = other.width;
        self.items.clone_from(&other.items);
    }
}

#[derive(Default)]
struct State {
    strips: Vec<Strip>,
    /// Alto ocupado de cada plancha.
    used: Vec<Length>,
    /// Unidades sin colocar.
    pool: Vec<usize>,
}

impl State {
    fn copy_from(&mut self, other: &Self) {
        self.strips.clone_from(&other.strips);
        self.used.clone_from(&other.used);
        self.pool.clone_from(&other.pool);
    }
}

struct Problem {
    units: Vec<Unit>,
    width: Length,
    height: Length,
}

impl Problem {
    /// Ancho y alto de una unidad en una orientación.
    fn size(&self, p: Placed) -> (Length, Length) {
        let u = self.units[p.unit];
        if p.rotated {
            (u.height, u.width)
        } else {
            (u.width, u.height)
        }
    }

    fn area(&self, unit: usize) -> Area {
        self.units[unit].width.by(self.units[unit].height)
    }

    /// Recalcula las medidas de un estante del que se han sacado piezas.
    fn measure(&self, strip: &mut Strip) {
        let (mut width, mut height) = (Length::default(), Length::default());
        for &p in &strip.items {
            let (w, h) = self.size(p);
            width += w;
            height = height.max(h);
        }
        strip.width = width;
        strip.height = height;
    }

    /// Quita los estantes vacíos y recalcula el alto ocupado de cada plancha.
    fn tidy(&self, state: &mut State) {
        state.strips.retain(|s| !s.items.is_empty());
        state.used.fill(Length::default());
        for strip in &mut state.strips {
            self.measure(strip);
            state.used[strip.sheet] += strip.height;
        }
    }

    /// Pone una unidad donde menos área se pierde, sin abrir planchas. Devuelve
    /// si ha cabido.
    fn insert(&self, state: &mut State, unit: usize, open: u64, rng: &mut ChaCha8Rng) -> bool {
        let u = self.units[unit];
        // (coste, holgura que deja, estante o plancha, girada, es nuevo)
        let mut best: Option<(u64, Length, usize, bool, bool)> = None;
        let turns: &[bool] = if u.rotatable {
            &[false, true]
        } else {
            &[false]
        };
        for &rotated in turns {
            let (w, h) = self.size(Placed { unit, rotated });
            if w > self.width || h > self.height {
                continue;
            }
            for (i, strip) in state.strips.iter().enumerate() {
                if strip.width + w > self.width {
                    continue;
                }
                let cost = if h <= strip.height {
                    (strip.height - h).by(w).0
                } else if state.used[strip.sheet] + (h - strip.height) <= self.height {
                    (h - strip.height).by(strip.width).0
                } else {
                    continue;
                };
                let key = (cost, self.width - strip.width - w);
                if best.is_none_or(|b| key < (b.0, b.1)) && !rng.next_u64().is_multiple_of(64) {
                    best = Some((key.0, key.1, i, rotated, false));
                }
            }
            // Abrir un estante compromete su ancho libre, en la parte `open`/8.
            let cost = h.by(self.width - w).0 / 8 * open + h.by(w).0 / 8;
            for (sheet, &used) in state.used.iter().enumerate() {
                if used + h > self.height {
                    continue;
                }
                let key = (cost, self.height - used - h);
                if best.is_none_or(|b| key < (b.0, b.1)) && !rng.next_u64().is_multiple_of(64) {
                    best = Some((key.0, key.1, sheet, rotated, true));
                }
            }
        }
        let Some((_, _, at, rotated, new)) = best else {
            return false;
        };
        let placed = Placed { unit, rotated };
        let (w, h) = self.size(placed);
        if new {
            state.used[at] += h;
            state.strips.push(Strip {
                sheet: at,
                height: h,
                width: w,
                items: vec![placed],
            });
        } else {
            let strip = &mut state.strips[at];
            if h > strip.height {
                state.used[strip.sheet] += h - strip.height;
                strip.height = h;
            }
            strip.width += w;
            strip.items.push(placed);
        }
        true
    }

    /// Saca estantes y piezas al azar; las unidades van a las pendientes.
    fn ruin(&self, state: &mut State, rng: &mut ChaCha8Rng) {
        let take = |state: &mut State, i: usize| {
            let strip = state.strips.swap_remove(i);
            state.pool.extend(strip.items.iter().map(|p| p.unit));
        };
        // Los estantes de una o dos planchas enteras y algunos sueltos.
        for _ in 0..2 {
            let sheet = below(rng, state.used.len());
            let mut i = 0;
            while i < state.strips.len() {
                if state.strips[i].sheet == sheet {
                    take(state, i);
                } else {
                    i += 1;
                }
            }
        }
        for _ in 0..=below(rng, 7) {
            if !state.strips.is_empty() {
                take(state, below(rng, state.strips.len()));
            }
        }
        for _ in 0..below(rng, 20) {
            if state.strips.is_empty() {
                break;
            }
            let i = below(rng, state.strips.len());
            let items = &mut state.strips[i].items;
            if !items.is_empty() {
                let p = items.swap_remove(below(rng, items.len()));
                state.pool.push(p.unit);
            }
        }
        self.tidy(state);
    }

    /// Recoloca las pendientes en un orden elegido al azar.
    fn recreate(&self, state: &mut State, rng: &mut ChaCha8Rng, expired: &dyn Fn() -> bool) {
        let mut pool = std::mem::take(&mut state.pool);
        match below(rng, 4) {
            0 => pool.sort_by_key(|&u| Reverse((self.units[u].height, self.units[u].width))),
            1 => pool.sort_by_key(|&u| Reverse(self.area(u))),
            2 => pool.sort_by_key(|&u| Reverse((self.units[u].width, self.units[u].height))),
            _ => {
                for i in (1..pool.len()).rev() {
                    pool.swap(i, below(rng, i + 1));
                }
            }
        }
        let open = below(rng, 5) as u64;
        // Con muchas piezas, una reconstrucción puede agotar el tiempo.
        let mut late = false;
        for (i, &unit) in pool.iter().enumerate() {
            late = late || (i % 256 == 255 && expired());
            if late || !self.insert(state, unit, open, rng) {
                state.pool.push(unit);
            }
        }
    }

    /// Área de las piezas de cada plancha.
    fn areas(&self, state: &State) -> Vec<Area> {
        let mut areas = vec![Area::default(); state.used.len()];
        for strip in &state.strips {
            for p in &strip.items {
                areas[strip.sheet] += self.area(p.unit);
            }
        }
        areas
    }

    /// Saca la plancha menos ocupada: sus unidades quedan pendientes.
    fn drop_sheet(&self, state: &mut State) {
        let areas = self.areas(state);
        let Some(victim) = (0..areas.len()).min_by_key(|&i| areas[i]) else {
            return;
        };
        for strip in &mut state.strips {
            if strip.sheet == victim {
                state.pool.extend(strip.items.drain(..).map(|p| p.unit));
            }
        }
        // La última plancha ocupa el hueco.
        let last = state.used.len() - 1;
        for strip in &mut state.strips {
            if strip.sheet == last {
                strip.sheet = victim;
            }
        }
        state.used.pop();
        self.tidy(state);
    }

    /// Área de las pendientes.
    fn pending(&self, state: &State) -> Area {
        state.pool.iter().map(|&u| self.area(u)).sum()
    }

    /// Cuanto mayor, más desigual la ocupación de las planchas (suma de los
    /// cuadrados del área usada), que acerca a vaciar alguna.
    fn concentration(&self, state: &State) -> u128 {
        // Saturar solo desempata peor, con planchas enormes.
        self.areas(state).iter().fold(0u128, |sum, &a| {
            let a = u128::from(a.0);
            sum.saturating_add(a.saturating_mul(a))
        })
    }

    /// Planchas que hacen falta como mínimo por área.
    fn bound(&self, order: &Order) -> Result<SheetCount, SolveError> {
        let sheet = order.usable_width().by(order.usable_height());
        // Las unidades llevan un kerf de más: la cota usa las medidas del pedido.
        let pieces = self.units.iter().map(|u| {
            let p = order.pieces()[u.piece];
            p.width.by(p.height)
        });
        SheetCount::needed(pieces.sum(), sheet).ok_or(SolveError::Overflow)
    }
}

/// Un índice menor que `n` (`n` ≥ 1). Se calcula en 64 bits para que dé lo
/// mismo en todas las plataformas.
fn below(rng: &mut ChaCha8Rng, n: usize) -> usize {
    // El resto es menor que `n`, así que cabe en `usize`.
    (rng.next_u64() % n as u64) as usize
}

/// Unidades del pedido y la solución `start` como estado.
fn read(order: &Order, start: &Packing) -> (Problem, State) {
    let kerf = order.kerf();
    let mut units = Vec::new();
    // Primera unidad aún sin situar de cada tipo de pieza.
    let mut next = Vec::new();
    for (piece, p) in order.pieces().iter().enumerate() {
        next.push(units.len());
        for _ in 0..p.quantity {
            units.push(Unit {
                piece,
                width: p.width + kerf,
                height: p.height + kerf,
                rotatable: p.rotation == Rotation::Quarter && p.width != p.height,
            });
        }
    }
    let problem = Problem {
        units,
        width: order.usable_width() + kerf,
        height: order.usable_height() + kerf,
    };
    let mut state = State {
        used: vec![Length::default(); start.sheets.len()],
        ..State::default()
    };
    for shelf in &start.shelves {
        let mut strip = Strip {
            sheet: shelf.sheet,
            ..Strip::default()
        };
        for part in &shelf.parts {
            if let CutNode::Piece(i) = part.node {
                let p = start.sheets[shelf.sheet].placements[i];
                strip.items.push(Placed {
                    unit: next[p.piece],
                    rotated: p.rotated,
                });
                next[p.piece] += 1;
            }
        }
        state.strips.push(strip);
    }
    problem.tidy(&mut state);
    (problem, state)
}

/// Las planchas y los estantes de un estado sin pendientes.
fn write(order: &Order, problem: &Problem, state: &State) -> Result<Packing, SolveError> {
    let kerf = order.kerf();
    let margins = order.margins();
    let mut sheets: Vec<Sheet> = Vec::new();
    let mut shelves = Vec::new();
    // Los estantes de cada plancha, en el orden del estado. Se reparten de una
    // vez: buscarlos plancha a plancha es cuadrático.
    let mut by_sheet: Vec<Vec<&Strip>> = vec![Vec::new(); state.used.len()];
    for strip in &state.strips {
        by_sheet[strip.sheet].push(strip);
    }
    for strips in by_sheet {
        let mut y = Length::default();
        let mut placements = Vec::new();
        for strip in strips {
            let mut x = Length::default();
            let mut parts = Vec::new();
            for &p in &strip.items {
                let (width, _) = problem.size(p);
                let left = position(margins.left, x)?;
                parts.push(CutPart {
                    start: left,
                    end: position(margins.left, x + width - kerf)?,
                    node: CutNode::Piece(placements.len()),
                });
                placements.push(Placement {
                    piece: problem.units[p.unit].piece,
                    x: left,
                    y: position(margins.bottom, y)?,
                    rotated: p.rotated,
                });
                x += width;
            }
            shelves.push(Shelf {
                sheet: sheets.len(),
                y,
                height: strip.height - kerf,
                parts,
            });
            y += strip.height;
        }
        // Una plancha que se ha quedado vacía no se usa.
        if !placements.is_empty() {
            sheets.push(Sheet {
                placements,
                ..Sheet::default()
            });
        }
    }
    Ok(Packing { sheets, shelves })
}

/// Si la solución completa `new` debe sustituir a la guardada: no usa más
/// planchas, sin contar las vacías.
fn replaces(new: &State, saved: &State) -> bool {
    let occupied =
        |s: &State| SheetCount::of(s.used.iter().filter(|&&u| u > Length::default()).count());
    occupied(new) <= occupied(saved)
}

/// Parte de `start` y devuelve lo mejor que encuentra dentro del presupuesto;
/// nunca usa más planchas. Para antes si llega a la cota de área.
///
/// # Errors
///
/// [`SolveError::Overflow`] si una magnitud no cabe en su tipo.
pub(super) fn improve(
    order: &Order,
    start: Packing,
    budget: &Budget<'_>,
) -> Result<Packing, SolveError> {
    let (problem, mut current) = read(order, &start);
    let bound = problem.bound(order)?;
    let mut best = State::default();
    let mut found = false;
    let mut candidate = State::default();
    let mut rng = ChaCha8Rng::seed_from_u64(budget.seed);
    for _ in 0..budget.iterations {
        if (budget.expired)() {
            break;
        }
        if current.pool.is_empty() {
            let count = SheetCount::of(current.used.len()).ok_or(SolveError::Overflow)?;
            if count <= bound || count < SheetCount(2) {
                break;
            }
            problem.drop_sheet(&mut current);
        }
        candidate.copy_from(&current);
        problem.ruin(&mut candidate, &mut rng);
        problem.recreate(&mut candidate, &mut rng, budget.expired);
        let (new, old) = (problem.pending(&candidate), problem.pending(&current));
        if new < old
            || (new == old && problem.concentration(&candidate) >= problem.concentration(&current))
        {
            std::mem::swap(&mut current, &mut candidate);
        }
        // La primera que se completa mejora a `start`: tiene una plancha menos.
        if current.pool.is_empty() && (!found || replaces(&current, &best)) {
            best.copy_from(&current);
            found = true;
        }
    }
    if found {
        write(order, &problem, &best)
    } else {
        Ok(start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_solution_with_more_sheets_does_not_replace_the_saved_one() {
        let state = |used: &[u32]| State {
            used: used.iter().map(|&u| Length(u)).collect(),
            ..State::default()
        };
        let saved = state(&[5, 0, 7]);
        assert!(!replaces(&state(&[5, 1, 7]), &saved));
        assert!(replaces(&state(&[9, 9]), &saved));
        // Las planchas vacías no cuentan.
        assert!(replaces(&state(&[0, 3, 0, 4]), &saved));
        assert!(replaces(&state(&[3, 0]), &saved));
    }
}
