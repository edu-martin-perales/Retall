//! R1–R6: un caso válido (en el límite) y al menos uno inválido por regla.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::{col, esperar, pedido, pieza, plancha, solucion};
use serde_json::{Value, json};

const MAXMED: i64 = 1_000_000;

/// Pedido con una pieza A 10×20 fija y su solución válida.
fn base() -> (Value, Value) {
    let p = pedido("libre", 0, vec![pieza("A", 10, 20, 1, "fija")]);
    let s = solucion(&p, vec![plancha(vec![col("A", 0, 0, false)])]);
    (p, s)
}

/// Cambia un campo del pedido y espera el código (la solución no se recalcula).
#[track_caller]
fn con(ruta: &[&str], valor: Value, esperado: &str) {
    let (mut p, s) = base();
    let mut v = &mut p;
    for k in ruta {
        v = match k.parse::<usize>() {
            Ok(i) => &mut v[i],
            Err(_) => &mut v[*k],
        };
    }
    *v = valor;
    esperar(&p, &s, esperado);
}

#[test]
fn r1_unidad() {
    con(&["unidad"], json!("x"), "VALID");
    con(&["unidad"], json!("metros cúbicos µ"), "VALID");
    con(&["unidad"], json!(""), "R1");
}

/// FORMATO.md §2.1: «no vacía» es al menos un carácter, aunque sea un espacio o un
/// carácter de control escapado.
#[test]
fn r1_unidad_de_un_caracter_cualquiera() {
    for u in [" ", "\u{0}", "\t", "\n", "\u{1f}"] {
        con(&["unidad"], json!(u), "VALID");
    }
}

#[test]
fn r2_valido_en_los_limites() {
    // W = H = w = h = K = MAXMED.
    let mut p = pedido("libre", MAXMED, vec![pieza("A", MAXMED, MAXMED, 1, "fija")]);
    p["plancha"] = json!({ "ancho": MAXMED, "alto": MAXMED });
    let s = solucion(&p, vec![plancha(vec![col("A", 0, 0, false)])]);
    esperar(&p, &s, "VALID");

    // Σ q_i = MAXPIEZAS exactamente (1000 × 100 piezas de 1×1).
    let mut p = pedido("libre", 0, vec![pieza("u", 1, 1, 100_000, "fija")]);
    p["plancha"] = json!({ "ancho": 1000, "alto": 100 });
    let cols = (0..100_000)
        .map(|i| col("u", i % 1000, i / 1000, false))
        .collect();
    let s = solucion(&p, vec![plancha(cols)]);
    esperar(&p, &s, "VALID");
}

#[test]
fn r2_invalidos() {
    con(&["plancha", "ancho"], json!(0), "R2");
    con(&["plancha", "alto"], json!(MAXMED + 1), "R2");
    con(&["plancha", "ancho"], json!(i64::MIN), "R2");
    con(&["piezas", "0", "ancho"], json!(0), "R2");
    con(&["piezas", "0", "alto"], json!(-1), "R2");
    con(&["piezas", "0", "alto"], json!(MAXMED + 1), "R2");
    con(&["kerf"], json!(-1), "R2");
    con(&["kerf"], json!(MAXMED + 1), "R2");
    con(&["piezas", "0", "cantidad"], json!(0), "R2");
    con(&["piezas", "0", "cantidad"], json!(100_001), "R2");
    for lado in ["izquierdo", "derecho", "inferior", "superior"] {
        let mut m = json!({ "izquierdo": 0, "derecho": 0, "inferior": 0, "superior": 0 });
        m[lado] = json!(-1);
        con(&["plancha", "margenes"], m.clone(), "R2");
        m[lado] = json!(MAXMED + 1);
        con(&["plancha", "margenes"], m, "R2");
    }
    // Margen = MAXMED está dentro de R2, pero deja el área útil vacía (R3).
    con(
        &["plancha", "margenes"],
        json!({ "izquierdo": MAXMED, "derecho": 0, "inferior": 0, "superior": 0 }),
        "R3",
    );
    // Σ q_i = MAXPIEZAS + 1.
    let p = pedido(
        "libre",
        0,
        vec![
            pieza("A", 1, 1, 50_000, "fija"),
            pieza("B", 1, 1, 50_001, "fija"),
        ],
    );
    esperar(&p, &json!({}), "R2");
}

