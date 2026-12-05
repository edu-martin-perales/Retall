//! Comprobación geométrica mínima (R12–R14) para etiquetar los casos que
//! mueven piezas. No es un validador: solo decide qué perturbaciones del
//! generador producen el código que buscan.

use crate::modelo::{Pedido, Solucion, huella};

/// Primera regla de R12, R13 y R14 que falla, en ese orden y en todas las
/// planchas. Ignora las colocaciones cuyo tipo no existe.
pub fn primera(p: &Pedido, s: &Solucion) -> Option<u8> {
    let [x0, x1, y0, y1] = p.util().map(i128::from);
    let k = i128::from(p.kerf);
    let hs: Vec<Vec<[i128; 4]>> = s
        .planchas
        .iter()
        .map(|pl| {
            pl.coloc
                .iter()
                .filter_map(|c| {
                    let (a, b) = huella(p, c)?;
                    let (x, y) = (i128::from(c.x), i128::from(c.y));
                    Some([x, x + i128::from(a), y, y + i128::from(b)])
                })
                .collect()
        })
        .collect();
    if hs
        .iter()
        .flatten()
        .any(|h| h[0] < x0 || h[1] > x1 || h[2] < y0 || h[3] > y1)
    {
        return Some(12);
    }
    let pares = |sep: i128| {
        hs.iter().any(|pl| {
            pl.iter().enumerate().any(|(i, p)| {
                pl.iter().skip(i + 1).any(|q| {
                    !(p[1] + sep <= q[0]
                        || q[1] + sep <= p[0]
                        || p[3] + sep <= q[2]
                        || q[3] + sep <= p[2])
                })
            })
        })
    };
    if pares(0) {
        return Some(13);
    }
    if pares(k) {
        return Some(14);
    }
    None
}
