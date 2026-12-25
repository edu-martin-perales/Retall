//! Propiedades de las soluciones de corte libre sobre pedidos aleatorios
//! (SPEC.md §5, O1).

mod common;

use common::{check, orders};
use proptest::prelude::*;
use retall_core::{
    Budget, CutType, Length, Margins, Order, OrderError, PieceType, Rotation, solve,
};

proptest! {
    #[test]
    fn free_cut_solutions_are_valid_and_deterministic((w, h, order) in orders(CutType::Free)) {
        let solution = solve(&order, &Budget::iterations(1, 50)).unwrap();
        check(w, h, &order, &solution);
        prop_assert!(solution.sheets().iter().all(|s| s.cut_tree.is_none()));
        prop_assert_eq!(solution, solve(&order, &Budget::iterations(1, 50)).unwrap());
    }
}

fn piece(width: u32, height: u32, quantity: u32) -> PieceType {
    PieceType {
        width: Length(width),
        height: Length(height),
        quantity,
        rotation: Rotation::Fixed,
    }
}

fn order(side: u32, pieces: Vec<PieceType>) -> Result<Order, OrderError> {
    let margins = Margins {
        left: Length(0),
        right: Length(0),
        bottom: Length(0),
        top: Length(0),
    };
    let side = Length(side);
    Order::new(side, side, margins, Length(0), CutType::Free, pieces)
}

/// Caben en una plancha, pero no por estantes.
#[test]
fn search_finds_a_layout_without_shelves() {
    let order = order(10, vec![piece(4, 10, 1), piece(6, 6, 1), piece(6, 4, 1)]).unwrap();
    let start = solve(&order, &Budget::iterations(1, 0)).unwrap();
    let found = solve(&order, &Budget::iterations(1, 200)).unwrap();
    assert_eq!(start.sheets().len(), 2);
    assert_eq!(found.sheets().len(), 1);
    check(10, 10, &order, &found);
}

/// Dos piezas grandes dejan un hueco de 600 × 400 que los estantes no usan y
/// en el que caben `n` piezas de `side` × `side`.
fn hole_beside_two_shelves(side: u32, n: u32) -> Result<Order, OrderError> {
    let pieces = vec![
        piece(400, 1000, 1),
        piece(600, 600, 1),
        piece(side, side, n),
    ];
    order(1000, pieces)
}

/// Con muchas piezas por plancha se queda con los estantes, aunque buscar
/// ahorraría una plancha.
#[test]
fn huge_sheets_are_not_searched() {
    // Con pocas piezas, la búsqueda llena el hueco y ahorra la plancha.
    let few = hole_beside_two_shelves(100, 24).unwrap();
    let sheets = |n| {
        solve(&few, &Budget::iterations(1, n))
            .unwrap()
            .sheets()
            .len()
    };
    assert_eq!((sheets(0), sheets(200)), (2, 1));

    let many = hole_beside_two_shelves(20, 600).unwrap();
    let start = solve(&many, &Budget::iterations(1, 0)).unwrap();
    assert_eq!(start.sheets().len(), 2);
    assert!(start.sheets()[1].placements.len() > 500);
    assert_eq!(start, solve(&many, &Budget::iterations(1, 200)).unwrap());
}
