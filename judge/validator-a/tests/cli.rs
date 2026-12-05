//! Contrato de invocación, salida y códigos de salida (FORMATO.md §5.1 y §5.5).

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_validator-a");

fn ejemplo(nombre: &str) -> String {
    format!("{}/tests/ejemplos/{nombre}", env!("CARGO_MANIFEST_DIR"))
}

fn tmp(nombre: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cli");
    fs::create_dir_all(&d).unwrap();
    d.join(nombre)
}

fn correr(args: &[&str]) -> (String, i32) {
    let Output { stdout, status, .. } = Command::new(BIN).args(args).output().unwrap();
    (String::from_utf8(stdout).unwrap(), status.code().unwrap())
}

#[test]
fn todos_validos_codigo_0() {
    let (out, code) = correr(&[
        &ejemplo("pedido-libre.json"),
        &ejemplo("solucion-libre.json"),
        &ejemplo("pedido-g2.json"),
        &ejemplo("solucion-g2.json"),
    ]);
    assert_eq!(
        out,
        "VALID solucion-libre\nVALID solucion-g2\nRESUMEN validas=2 invalidas=0\n"
    );
    assert_eq!(code, 0);
}

#[test]
fn alguno_invalido_codigo_1_y_archivo_ilegible_es_f() {
    let no_existe = tmp("no-existe.json");
    let (out, code) = correr(&[
        &ejemplo("pedido-libre.json"),
        no_existe.to_str().unwrap(),
        &ejemplo("pedido-g2.json"),
        &ejemplo("solucion-g2.json"),
    ]);
    let lineas: Vec<&str> = out.lines().collect();
    assert_eq!(lineas.len(), 3);
    assert!(lineas[0].starts_with("ERROR no-existe F "), "{}", lineas[0]);
    assert_eq!(lineas[1], "VALID solucion-g2");
    assert_eq!(lineas[2], "RESUMEN validas=1 invalidas=1");
    assert_eq!(code, 1);
}

#[test]
fn pedido_ilegible_es_f() {
    let (out, code) = correr(&["/no/existe/pedido.json", &ejemplo("solucion-libre.json")]);
    assert!(out.starts_with("ERROR solucion-libre F "), "{out}");
    assert_eq!(code, 1);
}

#[test]
fn nombre_del_caso() {
    let s = tmp("caso.txt");
    fs::write(&s, "{").unwrap();
    let (out, _) = correr(&[&ejemplo("pedido-libre.json"), s.to_str().unwrap()]);
    assert!(out.starts_with("ERROR caso.txt F "), "{out}");
    // El motivo ocupa una sola línea.
    assert_eq!(out.lines().count(), 2);
}

#[test]
fn lista() {
    let l = tmp("lista.tsv");
    fs::write(
        &l,
        format!(
            "{}\t{}\n\n{}\t{}\n",
            ejemplo("pedido-libre.json"),
            ejemplo("solucion-libre.json"),
            ejemplo("pedido-g2.json"),
            ejemplo("solucion-g2.json")
        ),
    )
    .unwrap();
    let (out, code) = correr(&["--lista", l.to_str().unwrap()]);
    assert_eq!(
        out,
        "VALID solucion-libre\nVALID solucion-g2\nRESUMEN validas=2 invalidas=0\n"
    );
    assert_eq!(code, 0);
}

#[test]
fn lista_vacia() {
    let l = tmp("vacia.tsv");
    fs::write(&l, "").unwrap();
    assert_eq!(
        correr(&["--lista", l.to_str().unwrap()]),
        ("RESUMEN validas=0 invalidas=0\n".to_owned(), 0)
    );
}

#[test]
fn errores_de_uso_codigo_2() {
    let mala = tmp("mala.tsv");
    fs::write(&mala, "solo-una-ruta\n").unwrap();
    let pedido = ejemplo("pedido-libre.json");
    for args in [
        vec![],
        vec![pedido.as_str()],
        vec![pedido.as_str(), pedido.as_str(), pedido.as_str()],
        vec!["--lista"],
        vec!["--lista", "/no/existe/lista.tsv"],
        vec!["--lista", mala.to_str().unwrap()],
    ] {
        let (out, code) = correr(&args);
        assert_eq!(code, 2, "{args:?}");
        assert_eq!(out, "", "{args:?}");
    }
}
