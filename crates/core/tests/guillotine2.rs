//! Propiedades de las soluciones con guillotina de 2 etapas sobre pedidos
//! aleatorios (SPEC.md §5, O1).

mod common;

use common::{check, orders};
use proptest::prelude::*;
use retall_core::{
    Budget, CutDirection, CutNode, CutPart, CutType, Length, Margins, Order, PieceType, Rotation,
    solve,
};

proptest! {
    #[test]
    fn two_stage_solutions_are_valid_and_deterministic(
        (w, h, order) in orders(CutType::Guillotine2)
    ) {
        let solution = solve(&order, &Budget::iterations(1, 50)).unwrap();
        check(w, h, &order, &solution);
        prop_assert_eq!(solution, solve(&order, &Budget::iterations(1, 50)).unwrap());
    }

    #[test]
    fn two_stage_trees_hold_with_any_seed(
        ((w, h, order), seed) in (orders(CutType::Guillotine2), any::<u64>())
    ) {
        let solution = solve(&order, &Budget::iterations(seed, 200)).unwrap();
        check(w, h, &order, &solution);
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
