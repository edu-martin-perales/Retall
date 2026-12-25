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

/// Con muchas piezas por plancha se queda con los estantes.
#[test]
fn huge_sheets_are_not_searched() {
    let order = order(100, vec![piece(1, 1, 10_001)]).unwrap();
    let solution = solve(&order, &Budget::iterations(1, 10)).unwrap();
    assert_eq!(solution.sheets().len(), 2);
}
