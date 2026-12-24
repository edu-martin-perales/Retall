//! Propiedades de las soluciones de corte libre sobre pedidos aleatorios
//! (SPEC.md §5, O1).

mod common;

use common::{check, orders};
use proptest::prelude::*;
use retall_core::{Budget, CutType, solve};

proptest! {
    #[test]
    fn free_cut_solutions_are_valid_and_deterministic((w, h, order) in orders(CutType::Free)) {
        let solution = solve(&order, &Budget::iterations(1, 50)).unwrap();
        check(w, h, &order, &solution);
        prop_assert!(solution.sheets().iter().all(|s| s.cut_tree.is_none()));
        prop_assert_eq!(solution, solve(&order, &Budget::iterations(1, 50)).unwrap());
    }
}
