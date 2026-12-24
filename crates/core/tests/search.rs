//! Propiedades de la búsqueda que valen para los dos tipos de corte.

mod common;

use common::{check, orders};
use proptest::prelude::*;
use retall_core::{Budget, CutType, solve};

fn cuts() -> impl Strategy<Value = CutType> {
    prop_oneof![Just(CutType::Free), Just(CutType::Guillotine2)]
}

proptest! {
    #[test]
    fn searching_is_valid_deterministic_and_never_worse(
        ((w, h, order), seed) in (cuts().prop_flat_map(orders), any::<u64>())
    ) {
        let start = solve(&order, &Budget::iterations(seed, 0)).unwrap();
        let found = solve(&order, &Budget::iterations(seed, 200)).unwrap();
        check(w, h, &order, &found);
        prop_assert!(found.sheets().len() <= start.sheets().len());
        prop_assert_eq!(&found, &solve(&order, &Budget::iterations(seed, 200)).unwrap());
        // Con el tiempo agotado queda la solución de partida.
        let expired = Budget { seed, iterations: u64::MAX, expired: &|| true };
        prop_assert_eq!(start, solve(&order, &expired).unwrap());
    }
}
