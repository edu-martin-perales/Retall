//! Propiedades de las soluciones con guillotina de 2 etapas sobre pedidos
//! aleatorios (SPEC.md §5, O1).

mod common;

use common::{Rect, check, orders};
use proptest::prelude::*;
use retall_core::{
    Budget, CutDirection, CutNode, CutPart, CutType, Length, Margins, Order, PieceType, Rotation,
    Sheet, solve,
};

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

proptest! {
    #[test]
    fn two_stage_solutions_are_valid_and_deterministic(
        (w, h, order) in orders(CutType::Guillotine2)
    ) {
        let solution = solve(&order, &Budget::iterations(1, 50)).unwrap();
        check(w, h, &order, &solution);
        for sheet in solution.sheets() {
            check_tree(&order, sheet);
        }
        prop_assert_eq!(solution, solve(&order, &Budget::iterations(1, 50)).unwrap());
    }

    #[test]
    fn two_stage_trees_hold_with_any_seed(
        ((w, h, order), seed) in (orders(CutType::Guillotine2), any::<u64>())
    ) {
        let solution = solve(&order, &Budget::iterations(seed, 200)).unwrap();
        check(w, h, &order, &solution);
        for sheet in solution.sheets() {
            check_tree(&order, sheet);
        }
    }
}

/// Con kerf 2 en una plancha de 10 × 10, los sobrantes de 2 los cubre el último
/// corte y los de 3 son desperdicio; una franja con una sola parte es una hoja.
#[test]
fn leftovers_up_to_the_kerf_are_not_waste() {
    let tree = |width, height| {
        let piece = PieceType {
            width: Length(width),
            height: Length(height),
            quantity: 1,
            rotation: Rotation::Fixed,
        };
        let order = Order::new(
            Length(10),
            Length(10),
            Margins::default(),
            Length(2),
            CutType::Guillotine2,
            vec![piece],
        )
        .unwrap();
        solve(&order, &Budget::iterations(1, 50)).unwrap().sheets()[0]
            .cut_tree
            .clone()
            .unwrap()
    };
    let part = |start, end, node| CutPart {
        start: Length(start),
        end: Length(end),
        node,
    };
    let split = |cuts, parts| CutNode::Split { cuts, parts };
    assert_eq!(
        tree(8, 8),
        split(
            CutDirection::Horizontal,
            vec![part(0, 8, CutNode::Piece(0))]
        )
    );
    assert_eq!(
        tree(7, 7),
        split(
            CutDirection::Horizontal,
            vec![
                part(
                    0,
                    7,
                    split(
                        CutDirection::Vertical,
                        vec![part(0, 7, CutNode::Piece(0)), part(9, 10, CutNode::Waste)]
                    )
                ),
                part(9, 10, CutNode::Waste),
            ]
        )
    );
}

/// La heurística de partida junta las dos piezas anchas y necesita dos
/// planchas; la búsqueda reparte una en cada franja y cabe en una.
#[test]
fn search_empties_a_sheet_of_the_shelf_heuristic() {
    let piece = |width, quantity| PieceType {
        width: Length(width),
        height: Length(5),
        quantity,
        rotation: Rotation::Fixed,
    };
    let order = Order::new(
        Length(10),
        Length(10),
        Margins::default(),
        Length(0),
        CutType::Guillotine2,
        vec![piece(4, 2), piece(3, 4)],
    )
    .unwrap();
    let sheets = |n| {
        solve(&order, &Budget::iterations(1, n))
            .unwrap()
            .sheets()
            .len()
    };
    assert_eq!((sheets(0), sheets(100)), (2, 1));
}
