//! Pedidos aleatorios y comprobaciones que comparten los tests de cada tipo de
//! corte.

use proptest::prelude::*;
use retall_core::{
    CutDirection, CutNode, CutPart, CutType, Length, Margins, Order, PieceType, Rotation, Sheet,
    Solution,
};

/// Huella `(x, y, ancho, alto)` de cada colocación de una plancha.
pub type Rect = (u32, u32, u32, u32);

pub fn orders(cut: CutType) -> impl Strategy<Value = (u32, u32, Order)> {
    let piece = (1u32..=40, 1u32..=40, 1u32..=5, any::<bool>());
    (
        40u32..=100,
        40u32..=100,
        prop::array::uniform4(0u32..=5),
        0u32..=6,
        prop::collection::vec(piece, 1..12),
    )
        .prop_filter_map("alguna pieza no cabe", move |(w, h, m, kerf, pieces)| {
            let margins = Margins {
                left: Length(m[0]),
                right: Length(m[1]),
                bottom: Length(m[2]),
                top: Length(m[3]),
            };
            let pieces = pieces
                .into_iter()
                .map(|(width, height, quantity, turns)| PieceType {
                    width: Length(width),
                    height: Length(height),
                    quantity,
                    rotation: if turns {
                        Rotation::Quarter
                    } else {
                        Rotation::Fixed
                    },
                })
                .collect();
            let order =
                Order::new(Length(w), Length(h), margins, Length(kerf), cut, pieces).ok()?;
            Some((w, h, order))
        })
}

/// Comprueba R7, R9, R10, R12–R14 y R21; con guillotina, también R15–R20.
pub fn check(width: u32, height: u32, order: &Order, solution: &Solution) {
    let margins = order.margins();
    let kerf = order.kerf().0;
    let mut count = vec![0u32; order.pieces().len()];
    let mut used = 0u64;
    for sheet in solution.sheets() {
        assert!(!sheet.placements.is_empty());
        if order.cut() == CutType::Guillotine2 {
            check_tree(order, sheet);
        }
        let mut rects: Vec<Rect> = Vec::new();
        for p in &sheet.placements {
            let piece = order.pieces()[p.piece];
            assert!(!p.rotated || piece.rotation == Rotation::Quarter);
            let (a, b) = if p.rotated {
                (piece.height.0, piece.width.0)
            } else {
                (piece.width.0, piece.height.0)
            };
            let (x, y) = (p.x.0, p.y.0);
            assert!(x >= margins.left.0 && x + a <= width - margins.right.0);
            assert!(y >= margins.bottom.0 && y + b <= height - margins.top.0);
            for &(ox, oy, oa, ob) in &rects {
                assert!(
                    x + a + kerf <= ox
                        || ox + oa + kerf <= x
                        || y + b + kerf <= oy
                        || oy + ob + kerf <= y
                );
            }
            rects.push((x, y, a, b));
            count[p.piece] += 1;
            used += u64::from(a) * u64::from(b);
        }
    }
    for (piece, n) in order.pieces().iter().zip(count) {
        assert_eq!(piece.quantity, n);
    }
    assert_eq!(solution.used_area().0, used);
    assert_eq!(solution.sheet_count().0 as usize, solution.sheets().len());
    let sheet_area = u64::from(order.usable_width().0) * u64::from(order.usable_height().0);
    assert_eq!(
        solution.available_area().0,
        solution.sheets().len() as u64 * sheet_area
    );
}

/// Huella de la colocación `i` de una plancha.
fn footprint(order: &Order, sheet: &Sheet, i: usize) -> Rect {
    let p = sheet.placements[i];
    let piece = order.pieces()[p.piece];
    let (a, b) = if p.rotated {
        (piece.height.0, piece.width.0)
    } else {
        (piece.width.0, piece.height.0)
    };
    (p.x.0, p.y.0, a, b)
}

/// Comprueba R16 en el eje de los cortes de un nodo que ocupa `[start, end]`.
fn check_parts(parts: &[CutPart], start: u32, end: u32, kerf: u32) {
    assert_eq!(parts.first().map(|p| p.start.0), Some(start));
    for part in parts {
        assert!(part.end > part.start);
    }
    for pair in parts.windows(2) {
        assert_eq!(pair[1].start.0, pair[0].end.0 + kerf);
    }
    assert!(
        parts
            .last()
            .is_some_and(|p| p.end.0 <= end && end - p.end.0 <= kerf)
    );
}

/// Comprueba R15–R20 en el árbol de una plancha.
fn check_tree(order: &Order, sheet: &Sheet) {
    let kerf = order.kerf().0;
    let (left, bottom) = (order.margins().left.0, order.margins().bottom.0);
    let right = left + order.usable_width().0;
    let top = bottom + order.usable_height().0;
    let Some(CutNode::Split {
        cuts: CutDirection::Horizontal,
        parts: strips,
    }) = &sheet.cut_tree
    else {
        panic!("la raíz no tiene cortes horizontales: {:?}", sheet.cut_tree);
    };
    check_parts(strips, bottom, top, kerf);
    let mut leaves = vec![0u32; sheet.placements.len()];
    for strip in strips {
        let (y0, y1) = (strip.start.0, strip.end.0);
        match &strip.node {
            CutNode::Waste => {}
            &CutNode::Piece(i) => {
                let (x, y, a, b) = footprint(order, sheet, i);
                assert_eq!((x, y, y + b), (left, y0, y1));
                assert!(x + a <= right);
                leaves[i] += 1;
            }
            CutNode::Split { cuts, parts } => {
                assert_eq!(*cuts, CutDirection::Vertical);
                assert!(parts.len() >= 2);
                check_parts(parts, left, right, kerf);
                for part in parts {
                    match part.node {
                        CutNode::Waste => {}
                        CutNode::Piece(i) => {
                            let (x, y, a, b) = footprint(order, sheet, i);
                            assert_eq!((x, x + a, y), (part.start.0, part.end.0, y0));
                            assert!(y + b <= y1);
                            leaves[i] += 1;
                        }
                        CutNode::Split { .. } => panic!("tercera etapa"),
                    }
                }
            }
        }
    }
    assert!(leaves.iter().all(|&n| n == 1));
}
