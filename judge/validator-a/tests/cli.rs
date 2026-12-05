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

/// FORMATO.md §5.1: solo se quita un sufijo final `.json` exacto, en minúsculas.
#[test]
fn nombre_del_caso_solo_quita_json_en_minusculas() {
    for (archivo, caso) in [
        ("mayus.JSON", "mayus.JSON"),
        ("doble.json.json", "doble.json"),
        ("medio.json.txt", "medio.json.txt"),
    ] {
        let s = tmp(archivo);
        fs::write(&s, "{").unwrap();
        let (out, _) = correr(&[&ejemplo("pedido-libre.json"), s.to_str().unwrap()]);
        assert!(out.starts_with(&format!("ERROR {caso} F ")), "{out}");
    }
}

/// FORMATO.md §5.1: la lista se divide por LF; un CR en cualquier parte es error de uso.
#[test]
fn lista_con_cr_es_error_de_uso() {
    let par = format!(
        "{}\t{}",
        ejemplo("pedido-libre.json"),
        ejemplo("solucion-libre.json")
    );
    for (nombre, contenido) in [
        ("crlf.tsv", format!("{par}\r\n")),
        ("cr-final.tsv", format!("{par}\n\r")),
        ("cr-medio.tsv", format!("{par}\n{par}\r{par}\n")),
    ] {
        let l = tmp(nombre);
        fs::write(&l, contenido).unwrap();
        let (out, code) = correr(&["--lista", l.to_str().unwrap()]);
        assert_eq!((out.as_str(), code), ("", 2), "{nombre}");
    }
}

/// FORMATO.md §5.5: cada error de uso da código 2, mensaje en stderr y ninguna línea de
/// caso ni `RESUMEN` en stdout.
#[test]
fn errores_de_uso_codigo_2() {
    let pedido = ejemplo("pedido-libre.json");
    let solucion = ejemplo("solucion-libre.json");
    let lista = |nombre: &str, contenido: &[u8]| {
        let l = tmp(nombre);
        fs::write(&l, contenido).unwrap();
        l.to_str().unwrap().to_owned()
    };
    let sin_tab = lista("mala.tsv", b"solo-una-ruta\n");
    let dos_tabs = lista(
        "dos-tabs.tsv",
        format!("{pedido}\t{solucion}\tx\n").as_bytes(),
    );
    let pedido_vacio = lista("pedido-vacio.tsv", format!("\t{solucion}\n").as_bytes());
    let solucion_vacia = lista("solucion-vacia.tsv", format!("{pedido}\t\n").as_bytes());
    let no_utf8 = lista("no-utf8.tsv", b"\xff\t\xfe\n");
    let cr = lista("cr.tsv", format!("{pedido}\t{solucion}\r\n").as_bytes());
    for args in [
        vec![],
        vec![pedido.as_str()],
        vec![pedido.as_str(), pedido.as_str(), pedido.as_str()],
        vec!["--lista"],
        vec!["--lista", sin_tab.as_str(), "extra"],
        vec!["--lista", "/no/existe/lista.tsv"],
        vec!["--lista", no_utf8.as_str()],
        vec!["--lista", sin_tab.as_str()],
        vec!["--lista", dos_tabs.as_str()],
        vec!["--lista", pedido_vacio.as_str()],
        vec!["--lista", solucion_vacia.as_str()],
        vec!["--lista", cr.as_str()],
    ] {
        let Output {
            stdout,
            stderr,
            status,
        } = Command::new(BIN).args(&args).output().unwrap();
        assert_eq!(status.code(), Some(2), "{args:?}");
        assert!(stdout.is_empty(), "{args:?}");
        assert!(!stderr.is_empty(), "{args:?}");
    }
}
