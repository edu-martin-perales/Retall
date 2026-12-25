//! Tiempo con pedidos grandes: el binario respeta `--limite-ms` más el margen
//! del juez, max(200 ms, 10 %). Los pedidos se generan sin azar. Solo tiene
//! sentido en release y sin otros tests a la vez:
//!
//! `cargo test --release --locked -p retall --test tiempo -- --ignored --test-threads=1`

#![expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "el test lanza el binario; el solver sigue en un solo proceso"
)]

// En un módulo de test, clippy admite `unwrap` también en las funciones de apoyo.
#[cfg(test)]
mod large {
    use std::fs;
    use std::path::Path;
    use std::process::Command;
    use std::time::{Duration, Instant};

    use serde_json::{Value, json};

    const TMP_DIR: &str = env!("CARGO_TARGET_TMPDIR");

    /// Piezas de cada pedido.
    const PIECES: u64 = 100_000;

    /// El valor número `i` de `min..=max`, recorriendo el intervalo a saltos.
    fn side(i: u64, step: u64, min: u64, max: u64) -> u64 {
        min + i * step % (max - min + 1)
    }

    /// Un pedido de piezas `giro90` en planchas de 1000×1000 con `types` tipos,
    /// cuyos lados da `sides` según el número de tipo.
    fn order(name: &str, kerf: u64, types: u64, sides: fn(u64) -> (u64, u64)) -> Value {
        let pieces: Vec<Value> = (0..types)
            .map(|i| {
                let (width, height) = sides(i);
                json!({
                    "id": format!("p{i}"), "ancho": width, "alto": height,
                    "cantidad": PIECES / types, "giro": "giro90",
                })
            })
            .collect();
        json!({
            "formato": "retall-pedido/1", "id": name, "unidad": "mm",
            "plancha": {"ancho": 1000, "alto": 1000,
                "margenes": {"izquierdo": 0, "derecho": 0, "inferior": 0, "superior": 0}},
            "kerf": kerf, "corte": "libre", "piezas": pieces,
        })
    }

    fn orders() -> [(&'static str, Value); 5] {
        [
            (
                "medianas",
                order("medianas", 0, 1000, |i| {
                    (side(i, 37, 300, 900), side(i, 91, 300, 900))
                }),
            ),
            (
                "unicas",
                order("unicas", 3, PIECES, |i| {
                    (side(i, 37, 200, 700), side(i / 501, 91, 200, 700))
                }),
            ),
            (
                "enormes",
                order("enormes", 0, 1000, |i| {
                    (side(i, 37, 510, 1000), side(i, 91, 510, 1000))
                }),
            ),
            (
                "mezcla",
                order("mezcla", 0, 1000, |i| {
                    if i % 2 == 0 {
                        (side(i / 2, 37, 510, 1000), side(i / 2, 91, 510, 1000))
                    } else {
                        (side(i / 2, 3, 1, 20), side(i / 2, 7, 1, 20))
                    }
                }),
            ),
            (
                "pequenas",
                order("pequenas", 0, 1000, |i| {
                    (side(i, 5, 40, 60), side(i, 8, 40, 60))
                }),
            ),
        ]
    }

    /// Tiempo de reloj de una ejecución completa del binario.
    fn time(order: &Path, solution: &Path, limit: u64) -> Duration {
        let start = Instant::now();
        let status = Command::new(env!("CARGO_BIN_EXE_retall"))
            .arg("--pedido")
            .arg(order)
            .arg("--solucion")
            .arg(solution)
            .args(["--semilla", "1", "--limite-ms", &limit.to_string()])
            .status()
            .unwrap();
        let elapsed = start.elapsed();
        assert!(status.success(), "{}: {status}", order.display());
        elapsed
    }

    #[test]
    #[ignore = "tarda minutos y mide tiempo: hay que ejecutarlo en release y solo"]
    fn large_orders_meet_the_time_limit() {
        let directory = Path::new(TMP_DIR).join("tiempo");
        fs::create_dir_all(&directory).unwrap();
        let mut late = Vec::new();
        for (name, mut order) in orders() {
            for cut in ["libre", "g2"] {
                order["corte"] = json!(cut);
                let path = directory.join(format!("{name}-{cut}.json"));
                fs::write(&path, order.to_string()).unwrap();
                let solution = directory.join(format!("{name}-{cut}.sol.json"));
                // Con 100 ms el tiempo es solo informativo.
                for limit in [100, 1000, 10_000] {
                    let elapsed = time(&path, &solution, limit).as_millis();
                    let allowed = u128::from(limit + (limit / 10).max(200));
                    let line = format!("{name} {cut} límite={limit} ms: {elapsed} ms");
                    println!("{line}");
                    if limit >= 1000 && elapsed > allowed {
                        late.push(line);
                    }
                }
            }
        }
        assert!(late.is_empty(), "fuera del margen: {late:#?}");
    }
}
