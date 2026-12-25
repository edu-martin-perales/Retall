//! Tests de integración: ejecutan el binario `retall` con los pedidos de
//! `tests/pedidos/` y comprueban la solución y el SVG.

#![expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "los tests lanzan el binario y los validadores; el solver sigue en un solo proceso"
)]

// En un módulo de test, clippy admite `unwrap` también en las funciones de apoyo.
#[cfg(test)]
mod binary {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};
    use std::sync::LazyLock;

    use serde_json::Value;

    const MANIFEST_DIR: &str = env!("CARGO_MANIFEST_DIR");
    const TMP_DIR: &str = env!("CARGO_TARGET_TMPDIR");

    /// Posición y tamaño de un rectángulo en el SVG: x, y, ancho y alto.
    type Rect = (u64, u64, u64, u64);

    // En macOS, cada llamada a cargo cambia el ejecutable, y arrancarlo a la vez lo
    // mata: por eso cada validador se compila una sola vez por ejecución de los tests.
    static VALIDATOR_A: LazyLock<PathBuf> = LazyLock::new(|| build_validator("validator-a"));
    static VALIDATOR_B: LazyLock<PathBuf> = LazyLock::new(|| build_validator("validator-b"));

    fn order_path(name: &str) -> PathBuf {
        Path::new(MANIFEST_DIR).join(format!("tests/pedidos/{name}.json"))
    }

    /// Ejecuta `retall` sobre un pedido, con o sin SVG.
    fn retall(order: &Path, solution: &Path, svg: Option<&Path>) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_retall"));
        command
            .arg("--pedido")
            .arg(order)
            .arg("--solucion")
            .arg(solution)
            .args(["--semilla", "1", "--iteraciones", "2000"]);
        if let Some(svg) = svg {
            command.arg("--svg").arg(svg);
        }
        command.output().unwrap()
    }

    /// Compila un validador del juez y devuelve la ruta de su ejecutable.
    fn build_validator(validator: &str) -> PathBuf {
        let directory = Path::new(MANIFEST_DIR).join("../../judge").join(validator);
        let output = Command::new(env!("CARGO"))
            .args(["build", "--quiet", "--locked", "--manifest-path"])
            .arg(directory.join("Cargo.toml"))
            .env_remove("CARGO_TARGET_DIR")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "no compila {validator} ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        directory.join("target/debug").join(validator)
    }

    /// Comprueba que un validador del juez acepta la solución.
    fn validate(validator: &Path, order: &Path, solution: &Path) {
        let output = Command::new(validator)
            .arg(order)
            .arg(solution)
            .output()
            .unwrap();
        let report = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && report.contains("RESUMEN validas=1 invalidas=0"),
            "{} ({}): {report}{}",
            validator.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn read_json(path: &Path) -> Value {
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    fn number(value: &Value) -> u64 {
        value.as_u64().unwrap()
    }

    /// Los rectángulos de cada plancha que debe llevar el dibujo, ordenados.
    fn expected_rects(order: &Value, solution: &Value) -> Vec<Vec<Rect>> {
        let sheet_height = number(&order["plancha"]["alto"]);
        let pieces = order["piezas"].as_array().unwrap();
        solution["planchas"]
            .as_array()
            .unwrap()
            .iter()
            .map(|sheet| {
                let mut rects: Vec<Rect> = sheet["colocaciones"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| {
                        let piece = pieces.iter().find(|t| t["id"] == p["pieza"]).unwrap();
                        let (mut width, mut height) =
                            (number(&piece["ancho"]), number(&piece["alto"]));
                        if p["girada"].as_bool().unwrap() {
                            std::mem::swap(&mut width, &mut height);
                        }
                        let y = sheet_height - number(&p["y"]) - height;
                        (number(&p["x"]), y, width, height)
                    })
                    .collect();
                rects.sort_unstable();
                rects
            })
            .collect()
    }

    fn attribute(element: &str, name: &str) -> u64 {
        let (_, rest) = element.split_once(&format!(" {name}=\"")).unwrap();
        rest.split_once('"').unwrap().0.parse().unwrap()
    }

    /// Los rectángulos de pieza de cada `<g class="plancha">`, ordenados.
    fn drawn_rects(svg: &str) -> Vec<Vec<Rect>> {
        svg.split("<g class=\"plancha\"")
            .skip(1)
            .map(|group| {
                let (body, _) = group.split_once("</g>").unwrap();
                let mut rects: Vec<Rect> = body
                    .lines()
                    .filter(|line| line.starts_with("<rect class=\"pieza\""))
                    .map(|line| {
                        (
                            attribute(line, "x"),
                            attribute(line, "y"),
                            attribute(line, "width"),
                            attribute(line, "height"),
                        )
                    })
                    .collect();
                rects.sort_unstable();
                rects
            })
            .collect()
    }

    fn check(name: &str) {
        let order = order_path(name);
        let out = |suffix: &str| Path::new(TMP_DIR).join(format!("{name}{suffix}"));
        let (solution, svg) = (out(".json"), out(".svg"));
        let (again, again_svg) = (out(".2.json"), out(".2.svg"));
        let plain = out(".sin-svg.json");
        for (solution, svg) in [
            (&solution, Some(&svg)),
            (&again, Some(&again_svg)),
            (&plain, None),
        ] {
            let output = retall(&order, solution, svg.map(PathBuf::as_path));
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        validate(&VALIDATOR_A, &order, &solution);
        validate(&VALIDATOR_B, &order, &solution);

        let json = fs::read(&solution).unwrap();
        assert_eq!(json, fs::read(&again).unwrap(), "solución no determinista");
        assert_eq!(json, fs::read(&plain).unwrap(), "--svg cambia la solución");
        let drawing = fs::read_to_string(&svg).unwrap();
        assert_eq!(
            drawing,
            fs::read_to_string(&again_svg).unwrap(),
            "SVG no determinista"
        );

        let (order, solution) = (read_json(&order), read_json(&solution));
        let expected = expected_rects(&order, &solution);
        assert!(
            expected.len() >= 2,
            "el pedido debe ocupar 2 planchas o más"
        );
        assert_eq!(
            drawing.matches("<g class=\"plancha\"").count(),
            expected.len()
        );
        assert_eq!(drawn_rects(&drawing), expected);
        let fraction = &solution["aprovechamiento"];
        let hundredths = number(&fraction["num"]) * 10_000 / number(&fraction["den"]);
        let percentage = format!(
            "Aprovechamiento: {}.{:02}%<",
            hundredths / 100,
            hundredths % 100
        );
        assert!(drawing.contains(&percentage), "falta {percentage}");
    }

    #[test]
    fn draws_a_free_order_with_fixed_pieces() {
        check("libre-fija");
    }

    #[test]
    fn draws_a_free_order_with_rotation() {
        check("libre-90");
    }

    #[test]
    fn draws_a_guillotine_order_with_fixed_pieces() {
        check("g2-fija");
    }

    #[test]
    fn draws_a_guillotine_order_with_rotation() {
        check("g2-90");
    }

    #[test]
    fn keeps_the_solution_when_the_svg_cannot_be_written() {
        let solution = Path::new(TMP_DIR).join("sin-carpeta.json");
        let svg = Path::new(TMP_DIR).join("no-existe/dibujo.svg");
        // Puede no existir de una ejecución anterior.
        let _ = fs::remove_file(&solution);
        let output = retall(&order_path("libre-fija"), &solution, Some(&svg));
        assert!(!output.status.success());
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains(&svg.display().to_string()), "{message}");
        assert!(read_json(&solution)["planchas"].is_array());
    }
}
