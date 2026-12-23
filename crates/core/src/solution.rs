use crate::Length;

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

/// Una plancha cortada.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sheet {
    /// Piezas de la plancha.
    pub placements: Vec<Placement>,
}

/// Plan de corte de un pedido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solution {
    pub(crate) sheets: Vec<Sheet>,
    pub(crate) used: Area,
    pub(crate) available: Area,
}

impl Solution {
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
