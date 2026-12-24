use crate::{Length, Order, SolveError};

/// Un área, en la unidad del pedido al cuadrado.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Area(pub u64);

/// Una pieza colocada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    /// Índice del tipo en [`Order::pieces`](crate::Order::pieces).
    pub piece: usize,
    /// Esquina inferior izquierda, coordenada `x` en la plancha.
    pub x: Length,
    /// Esquina inferior izquierda, coordenada `y` en la plancha.
    pub y: Length,
    /// Si la pieza va girada 90°.
    pub rotated: bool,
}

/// Orientación de los cortes de un nodo del árbol de corte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutDirection {
    /// Líneas de `y` constante: las partes se suceden en `y`.
    Horizontal,
    /// Líneas de `x` constante: las partes se suceden en `x`.
    Vertical,
}

/// Nodo del árbol de corte de una plancha. La raíz es el área útil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CutNode {
    /// Región dividida por cortes paralelos de lado a lado, separados por el
    /// kerf.
    Split {
        /// Orientación de los cortes.
        cuts: CutDirection,
        /// Partes, en orden creciente de coordenada.
        parts: Vec<CutPart>,
    },
    /// Región de la que sale una pieza: índice en [`Sheet::placements`]. La
    /// pieza se apoya en el inicio de la región.
    Piece(usize),
    /// Región sin pieza.
    Waste,
}

/// Una de las partes en que se divide una región.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutPart {
    /// Inicio en el eje que delimitan los cortes, en coordenadas de la plancha.
    pub start: Length,
    /// Fin en ese eje.
    pub end: Length,
    /// Qué se hace con la parte; en el otro eje ocupa toda la región.
    pub node: CutNode,
}

/// Una plancha cortada.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sheet {
    /// Piezas de la plancha.
    pub placements: Vec<Placement>,
    /// Árbol de corte; solo con guillotina.
    pub cut_tree: Option<CutNode>,
}

/// Plan de corte de un pedido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solution {
    pub(crate) sheets: Vec<Sheet>,
    pub(crate) used: Area,
    pub(crate) available: Area,
}

impl Solution {
    /// Solución con estas planchas; las áreas salen de sus piezas y del pedido.
    ///
    /// # Errors
    ///
    /// [`SolveError::Overflow`] si un área no cabe en [`Area`].
    pub(crate) fn new(order: &Order, sheets: Vec<Sheet>) -> Result<Self, SolveError> {
        let used = sheets
            .iter()
            .flat_map(|s| &s.placements)
            .try_fold(0u64, |used, p| {
                let piece = order.pieces()[p.piece];
                u64::from(piece.width.0)
                    .checked_mul(u64::from(piece.height.0))
                    .and_then(|area| used.checked_add(area))
            })
            .ok_or(SolveError::Overflow)?;
        let available = u64::try_from(sheets.len())
            .ok()
            .and_then(|n| n.checked_mul(u64::from(order.usable_width().0)))
            .and_then(|a| a.checked_mul(u64::from(order.usable_height().0)))
            .ok_or(SolveError::Overflow)?;
        Ok(Self {
            sheets,
            used: Area(used),
            available: Area(available),
        })
    }

    /// Planchas usadas.
    #[must_use]
    pub fn sheets(&self) -> &[Sheet] {
        &self.sheets
    }

    /// Área total de las piezas: numerador del aprovechamiento (R21).
    #[must_use]
    pub fn used_area(&self) -> Area {
        self.used
    }

    /// Área útil de todas las planchas: denominador del aprovechamiento (R21).
    #[must_use]
    pub fn available_area(&self) -> Area {
        self.available
    }
}
