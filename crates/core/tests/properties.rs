//! Propiedades de las soluciones sobre pedidos aleatorios (SPEC.md §5, O1).

use proptest::prelude::*;
use retall_core::{CutType, Length, Margins, Order, PieceType, Rotation, Solution, solve};

/// Huella `(x, y, ancho, alto)` de cada colocación de una plancha.
type Rect = (u32, u32, u32, u32);

fn orders() -> impl Strategy<Value = (u32, u32, Order)> {
    let piece = (1u32..=40, 1u32..=40, 1u32..=5, any::<bool>());
    (
        40u32..=100,
        40u32..=100,
        prop::array::uniform4(0u32..=5),
        0u32..=6,
        prop::collection::vec(piece, 1..12),
    )
        .prop_filter_map("alguna pieza no cabe", |(w, h, m, kerf, pieces)| {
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
            let order = Order::new(
                Length(w),
                Length(h),
                margins,
                Length(kerf),
                CutType::Free,
                pieces,
            )
            .ok()?;
            Some((w, h, order))
        })
}

/// Comprueba R7, R9, R10, R12–R14 y R21.
fn check(width: u32, height: u32, order: &Order, solution: &Solution) {
    let margins = order.margins();
    let kerf = order.kerf().0;
    let mut count = vec![0u32; order.pieces().len()];
    let mut used = 0u64;
    for sheet in solution.sheets() {
        assert!(!sheet.placements.is_empty());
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
    let sheet_area = u64::from(order.usable_width().0) * u64::from(order.usable_height().0);
    assert_eq!(
        solution.available_area().0,
        solution.sheets().len() as u64 * sheet_area
    );
}

proptest! {
    #[test]
    fn free_cut_solutions_are_valid_and_deterministic((w, h, order) in orders()) {
        let solution = solve(&order).unwrap();
        check(w, h, &order, &solution);
        prop_assert_eq!(solution, solve(&order).unwrap());
    }
}
