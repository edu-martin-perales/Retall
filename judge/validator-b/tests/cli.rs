//! Contrato de la CLI (FORMATO.md §5.1 y §5.5).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn ejemplos() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ejemplos"))
}

/// Carpeta temporal propia de un test.
fn tmp(nombre: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nombre);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn ejecutar<I, S>(args: I) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    Command::new(env!("CARGO_BIN_EXE_validator-b"))
        .args(args)
        .output()
        .unwrap()
}

fn salida(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

#[track_caller]
fn error_de_uso(o: &Output) {
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty(), "stdout: {}", salida(o));
    assert!(!o.stderr.is_empty());
}

fn pl() -> PathBuf {
    ejemplos().join("ejemplo-libre.pedido.json")
}

fn sl() -> PathBuf {
    ejemplos().join("ejemplo-libre.solucion.json")
}

#[test]
fn errores_de_uso_por_argumentos() {
    error_de_uso(&ejecutar::<[&str; 0], &str>([]));
    error_de_uso(&ejecutar([pl()]));
    error_de_uso(&ejecutar([pl(), sl(), pl()]));
    error_de_uso(&ejecutar(["--lista"]));
    error_de_uso(&ejecutar([
        PathBuf::from("--lista"),
        pl(),
        sl(),
    ]));
}

#[test]
fn errores_de_uso_por_la_lista() {
    let d = tmp("lista-mala");
    error_de_uso(&ejecutar([PathBuf::from("--lista"), d.join("no-existe")]));
    let p = pl().display().to_string();
    let s = sl().display().to_string();
    let casos: Vec<(&str, Vec<u8>)> = vec![
        ("no-utf8", vec![0xFF, b'\n']),
        ("sin-tab", format!("{p} {s}\n").into_bytes()),
        ("dos-tabs", format!("{p}\t{s}\t{s}\n").into_bytes()),
        ("pedido-vacio", format!("\t{s}\n").into_bytes()),
        ("solucion-vacia", format!("{p}\t\n").into_bytes()),
        ("cr", format!("{p}\t{s}\r\n").into_bytes()),
        ("cr-en-linea-vacia", format!("{p}\t{s}\n\r\n").into_bytes()),
        ("espacios", format!("{p}\t{s}\n  \n").into_bytes()),
        // Un error de uso en la última línea: ni una línea de caso.
        ("mala-al-final", format!("{p}\t{s}\nmal\n").into_bytes()),
    ];
    for (nombre, contenido) in casos {
        let f = d.join(nombre);
        std::fs::write(&f, contenido).unwrap();
        let o = ejecutar([PathBuf::from("--lista"), f]);
        error_de_uso(&o);
    }
    // Un directorio no se puede leer como lista.
    error_de_uso(&ejecutar([PathBuf::from("--lista"), d]));
}

#[test]
fn lista_valida() {
    let d = tmp("lista-buena");
    let f = d.join("lista");
    let e = ejemplos();
    let contenido = format!(
        "\n{}\t{}\n\n{}\t{}",
        e.join("ejemplo-libre.pedido.json").display(),
        e.join("ejemplo-libre.solucion.json").display(),
        e.join("ejemplo-g2.pedido.json").display(),
        e.join("ejemplo-g2.solucion.json").display(),
    );
    std::fs::write(&f, contenido).unwrap();
    let o = ejecutar([PathBuf::from("--lista"), f]);
    assert_eq!(
        salida(&o),
        "VALID ejemplo-libre.solucion\nVALID ejemplo-g2.solucion\nRESUMEN validas=2 invalidas=0\n"
    );
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn lista_vacia() {
    let d = tmp("lista-vacia");
    let f = d.join("lista");
    std::fs::write(&f, "\n\n").unwrap();
    let o = ejecutar([PathBuf::from("--lista"), f]);
    assert_eq!(salida(&o), "RESUMEN validas=0 invalidas=0\n");
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn nombres_de_caso_y_codigo_1() {
    let d = tmp("nombres");
    let s = std::fs::read(sl()).unwrap();
    for n in ["a.json", "b.JSON", "c.txt", "d.json.json", "e"] {
        std::fs::write(d.join(n), &s).unwrap();
    }
    let mut args = Vec::new();
    for n in ["a.json", "b.JSON", "c.txt", "d.json.json", "e"] {
        args.push(pl());
        args.push(d.join(n));
    }
    // Pedido ilegible: F, y se sigue con los demás casos.
    args.push(d.join("no-existe.json"));
    args.push(d.join("a.json"));
    // Solución ilegible.
    args.push(pl());
    args.push(d.join("falta.json"));
    let o = ejecutar(&args);
    let texto = salida(&o);
    let lineas: Vec<&str> = texto.lines().collect();
    assert_eq!(
        &lineas[..5],
        &["VALID a", "VALID b.JSON", "VALID c.txt", "VALID d.json", "VALID e"]
    );
    assert!(lineas[5].starts_with("ERROR a F "), "{}", lineas[5]);
    assert!(lineas[6].starts_with("ERROR falta F "), "{}", lineas[6]);
    assert_eq!(lineas[7], "RESUMEN validas=5 invalidas=2");
    assert_eq!(lineas.len(), 8);
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn una_linea_por_caso_con_regla() {
    let d = tmp("regla");
    let mut s: serde_json::Value =
        serde_json::from_slice(&std::fs::read(sl()).unwrap()).unwrap();
    s["aprovechamiento"]["num"] = serde_json::json!(1);
    std::fs::write(d.join("r21.json"), s.to_string()).unwrap();
    let o = ejecutar([pl(), d.join("r21.json")]);
    let texto = salida(&o);
    let lineas: Vec<&str> = texto.lines().collect();
    assert_eq!(lineas.len(), 2);
    assert!(lineas[0].starts_with("ERROR r21 R21 "), "{}", lineas[0]);
    assert_eq!(lineas[1], "RESUMEN validas=0 invalidas=1");
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn lista_como_ruta_si_no_es_el_primer_argumento() {
    // `--lista` en otra posición es una ruta más (aquí, ilegible: F).
    let o = ejecutar([pl(), PathBuf::from("--lista")]);
    let texto = salida(&o);
    assert!(texto.starts_with("ERROR --lista F "), "{texto}");
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn ejecutar_en_proceso() {
    use std::ffi::OsString;
    let mut out = Vec::new();
    let mut err = Vec::new();
    let args: Vec<OsString> = vec![pl().into(), sl().into()];
    assert_eq!(validator_b::ejecutar(&args, &mut out, &mut err), 0);
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "VALID ejemplo-libre.solucion\nRESUMEN validas=1 invalidas=0\n"
    );
    assert!(err.is_empty());
}
