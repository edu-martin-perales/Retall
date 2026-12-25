//! Una plancha con sus piezas y sus rectángulos libres máximos.

/// Medidas de un rectángulo. Ninguna pasa de la longitud máxima más el kerf,
/// así que sus sumas y productos caben en `u64`.
#[derive(Clone, Copy)]
pub(super) struct Size {
    pub(super) width: u64,
    pub(super) height: u64,
}

impl Size {
    pub(super) fn area(self) -> u64 {
        self.width * self.height
    }
}

/// Una pieza en la plancha, con sus medidas ya orientadas.
#[derive(Clone, Copy)]
pub(super) struct Placed {
    pub(super) item: usize,
    pub(super) x: u64,
    pub(super) y: u64,
    pub(super) size: Size,
    pub(super) rotated: bool,
}

/// Rectángulo libre, por sus bordes.
#[derive(Clone, Copy)]
struct Rect {
    x0: u64,
    y0: u64,
    x1: u64,
    y1: u64,
}

impl Rect {
    fn contains(&self, o: &Rect) -> bool {
        self.x0 <= o.x0 && self.y0 <= o.y0 && self.x1 >= o.x1 && self.y1 >= o.y1
    }
}

/// Criterio para elegir el hueco de una pieza.
#[derive(Clone, Copy)]
pub(super) enum Rule {
    /// El de menos área sobrante.
    Area,
    /// El de menos sobrante en el lado más ajustado.
    ShortSide,
    /// El más bajo y, a igualdad, el más a la izquierda.
    BottomLeft,
}

/// Un sitio para una pieza; cuanto menor `score`, mejor.
#[derive(Clone, Copy)]
pub(super) struct Fit {
    pub(super) score: (u64, u64),
    pub(super) x: u64,
    pub(super) y: u64,
    pub(super) rotated: bool,
}

/// Una plancha.
#[derive(Clone)]
pub(super) struct Bin {
    pub(super) placed: Vec<Placed>,
    /// Área ocupada.
    pub(super) used: u64,
    /// Todos los rectángulos libres que no caben dentro de otro.
    free: Vec<Rect>,
}

impl Bin {
    pub(super) fn new(sheet: Size, placed: Vec<Placed>) -> Self {
        let mut bin = Self {
            placed,
            used: 0,
            free: Vec::new(),
        };
        bin.rebuild(sheet);
        bin
    }

    /// Recalcula los huecos a partir de las piezas.
    pub(super) fn rebuild(&mut self, sheet: Size) {
        self.free.clear();
        self.free.push(Rect {
            x0: 0,
            y0: 0,
            x1: sheet.width,
            y1: sheet.height,
        });
        self.used = 0;
        for i in 0..self.placed.len() {
            let p = self.placed[i];
            self.occupy(p);
        }
    }

    pub(super) fn put(&mut self, p: Placed) {
        self.occupy(p);
        self.placed.push(p);
    }

    fn occupy(&mut self, p: Placed) {
        self.used += p.size.area();
        let taken = Rect {
            x0: p.x,
            y0: p.y,
            x1: p.x + p.size.width,
            y1: p.y + p.size.height,
        };
        let mut pieces = Vec::new();
        self.free.retain(|f| {
            let overlaps = taken.x0 < f.x1 && taken.x1 > f.x0 && taken.y0 < f.y1 && taken.y1 > f.y0;
            if overlaps {
                if taken.x0 > f.x0 {
                    pieces.push(Rect { x1: taken.x0, ..*f });
                }
                if taken.x1 < f.x1 {
                    pieces.push(Rect { x0: taken.x1, ..*f });
                }
                if taken.y0 > f.y0 {
                    pieces.push(Rect { y1: taken.y0, ..*f });
                }
                if taken.y1 < f.y1 {
                    pieces.push(Rect { y0: taken.y1, ..*f });
                }
            }
            !overlaps
        });
        // Los que se conservan no caben unos en otros; solo hay que filtrar
        // los trozos nuevos.
        let kept = self.free.len();
        for (i, r) in pieces.iter().enumerate() {
            let covered = self.free[..kept].iter().any(|f| f.contains(r))
                || pieces
                    .iter()
                    .enumerate()
                    .any(|(j, o)| j != i && o.contains(r) && (j < i || !r.contains(o)));
            if !covered {
                self.free.push(*r);
            }
        }
    }

    /// El mejor sitio de la plancha para una pieza, si cabe.
    pub(super) fn fit(&self, size: Size, turnable: bool, rule: Rule) -> Option<Fit> {
        let turned = turnable.then_some((
            Size {
                width: size.height,
                height: size.width,
            },
            true,
        ));
        let mut best: Option<Fit> = None;
        for (s, rotated) in [Some((size, false)), turned].into_iter().flatten() {
            for f in &self.free {
                let (w, h) = (f.x1 - f.x0, f.y1 - f.y0);
                if s.width > w || s.height > h {
                    continue;
                }
                let short = (w - s.width).min(h - s.height);
                let score = match rule {
                    Rule::Area => (w * h - s.area(), short),
                    Rule::ShortSide => (short, (w - s.width).max(h - s.height)),
                    Rule::BottomLeft => (f.y0 + s.height, f.x0),
                };
                if best.is_none_or(|b| score < b.score) {
                    best = Some(Fit {
                        score,
                        x: f.x0,
                        y: f.y0,
                        rotated,
                    });
                }
            }
        }
        best
    }
}
