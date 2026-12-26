//! Propiedades de la búsqueda que valen para los dos tipos de corte.

mod common;

use std::cell::Cell;

use common::{check, orders};
use proptest::prelude::*;
use retall_core::{
    Budget, CutType, Length, MAX_LENGTH, MAX_PIECES, Margins, Order, OrderError, PieceType,
    Rotation, solve,
};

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

/// Una medida entre 1 y `max`, con los extremos más a menudo.
fn length(max: u32) -> impl Strategy<Value = u32> {
    prop_oneof![1..=max, Just(max), 1..=max.min(100)]
}

/// Un margen o un kerf entre 0 y `max`.
fn gap(max: u32) -> impl Strategy<Value = u32> {
    prop_oneof![Just(0), 0..=max, 0..=max.min(100)]
}

/// Una plancha de lado `full`: el lado, los dos márgenes y lo que queda útil.
fn side() -> impl Strategy<Value = (u32, u32, u32, u32)> {
    length(MAX_LENGTH.0)
        .prop_flat_map(|full| (Just(full), gap(full - 1)))
        .prop_flat_map(|(full, a)| (Just(full), Just(a), gap(full - 1 - a)))
        .prop_map(|(full, a, b)| (full, a, b, full - a - b))
}

/// Pedidos con medidas, márgenes y kerf en todo su rango.
fn wide_orders() -> impl Strategy<Value = (u32, u32, Result<Order, OrderError>)> {
    (cuts(), side(), side(), gap(MAX_LENGTH.0)).prop_flat_map(|(cut, x, y, kerf)| {
        let piece = (length(x.3), length(y.3), 1u32..=20, any::<bool>());
        prop::collection::vec(piece, 1..12).prop_map(move |pieces| {
            let margins = Margins {
                left: Length(x.1),
                right: Length(x.2),
                bottom: Length(y.1),
                top: Length(y.2),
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
            let order = Order::new(Length(x.0), Length(y.0), margins, Length(kerf), cut, pieces);
            (x.0, y.0, order)
        })
    })
}

proptest! {
    #[test]
    fn any_length_is_valid(((w, h, order), seed) in (wide_orders(), any::<u64>())) {
        let order = order.unwrap();
        check(w, h, &order, &solve(&order, &Budget::iterations(seed, 50)).unwrap());
    }

    /// El tiempo se agota en la consulta `k` del reloj, a mitad de búsqueda.
    #[test]
    fn stopping_at_any_point_is_valid_and_never_worse(
        ((w, h, order), seed, k) in (
            cuts().prop_flat_map(orders),
            any::<u64>(),
            1u32..=500,
        )
    ) {
        let start = solve(&order, &Budget::iterations(seed, 0)).unwrap();
        let calls = Cell::new(0u32);
        let expired = || {
            calls.set(calls.get().saturating_add(1));
            calls.get() >= k
        };
        let budget = Budget { seed, iterations: u64::MAX, expired: &expired };
        let found = solve(&order, &budget).unwrap();
        check(w, h, &order, &found);
        prop_assert!(found.sheets().len() <= start.sheets().len());
    }
}

/// El máximo de piezas, repartidas en muchas planchas.
#[test]
fn the_most_pieces_are_valid() {
    let (width, height) = (1000, 1000);
    for cut in [CutType::Free, CutType::Guillotine2] {
        let sides = [(130, 90), (90, 130), (170, 110), (60, 70)];
        let pieces = sides
            .into_iter()
            .map(|(w, h)| PieceType {
                width: Length(w),
                height: Length(h),
                quantity: MAX_PIECES / 4,
                rotation: Rotation::Quarter,
            })
            .collect();
        let order = Order::new(
            Length(width),
            Length(height),
            Margins::default(),
            Length(3),
            cut,
            pieces,
        )
        .unwrap();
        let solution = solve(&order, &Budget::iterations(1, 5)).unwrap();
        assert!(solution.sheets().len() > 500);
        check(width, height, &order, &solution);
    }
}

/// La mejor solución encontrada no se cambia por otra con más planchas.
#[test]
fn more_iterations_never_add_sheets() {
    let pieces: Vec<PieceType> = [(4, 10), (6, 6), (6, 3)]
        .into_iter()
        .map(|(width, height)| PieceType {
            width: Length(width),
            height: Length(height),
            quantity: 9,
            rotation: Rotation::Fixed,
        })
        .collect();
    for cut in [CutType::Free, CutType::Guillotine2] {
        let order = Order::new(
            Length(10),
            Length(10),
            Margins::default(),
            Length(0),
            cut,
            pieces.clone(),
        )
        .unwrap();
        for seed in 1..=20 {
            let sheets: Vec<usize> = (0..=51)
                .map(|n| {
                    let solution = solve(&order, &Budget::iterations(seed, n)).unwrap();
                    check(10, 10, &order, &solution);
                    solution.sheets().len()
                })
                .collect();
            assert!(
                sheets.windows(2).all(|p| p[1] <= p[0]),
                "{cut:?}, semilla {seed}: {sheets:?}"
            );
        }
    }
}

/// El tiempo se agota a mitad de una reconstrucción de g2: con 256 pendientes o
/// más, el reloj se consulta también dentro de ella, y las piezas que faltan
/// siguen pendientes.
#[test]
fn stopping_a_long_rebuild_loses_no_pieces() {
    let (width, height) = (100, 100);
    // La pieza alta deja la partida en tres planchas, una más que la cota de
    // área, así que la búsqueda vacía una y quedan cientos de piezas pendientes.
    let pieces = [(5, 60, 1), (5, 5, 776)]
        .into_iter()
        .map(|(width, height, quantity)| PieceType {
            width: Length(width),
            height: Length(height),
            quantity,
            rotation: Rotation::Fixed,
        })
        .collect();
    let order = Order::new(
        Length(width),
        Length(height),
        Margins::default(),
        Length(0),
        CutType::Guillotine2,
        pieces,
    )
    .unwrap();
    for seed in 1..=10 {
        let start = solve(&order, &Budget::iterations(seed, 0)).unwrap();
        assert_eq!(start.sheets().len(), 3);
        for k in 1..=12 {
            let calls = Cell::new(0u32);
            let expired = || {
                calls.set(calls.get().saturating_add(1));
                calls.get() >= k
            };
            let budget = Budget {
                seed,
                iterations: u64::MAX,
                expired: &expired,
            };
            let found = solve(&order, &budget).unwrap();
            check(width, height, &order, &found);
            assert!(found.sheets().len() <= start.sheets().len());
        }
    }
}
