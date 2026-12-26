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
    use std::fs::{self, File, OpenOptions};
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

    /// El código (`F`, `R1`…) con el que un validador rechaza un pedido.
    fn rejection(validator: &Path, order: &Path, solution: &Path) -> String {
        let output = Command::new(validator)
            .arg(order)
            .arg(solution)
            .output()
            .unwrap();
        let report = String::from_utf8_lossy(&output.stdout);
        let line = report.lines().next().unwrap();
        assert!(line.starts_with("ERROR "), "{line}");
        line.split(' ').nth(2).unwrap().to_owned()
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

    /// Las planchas del dibujo no se pisan y caben en el `viewBox`.
    fn check_layout(svg: &str) {
        let (_, rest) = svg.split_once(" viewBox=\"0 0 ").unwrap();
        let (width, height) = rest.split_once('"').unwrap().0.split_once(' ').unwrap();
        let (width, height): (u64, u64) = (width.parse().unwrap(), height.parse().unwrap());
        let mut bottom = 0;
        for group in svg.split("<g class=\"plancha\"").skip(1) {
            let (_, rest) = group.split_once("translate(0 ").unwrap();
            let top: u64 = rest.split_once(')').unwrap().0.parse().unwrap();
            let sheet = group
                .lines()
                .find(|line| line.starts_with("<rect class=\"lamina\""))
                .unwrap();
            assert!(top >= bottom, "una plancha pisa la anterior");
            assert!(attribute(sheet, "width") <= width);
            bottom = top + attribute(sheet, "height");
        }
        assert!(bottom > 0 && bottom <= height, "no cabe en el viewBox");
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
        check_layout(&drawing);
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

    #[test]
    fn solves_the_four_orders_within_a_time_limit() {
        for name in ["libre-fija", "libre-90", "g2-fija", "g2-90"] {
            let order = order_path(name);
            let solution = Path::new(TMP_DIR).join(format!("{name}.limite.json"));
            let _ = fs::remove_file(&solution);
            let output = Command::new(env!("CARGO_BIN_EXE_retall"))
                .arg("--pedido")
                .arg(&order)
                .arg("--solucion")
                .arg(&solution)
                .args(["--semilla", "1", "--limite-ms", "200"])
                .output()
                .unwrap();
            assert!(output.status.success(), "{name}");
            validate(&VALIDATOR_A, &order, &solution);
            validate(&VALIDATOR_B, &order, &solution);
        }
    }

    const ORDER: &str = r#"{"formato":"retall-pedido/1","id":"t","unidad":"mm",
"plancha":{"ancho":100,"alto":50,"margenes":{"izquierdo":1,"derecho":2,"inferior":3,"superior":4}},
"kerf":0,"corte":"libre","piezas":[{"id":"A","ancho":10,"alto":20,"cantidad":2,"giro":"fija"}]}"#;

    const PIECE: &str = r#"{"id":"A","ancho":10,"alto":20,"cantidad":2,"giro":"fija"}"#;
    const MARGINS: &str = r#"{"izquierdo":1,"derecho":2,"inferior":3,"superior":4}"#;

    /// Escribe un pedido en el directorio temporal y borra la solución que
    /// pueda quedar de una ejecución anterior.
    fn write_case(name: &str, order: &str) -> (PathBuf, PathBuf) {
        let path = Path::new(TMP_DIR).join(format!("{name}.json"));
        let solution = Path::new(TMP_DIR).join(format!("{name}.sol.json"));
        fs::write(&path, order).unwrap();
        let _ = fs::remove_file(&solution);
        (path, solution)
    }

    #[test]
    fn rejects_the_orders_the_validators_reject() {
        let replace = |from: &str, to: &str| {
            assert!(ORDER.contains(from), "{from}");
            ORDER.replacen(from, to, 1)
        };
        let sheet = format!(r#"{{"ancho":100,"alto":50,"margenes":{MARGINS}}}"#);
        let array = format!(r#"["retall-pedido/1","t","mm",{sheet},0,"libre",[{PIECE}]]"#);
        let two = |a: &str, b: &str| replace(PIECE, &format!("{a},{b}"));
        let many = |id: &str| {
            PIECE
                .replace("\"A\"", id)
                .replace("\"cantidad\":2", "\"cantidad\":60000")
        };
        let cases = [
            ("pedido-array", array),
            (
                "plancha-array",
                replace(&sheet, &format!("[100,50,{MARGINS}]")),
            ),
            ("margenes-array", replace(MARGINS, "[1,2,3,4]")),
            ("pieza-array", replace(PIECE, r#"["A",10,20,2,"fija"]"#)),
            ("corte-objeto", replace(r#""libre""#, r#"{"libre":null}"#)),
            ("giro-objeto", replace(r#""fija""#, r#"{"fija":null}"#)),
            ("margenes-null", replace(MARGINS, "null")),
            ("kerf-null", replace("\"kerf\":0", "\"kerf\":null")),
            ("unidad-null", replace("\"mm\"", "null")),
            (
                "clave-repetida",
                replace("\"kerf\":0", "\"kerf\":0,\"kerf\":0"),
            ),
            (
                "clave-escapada",
                replace("\"kerf\":0", "\"kerf\":0,\"k\\u0065rf\":0"),
            ),
            (
                "clave-repetida-pieza",
                replace("\"ancho\":10,", "\"ancho\":10,\"ancho\":10,"),
            ),
            ("g3", replace(r#""libre""#, r#""g3""#)),
            ("r3", replace("\"izquierdo\":1", "\"izquierdo\":99")),
            ("r4", replace("\"ancho\":10,", "\"ancho\":98,")),
            ("r6", two(PIECE, PIECE)),
            ("suma", two(&many("\"A\""), &many("\"B\""))),
        ];
        // Con un pedido válido, los validadores llegarían a R7.
        let empty = Path::new(TMP_DIR).join("sin-planchas.json");
        fs::write(
            &empty,
            r#"{"formato":"retall-solucion/1","pedido":"t","planchas":[],"aprovechamiento":{"num":0,"den":1}}"#,
        )
        .unwrap();
        for (name, order) in cases {
            let (path, solution) = write_case(name, &order);
            let output = retall(&path, &solution, None);
            assert_eq!(output.status.code(), Some(1), "{name}");
            assert!(!solution.exists(), "{name}: crea la solución");
            for validator in [&VALIDATOR_A, &VALIDATOR_B] {
                let code = rejection(validator, &path, &empty);
                assert!(
                    ["F", "R1", "R2", "R3", "R4", "R5", "R6"].contains(&code.as_str()),
                    "{name}: {code}"
                );
            }
        }
    }

    #[test]
    fn fails_on_an_order_without_pieces() {
        let (path, solution) = write_case("sin-piezas", &ORDER.replace(PIECE, ""));
        let output = retall(&path, &solution, None);
        assert_eq!(output.status.code(), Some(1));
        assert!(!solution.exists());
    }

    /// Ejecuta `retall` dentro de `directory` con estas rutas y comprueba que
    /// las rechaza por repetidas.
    fn refuses(directory: &Path, order: &str, solution: &str, svg: Option<&str>) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_retall"));
        command
            .current_dir(directory)
            .args(["--pedido", order, "--solucion", solution])
            .args(["--semilla", "1", "--iteraciones", "10"]);
        if let Some(svg) = svg {
            command.args(["--svg", svg]);
        }
        let output = command.output().unwrap();
        let message = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{solution} {svg:?}");
        assert!(message.contains("el mismo archivo"), "{message}");
    }

    #[test]
    fn refuses_to_use_a_file_twice() {
        let directory = Path::new(TMP_DIR).join("repetidas");
        // Puede no existir de una ejecución anterior.
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir(&directory).unwrap();
        let file = |name: &str| directory.join(name);
        fs::write(file("p.json"), ORDER).unwrap();
        fs::write(file("vieja.json"), "vieja").unwrap();
        let absolute = file("p.json");
        let absolute = absolute.to_str().unwrap();

        refuses(&directory, "p.json", "p.json", None);
        refuses(&directory, "p.json", "./p.json", None);
        refuses(&directory, "p.json", absolute, None);
        refuses(&directory, "p.json", "s.json", Some("./p.json"));
        refuses(&directory, "p.json", "a.json", Some("./a.json"));
        refuses(&directory, "p.json", "vieja.json", Some("./vieja.json"));
        fs::hard_link(file("p.json"), file("duro.json")).unwrap();
        refuses(&directory, "p.json", "duro.json", None);
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;

            symlink("p.json", file("enlace.json")).unwrap();
            refuses(&directory, "p.json", "enlace.json", None);
            // Enlaces a una solución que aún no existe.
            symlink("b.json", file("uno.svg")).unwrap();
            symlink("uno.svg", file("dos.svg")).unwrap();
            refuses(&directory, "p.json", "b.json", Some("dos.svg"));
            refuses(&directory, "p.json", "uno.svg", Some("b.json"));
        }

        assert_eq!(fs::read_to_string(file("p.json")).unwrap(), ORDER);
        assert_eq!(fs::read_to_string(file("vieja.json")).unwrap(), "vieja");
        for name in ["s.json", "a.json", "b.json"] {
            assert!(!file(name).exists(), "{name}");
        }
    }

    /// Como `retall`, en `directory` y con la entrada y la salida estándar
    /// redirigidas a archivos o, si no se dan, vacía y a una tubería.
    fn redirected(
        directory: &Path,
        [order, solution]: [&str; 2],
        svg: Option<&str>,
        stdin: Option<File>,
        stdout: Option<File>,
    ) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_retall"));
        command
            .current_dir(directory)
            .args(["--pedido", order, "--solucion", solution])
            .args(["--semilla", "1", "--iteraciones", "2000"]);
        if let Some(svg) = svg {
            command.args(["--svg", svg]);
        }
        if let Some(stdin) = stdin {
            command.stdin(stdin);
        }
        if let Some(stdout) = stdout {
            command.stdout(stdout);
        }
        command.output().unwrap()
    }

    /// Nombres que las rutas no siempre delatan: en macOS, `/dev/stdin` y los
    /// demás no se ven como el archivo al que están redirigidos.
    #[test]
    fn never_writes_over_a_redirected_file() {
        let directory = Path::new(TMP_DIR).join("redirigidas");
        // Puede no existir de una ejecución anterior.
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir(&directory).unwrap();
        let file = |name: &str| directory.join(name);
        fs::write(file("p.json"), ORDER).unwrap();
        let order = || Some(File::open(file("p.json")).unwrap());

        // Pedido, solución, dibujo, si la salida estándar va a `s.json` y si
        // se abre para añadir.
        let cases = [
            ("/dev/stdin", "p.json", None, false, false),
            ("/dev/stdin", "s.json", Some("p.json"), false, false),
            ("p.json", "/dev/stdout", Some("s.json"), true, false),
            ("p.json", "/dev/stdout", Some("s.json"), true, true),
            ("p.json", "/dev/fd/1", Some("s.json"), true, false),
            ("p.json", "s.json", Some("/dev/stdout"), true, false),
        ];
        for (from, solution, svg, to_file, append) in cases {
            let case = format!("{from} {solution} {svg:?} {append}");
            // Vacía: lo que tenga después lo ha escrito `retall`.
            fs::write(file("s.json"), "").unwrap();
            let stdout = to_file.then(|| {
                OpenOptions::new()
                    .write(!append)
                    .append(append)
                    .open(file("s.json"))
                    .unwrap()
            });
            let stdin = (from == "/dev/stdin").then(order).flatten();
            let output = redirected(&directory, [from, solution], svg, stdin, stdout);
            let message = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1), "{case}: {message}");
            assert!(
                message.contains("son el mismo archivo"),
                "{case}: {message}"
            );
            assert_eq!(fs::read_to_string(file("p.json")).unwrap(), ORDER, "{case}");
            if fs::metadata(file("s.json")).unwrap().len() > 0 {
                assert!(read_json(&file("s.json"))["planchas"].is_array(), "{case}");
            }
        }

        let paths = ["/dev/stdin", "/dev/stdout"];
        let output = redirected(&directory, paths, None, order(), None);
        let message = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(0), "{message}");
        let solution: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(solution["planchas"].is_array());
    }

    /// Los dos nombres de cada caso son un solo archivo en los discos que no
    /// distinguen mayúsculas o formas Unicode, y dos en los que sí.
    #[test]
    fn never_draws_over_the_solution() {
        let directory = Path::new(TMP_DIR).join("nombres-parecidos");
        // Puede no existir de una ejecución anterior.
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir(&directory).unwrap();
        let file = |name: &str| directory.join(name);
        fs::write(file("p.json"), ORDER).unwrap();

        // Sonda, su otro nombre, solución y dibujo.
        let cases = [
            ("sonda", "SONDA", "a.json", "A.JSON"),
            // «é» compuesta y descompuesta.
            (
                "sonda-\u{e9}",
                "sonda-e\u{301}",
                "\u{e9}.json",
                "e\u{301}.json",
            ),
        ];
        for (probe, other_probe, solution, svg) in cases {
            fs::write(file(probe), "").unwrap();
            let one_file = file(other_probe).exists();
            let output = retall(&file("p.json"), &file(solution), Some(&file(svg)));
            let message = String::from_utf8_lossy(&output.stderr);
            if one_file {
                assert_eq!(output.status.code(), Some(1), "{svg}: {message}");
                assert!(message.contains("son el mismo archivo"), "{message}");
            } else {
                assert_eq!(output.status.code(), Some(0), "{svg}: {message}");
                let drawing = fs::read_to_string(file(svg)).unwrap();
                assert!(drawing.contains("<svg"), "{svg}: {drawing}");
            }
            assert!(read_json(&file(solution))["planchas"].is_array());
        }
    }

    #[test]
    fn names_the_path_in_read_and_write_errors() {
        let fails_naming = |order: &Path, solution: &Path, named: &Path| {
            let output = retall(order, solution, None);
            assert_eq!(output.status.code(), Some(1));
            let message = String::from_utf8_lossy(&output.stderr);
            assert!(message.contains(&named.display().to_string()), "{message}");
        };
        let (good, solution) = write_case("ruta-buena", ORDER);
        let (bad, _) = write_case("ruta-mala", "{");
        let missing = Path::new(TMP_DIR).join("no-hay-pedido.json");
        let unwritable = Path::new(TMP_DIR).join("no-existe/solucion.json");
        fails_naming(&missing, &solution, &missing);
        fails_naming(&bad, &solution, &bad);
        fails_naming(&good, &unwritable, &unwritable);
    }
}
