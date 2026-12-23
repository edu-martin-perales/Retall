/// Huecos numerados con capacidad libre; busca el primero con sitio en
/// tiempo logarítmico (árbol de máximos).
pub(crate) struct FirstFit {
    /// Árbol implícito: la raíz es 1 y las hojas empiezan en `leaves`.
    max: Vec<u64>,
    leaves: usize,
    len: usize,
}

impl FirstFit {
    /// Crea la estructura vacía con sitio para `capacity` huecos.
    pub(crate) fn new(capacity: usize) -> Self {
        let leaves = capacity.next_power_of_two();
        Self {
            max: vec![0; 2 * leaves],
            leaves,
            len: 0,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }

    /// Añade un hueco; no se pueden añadir más que la capacidad.
    pub(crate) fn push(&mut self, free: u64) {
        let i = self.len;
        self.len += 1;
        self.set(i, free);
    }

    pub(crate) fn free(&self, i: usize) -> u64 {
        self.max[self.leaves + i]
    }

    pub(crate) fn set(&mut self, i: usize, free: u64) {
        let mut node = self.leaves + i;
        self.max[node] = free;
        while node > 1 {
            node /= 2;
            self.max[node] = self.max[2 * node].max(self.max[2 * node + 1]);
        }
    }

    /// Primer hueco con al menos `need` libre (`need` ≥ 1).
    pub(crate) fn first(&self, need: u64) -> Option<usize> {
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