#[test]
fn r3_area_util() {
    // Wu = Hu = 1.
    let mut p = pedido("libre", 0, vec![pieza("A", 1, 1, 1, "fija")]);
    p["plancha"] = json!({ "ancho": 3, "alto": 3,
        "margenes": { "izquierdo": 1, "derecho": 1, "inferior": 1, "superior": 1 } });
    let s = solucion(&p, vec![plancha(vec![col("A", 1, 1, false)])]);
    esperar(&p, &s, "VALID");

    con(
        &["plancha", "margenes"],
        json!({ "izquierdo": 50, "derecho": 50, "inferior": 0, "superior": 0 }),
        "R3",
    );
    con(
        &["plancha", "margenes"],
        json!({ "izquierdo": 0, "derecho": 0, "inferior": 60, "superior": 41 }),
        "R3",
    );
}

#[test]
fn r4_cabe_en_alguna_orientacion() {
    // 40×90 en 100×50: solo cabe girada.
    let mut p = pedido("libre", 0, vec![pieza("A", 40, 90, 1, "giro90")]);
    p["plancha"] = json!({ "ancho": 100, "alto": 50 });
    let s = solucion(&p, vec![plancha(vec![col("A", 0, 0, true)])]);
    esperar(&p, &s, "VALID");

    p["piezas"][0]["giro"] = json!("fija");
    esperar(&p, &s, "R4");

    con(&["piezas", "0", "ancho"], json!(101), "R4");
    let p = pedido("libre", 0, vec![pieza("A", 120, 120, 1, "giro90")]);
    esperar(&p, &json!({}), "R4");
}

#[test]
fn r5_tipo_de_corte() {
    let p = pedido("g2", 0, vec![pieza("A", 100, 100, 1, "fija")]);
    let s = solucion(
        &p,
        vec![json!({ "colocaciones": [col("A", 0, 0, false)],
                     "arbol": { "tipo": "pieza", "colocacion": 0 } })],
    );
    esperar(&p, &s, "VALID");
    con(&["corte"], json!("g3"), "R5");
    con(&["corte"], json!(""), "R5");
    con(&["corte"], json!("LIBRE"), "R5");
}

#[test]
fn r6_identificadores_unicos() {
    // Se distinguen mayúsculas: "a" y "A" son distintos.
    let p = pedido(
        "libre",
        0,
        vec![pieza("a", 10, 10, 1, "fija"), pieza("A", 10, 10, 1, "fija")],
    );
    let s = solucion(
        &p,
        vec![plancha(vec![col("a", 0, 0, false), col("A", 10, 0, false)])],
    );
    esperar(&p, &s, "VALID");

    let p = pedido(
        "libre",
        0,
        vec![pieza("a", 10, 10, 1, "fija"), pieza("a", 10, 10, 1, "fija")],
    );
    esperar(&p, &s, "R6");
}

#[test]
fn orden_reglas_de_pedido() {
    // R2 y R6 a la vez: se informa R2.
    let p = pedido(
        "libre",
        0,
        vec![pieza("a", 0, 10, 1, "fija"), pieza("a", 10, 10, 1, "fija")],
    );
    esperar(&p, &json!({}), "R2");
    // R1 y R5 a la vez: se informa R1.
    let mut p = pedido("g3", 0, vec![pieza("a", 10, 10, 1, "fija")]);
    p["unidad"] = json!("");
    esperar(&p, &json!({}), "R1");
}

#[test]
fn con_regla_de_pedido_rota_la_solucion_no_se_lee() {
    let (mut p, _) = base();
    p["unidad"] = json!("");
    let r = validator_b::validar(p.to_string().as_bytes(), || {
        panic!("no debe leer la solución")
    });
    assert_eq!(r.unwrap_err().codigo, validator_b::Codigo::R(1));
    // Solución ilegible, pero el pedido falla antes.
    let r = validator_b::validar(p.to_string().as_bytes(), || Err("ilegible".into()));
    assert_eq!(r.unwrap_err().codigo, validator_b::Codigo::R(1));
}
