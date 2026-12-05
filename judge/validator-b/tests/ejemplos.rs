//! Los ejemplos de FORMATO.md son válidos.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::{codigo_bytes, texto_ejemplo};

#[test]
fn ejemplo_libre_valido() {
    let p = texto_ejemplo("ejemplo-libre.pedido");
    let s = texto_ejemplo("ejemplo-libre.solucion");
    assert_eq!(codigo_bytes(p.as_bytes(), s.as_bytes()), "VALID");
}

#[test]
fn ejemplo_g2_valido() {
    let p = texto_ejemplo("ejemplo-g2.pedido");
    let s = texto_ejemplo("ejemplo-g2.solucion");
    assert_eq!(codigo_bytes(p.as_bytes(), s.as_bytes()), "VALID");
}

#[test]
fn ejemplos_por_la_cli() {
    let d = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ejemplos/");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_validator-b"))
        .args([
            format!("{d}ejemplo-libre.pedido.json"),
            format!("{d}ejemplo-libre.solucion.json"),
            format!("{d}ejemplo-g2.pedido.json"),
            format!("{d}ejemplo-g2.solucion.json"),
        ])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "VALID ejemplo-libre.solucion\nVALID ejemplo-g2.solucion\nRESUMEN validas=2 invalidas=0\n"
    );
    assert_eq!(out.status.code(), Some(0));
}
