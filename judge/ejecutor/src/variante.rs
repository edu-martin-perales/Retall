//! Las 4 variantes evaluadas (SPEC.md §2.3) y su pedido (FORMATO.md §2.3).

use datos::referencias;

/// Variante: tipo de corte × rotación.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Variante {
    /// Corte libre, rotación fija.
    LibreFija,
    /// Corte libre, giro de 90°.
    Libre90,
    /// Guillotina de 2 etapas, rotación fija.
    G2Fija,
    /// Guillotina de 2 etapas, giro de 90°.
    G290,
}

impl Variante {
    /// Las 4 variantes, en el orden de los informes.
    pub const TODAS: [Self; 4] = [Self::LibreFija, Self::Libre90, Self::G2Fija, Self::G290];

    /// Nombre en los `id` de pedido y en los informes (FORMATO.md §2.3).
    #[must_use]
    pub fn nombre(self) -> &'static str {
        match self {
            Self::LibreFija => "libre-fija",
            Self::Libre90 => "libre-90",
            Self::G2Fija => "g2-fija",
            Self::G290 => "g2-90",
        }
    }

    /// Lee un nombre de [`Variante::nombre`].
    #[must_use]
    pub fn leer(s: &str) -> Option<Self> {
        Self::TODAS.into_iter().find(|v| v.nombre() == s)
    }

    /// Valor del campo `corte` del pedido.
    #[must_use]
    pub fn corte(self) -> &'static str {
        match self {
            Self::LibreFija | Self::Libre90 => "libre",
            Self::G2Fija | Self::G290 => "g2",
        }
    }

    /// Valor del campo `giro` de cada pieza del pedido.
    #[must_use]
    pub fn giro(self) -> &'static str {
        match self {
            Self::LibreFija | Self::G2Fija => "fija",
            Self::Libre90 | Self::G290 => "giro90",
        }
    }

    /// Posición en [`Variante::TODAS`] (0–3).
    #[must_use]
    pub fn indice(self) -> u64 {
        match self {
            Self::LibreFija => 0,
            Self::Libre90 => 1,
            Self::G2Fija => 2,
            Self::G290 => 3,
        }
    }

    /// Variante de `judge/datos` con valores publicados, si la hay (SPEC.md §2.4).
    #[must_use]
    pub fn referencia(self) -> Option<referencias::Variante> {
        match self {
            Self::LibreFija => Some(referencias::Variante::LibreFija),
            Self::G2Fija => Some(referencias::Variante::G2Fija),
            Self::Libre90 | Self::G290 => None,
        }
    }

    /// Para g2, el problema libre con la misma rotación, cuyo L_g sirve de
    /// cota relajada (SPEC.md §2.4, «Gap frente a cota relajada»).
    #[must_use]
    pub fn libre_misma_rotacion(self) -> Option<Self> {
        match self {
            Self::G2Fija => Some(Self::LibreFija),
            Self::G290 => Some(Self::Libre90),
            Self::LibreFija | Self::Libre90 => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Variante;

    #[test]
    fn nombres_ida_y_vuelta() {
        for v in Variante::TODAS {
            assert_eq!(Variante::leer(v.nombre()), Some(v));
        }
        assert_eq!(Variante::leer("g3"), None);
    }
}
