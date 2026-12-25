use crate::Length;

/// Huecos numerados con capacidad libre; busca el primero con sitio en
/// tiempo logarítmico (árbol de máximos).
pub(crate) struct FirstFit {
    /// Árbol implícito: la raíz es 1 y las hojas empiezan en `leaves`.
    max: Vec<Length>,
    leaves: usize,
    len: usize,
}

impl FirstFit {
    /// Crea la estructura vacía con sitio para `capacity` huecos.
    pub(crate) fn new(capacity: usize) -> Self {
        let leaves = capacity.next_power_of_two();
        Self {
            max: vec![Length::default(); 2 * leaves],
            leaves,
            len: 0,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }

    /// Añade un hueco; no se pueden añadir más que la capacidad.
    pub(crate) fn push(&mut self, free: Length) {
        let i = self.len;
        self.len += 1;
        self.set(i, free);
    }

    pub(crate) fn free(&self, i: usize) -> Length {
        self.max[self.leaves + i]
    }

    pub(crate) fn set(&mut self, i: usize, free: Length) {
        let mut node = self.leaves + i;
        self.max[node] = free;
        while node > 1 {
            node /= 2;
            self.max[node] = self.max[2 * node].max(self.max[2 * node + 1]);
        }
    }

    /// Primer hueco con al menos `need` libre (`need` ≥ 1).
    pub(crate) fn first(&self, need: Length) -> Option<usize> {
        if self.max[1] < need {
            return None;
        }
        let mut node = 1;
        while node < self.leaves {
            node *= 2;
            if self.max[node] < need {
                node += 1;
            }
        }
        Some(node - self.leaves)
    }
}
