use std::error::Error;
use std::fmt;
use std::ops::{Add, AddAssign, Sub, SubAssign};

use crate::Area;

/// Mayor medida admitida (MAXMED, R2).
pub const MAX_LENGTH: Length = Length(1_000_000);
/// Mayor número de piezas, y de unidades de un tipo (MAXPIEZAS, R2).
pub const MAX_PIECES: u32 = 100_000;

/// Una longitud o posición, en la unidad del pedido.
///
/// Sus operadores dan pánico al desbordar con `overflow-checks`, que este
/// workspace activa; un proyecto externo debe activarlo en su perfil.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Length(pub u32);

impl Length {
    /// Área del rectángulo de `self` × `other`; cabe siempre en [`Area`].
    ///
    /// ```
    /// use retall_core::{Area, Length};
    ///
    /// assert_eq!(Length(40).by(Length(30)), Area(1200));
    /// ```
    #[must_use]
    pub fn by(self, other: Length) -> Area {
        Area(u64::from(self.0) * u64::from(other.0))
    }
}

// Las operaciones no desbordan en silencio: todos los perfiles llevan
// `overflow-checks` (SPEC.md §1.4).
impl Add for Length {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Length {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl AddAssign for Length {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl SubAssign for Length {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

/// Márgenes de la plancha.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Margins {
    /// Lado `x = 0`.
    pub left: Length,
    /// Lado `x = W`.
    pub right: Length,
    /// Lado `y = 0`.
    pub bottom: Length,
    /// Lado `y = H`.
    pub top: Length,
}

/// Tipo de corte del pedido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutType {
    /// Corte libre (no guillotina).
    Free,
    /// Guillotina de 2 etapas.
    Guillotine2,
}

/// Giro admitido por un tipo de pieza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rotation {
    /// No se puede girar.
    Fixed,
    /// Se puede girar 90°.
    Quarter,
}

/// Un tipo de pieza y cuántas unidades se piden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PieceType {
    /// Medida en `x` sin girar.
    pub width: Length,
    /// Medida en `y` sin girar.
    pub height: Length,
    /// Unidades pedidas.
    pub quantity: u32,
    /// Giro admitido.
    pub rotation: Rotation,
}

/// Motivo por el que un pedido no es válido (R2–R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError {
    /// Una medida o cantidad está fuera de rango (R2).
    OutOfRange,
    /// Los márgenes no dejan área útil (R3).
    NoUsableArea,
    /// El tipo de pieza de este índice no cabe en el área útil (R4).
    PieceDoesNotFit(usize),
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange => f.write_str("medida o cantidad fuera de rango (R2)"),
            Self::NoUsableArea => f.write_str("los márgenes no dejan área útil (R3)"),
            Self::PieceDoesNotFit(i) => {
                write!(f, "el tipo de pieza {i} no cabe en el área útil (R4)")
            }
        }
    }
}

impl Error for OrderError {}

/// Un pedido que cumple R2–R4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    margins: Margins,
    kerf: Length,
    cut: CutType,
    pieces: Vec<PieceType>,
    usable_width: Length,
    usable_height: Length,
}

impl Order {
    /// Comprueba y construye un pedido de planchas de `width` × `height`.
    ///
    /// # Errors
    ///
    /// [`OrderError`] si el pedido incumple R2, R3 o R4.
    pub fn new(
        width: Length,
        height: Length,
        margins: Margins,
        kerf: Length,
        cut: CutType,
        pieces: Vec<PieceType>,
    ) -> Result<Self, OrderError> {
        let size = |l: Length| l.0 >= 1 && l <= MAX_LENGTH;
        let gaps = [
            margins.left,
            margins.right,
            margins.bottom,
            margins.top,
            kerf,
        ];
        if !size(width) || !size(height) || gaps.iter().any(|&l| l > MAX_LENGTH) {
            return Err(OrderError::OutOfRange);
        }
        let mut total: u32 = 0;
        for p in &pieces {
            if !size(p.width) || !size(p.height) || !(1..=MAX_PIECES).contains(&p.quantity) {
                return Err(OrderError::OutOfRange);
            }
            total = total
                .checked_add(p.quantity)
                .filter(|&t| t <= MAX_PIECES)
                .ok_or(OrderError::OutOfRange)?;
        }
        let usable = |full: Length, a: Length, b: Length| {
            full.0
                .checked_sub(a.0)
                .and_then(|r| r.checked_sub(b.0))
                .filter(|&r| r >= 1)
                .map(Length)
                .ok_or(OrderError::NoUsableArea)
        };
        let usable_width = usable(width, margins.left, margins.right)?;
        let usable_height = usable(height, margins.bottom, margins.top)?;
        let fits = |w: Length, h: Length| w <= usable_width && h <= usable_height;
        if let Some(i) = pieces.iter().position(|p| {
            !(fits(p.width, p.height) || p.rotation == Rotation::Quarter && fits(p.height, p.width))
        }) {
            return Err(OrderError::PieceDoesNotFit(i));
        }
        Ok(Self {
            margins,
            kerf,
            cut,
            pieces,
            usable_width,
            usable_height,
        })
    }

    /// Márgenes de la plancha.
    #[must_use]
    pub fn margins(&self) -> Margins {
        self.margins
    }

    /// Ancho de corte.
    #[must_use]
    pub fn kerf(&self) -> Length {
        self.kerf
    }

    /// Tipo de corte.
    #[must_use]
    pub fn cut(&self) -> CutType {
        self.cut
    }

    /// Tipos de pieza, en el orden en que se dieron.
    #[must_use]
    pub fn pieces(&self) -> &[PieceType] {
        &self.pieces
    }

    /// Ancho del área útil (Wu).
    #[must_use]
    pub fn usable_width(&self) -> Length {
        self.usable_width
    }

    /// Alto del área útil (Hu).
    #[must_use]
    pub fn usable_height(&self) -> Length {
        self.usable_height
    }
}
