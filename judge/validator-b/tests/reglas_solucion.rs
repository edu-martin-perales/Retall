//! R7–R14, R21 y el orden de informe entre reglas y planchas.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::{col, esperar, pedido, pieza, plancha, solucion};
use serde_json::{Value, json};

/// A 10×20 ×2 (giro90) y B 30×30 ×1 (fija), en 100×100, con kerf `k`.
fn ped(k: i64) -> Value {
    pedido(
        "libre",
        k,
        vec![
            pieza("A", 10, 20, 2, "giro90"),
            pieza("B", 30, 30, 1, "fija"),
        ],
    )
}

fn base_cols() -> Vec<Value> {
    vec![
        col("A", 0, 0, false),
        col("A", 10, 0, false),
        col("B", 20, 0, false),
    ]
}

#[test]
fn base_valida() {
    let p = ped(0);
    esperar(&p, &solucion(&p, vec![plancha(base_cols())]), "VALID");
}

#[test]
fn r7_planchas_no_vacias() {
    let p = ped(0);
    esperar(
        &p,
        &solucion(
            &p,
            vec![
                plancha(vec![col("A", 0, 0, false), col("A", 10, 0, false)]),
                plancha(vec![col("B", 0, 0, false)]),
            ],
        ),
        "VALID",
    );
    esperar(&p, &solucion(&p, vec![]), "R7");
    esperar(
        &p,
        &solucion(&p, vec![plancha(base_cols()), plancha(vec![])]),
        "R7",
    );
    esperar(
        &p,
        &solucion(&p, vec![plancha(vec![]), plancha(base_cols())]),
        "R7",
    );
}

#[test]
fn r8_tipo_existente() {
    let p = ped(0);
    let mut cols = base_cols();
    cols[2] = col("Z", 20, 0, false);
    esperar(&p, &solucion(&p, vec![plancha(cols.clone())]), "R8");
    // Se distinguen mayúsculas.
    cols[2] = col("b", 20, 0, false);
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R8");
}

#[test]
fn r9_cantidades_exactas() {
    let p = ped(0);
    let mut cols = base_cols();
    cols.remove(1);
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R9");
    let mut cols = base_cols();
    cols.push(col("A", 60, 0, false));
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R9");
}

#[test]
fn r10_giro_prohibido() {
    let p = ped(0);
    // A permite giro: A girada (20×10) es válida.
    let mut cols = base_cols();
    cols[1] = col("A", 50, 50, true);
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "VALID");
    // B es fija, aunque sea cuadrada.
    let mut cols = base_cols();
    cols[2] = col("B", 20, 0, true);
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R10");
}

#[test]
fn r11_posicion_en_rango() {
    let p = ped(0);
    let mut cols = base_cols();
    cols[0] = col("A", -1, 0, false);
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R11");
    let mut cols = base_cols();
    cols[0] = col("A", 0, 1_000_001, false);
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R11");
    let mut cols = base_cols();
    cols[0] = col("A", i64::MAX, i64::MIN, false);
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R11");
}

fn ped_margenes() -> Value {
    let mut p = ped(0);
    // U = [5, 93] × [3, 96].
    p["plancha"]["margenes"] =
        json!({ "izquierdo": 5, "derecho": 7, "inferior": 3, "superior": 4 });
    p
}

#[test]
fn r12_contencion() {
    let p = ped_margenes();
    // Tocando los cuatro bordes de U.
    let ok = vec![
        col("A", 5, 3, false),   // [5,15]×[3,23]
        col("A", 83, 76, false), // [83,93]×[76,96]
        col("B", 63, 3, false),  // [63,93]×[3,33]
    ];
    esperar(&p, &solucion(&p, vec![plancha(ok.clone())]), "VALID");
    for (i, malo) in [
        (0, col("A", 4, 3, false)),   // x < mI
        (0, col("A", 5, 2, false)),   // y < mInf
        (1, col("A", 84, 76, false)), // x + a > W − mD
        (1, col("A", 83, 77, false)), // y + b > H − mSup
    ] {
        let mut cols = ok.clone();
        cols[i] = malo;
        esperar(&p, &solucion(&p, vec![plancha(cols)]), "R12");
    }
    // La huella girada es la que cuenta: A girada (20×10) en x = 83 sale.
    let mut cols = ok;
    cols[1] = col("A", 83, 76, true);
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R12");
}

#[test]
fn r13_sin_solape() {
    let p = ped(0);
    let mut cols = base_cols();
    cols[1] = col("A", 9, 0, false); // 1 unidad de solape
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R13");
    let mut cols = base_cols();
    cols[1] = col("A", 0, 0, false); // misma posición
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R13");
    // Esquinas que se tocan: válido.
    let cols = vec![
        col("A", 0, 0, false),
        col("A", 10, 20, false),
        col("B", 20, 40, false),
    ];
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "VALID");
    // Misma posición en planchas distintas: válido.
    let s = solucion(
        &p,
        vec![
            plancha(vec![col("A", 0, 0, false), col("B", 10, 0, false)]),
            plancha(vec![col("A", 0, 0, false)]),
        ],
    );
    esperar(&p, &s, "VALID");
}

#[test]
fn r14_kerf() {
    let p = ped(2);
    // Separación exacta K; B toca el borde de U (sin kerf con el borde).
    let ok = vec![
        col("A", 0, 0, false),
        col("A", 12, 0, false),
        col("B", 70, 70, false),
    ];
    esperar(&p, &solucion(&p, vec![plancha(ok)]), "VALID");
    // K − 1 en x con solape de rango en y.
    let malo = vec![
        col("A", 0, 0, false),
        col("A", 11, 0, false),
        col("B", 70, 70, false),
    ];
    esperar(&p, &solucion(&p, vec![plancha(malo)]), "R14");
    // K − 1 en y.
    let malo = vec![
        col("A", 0, 0, false),
        col("A", 0, 21, false),
        col("B", 70, 70, false),
    ];
    esperar(&p, &solucion(&p, vec![plancha(malo)]), "R14");
    // En diagonal: K − 1 en x pero K en y → separados.
    let ok = vec![
        col("A", 0, 0, false),
        col("A", 11, 22, false),
        col("B", 70, 70, false),
    ];
    esperar(&p, &solucion(&p, vec![plancha(ok)]), "VALID");
    // En diagonal con K − 1 en los dos ejes → no separados.
    let malo = vec![
        col("A", 0, 0, false),
        col("A", 11, 21, false),
        col("B", 70, 70, false),
    ];
    esperar(&p, &solucion(&p, vec![plancha(malo)]), "R14");
}

#[test]
fn r21_fraccion_exacta() {
    let p = ped(0);
    let s = solucion(&p, vec![plancha(base_cols())]);
    // num = 2·200 + 900 = 1300; den = 10000.
    assert_eq!(s["aprovechamiento"], json!({ "num": 1300, "den": 10000 }));
    esperar(&p, &s, "VALID");
    for (num, den) in [
        (1301, 10000),
        (1300, 9999),
        (13, 100),
        (-1300, 10000),
        (0, 0),
    ] {
        let mut s2 = s.clone();
        s2["aprovechamiento"] = json!({ "num": num, "den": den });
        esperar(&p, &s2, "R21");
    }
    // Con dos planchas, den = 2 × Wu × Hu.
    let s = solucion(
        &p,
        vec![
            plancha(vec![col("A", 0, 0, false), col("A", 10, 0, false)]),
            plancha(vec![col("B", 0, 0, false)]),
        ],
    );
    assert_eq!(s["aprovechamiento"]["den"], json!(20000));
    esperar(&p, &s, "VALID");
    let mut s2 = s;
    s2["aprovechamiento"]["den"] = json!(10000);
    esperar(&p, &s2, "R21");
}

#[test]
fn r21_con_margenes_usa_el_area_util() {
    let p = ped_margenes();
    let cols = vec![
        col("A", 5, 3, false),
        col("A", 15, 3, false),
        col("B", 25, 3, false),
    ];
    let s = solucion(&p, vec![plancha(cols)]);
    assert_eq!(s["aprovechamiento"]["den"], json!(88 * 93));
    esperar(&p, &s, "VALID");
}

#[test]
fn orden_entre_reglas_y_planchas() {
    let p = ped(0);
    // R12 en la plancha 0 y R9 (falta una A): se informa R9.
    let s = solucion(
        &p,
        vec![plancha(vec![
            col("A", 95, 0, false),
            col("B", 20, 0, false),
        ])],
    );
    esperar(&p, &s, "R9");
    // R13 en la plancha 0 y R12 en la plancha 1: se informa R12.
    let s = solucion(
        &p,
        vec![
            plancha(vec![col("A", 0, 0, false), col("A", 5, 0, false)]),
            plancha(vec![col("B", 80, 0, false)]),
        ],
    );
    esperar(&p, &s, "R12");
    // R8 y R11 en la misma colocación: se informa R8.
    let mut cols = base_cols();
    cols[0] = col("Z", -5, 0, false);
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R8");
    // R14 en la plancha 0; después, además R8 en la plancha 1: se informa R8.
    let p2 = ped(2);
    let s = solucion(
        &p2,
        vec![
            plancha(vec![col("A", 0, 0, false), col("A", 11, 0, false)]),
            plancha(vec![col("B", 0, 0, false)]),
        ],
    );
    esperar(&p2, &s, "R14");
    let s = solucion(
        &p2,
        vec![
            plancha(vec![col("A", 0, 0, false), col("A", 11, 0, false)]),
            plancha(vec![col("B", 0, 0, false), col("Z", 0, 0, false)]),
        ],
    );
    esperar(&p2, &s, "R8");
    // R21 y R13 a la vez: se informa R13.
    let mut cols = base_cols();
    cols[1] = col("A", 9, 0, false);
    let mut s = solucion(&p, vec![plancha(cols)]);
    s["aprovechamiento"]["num"] = json!(1);
    esperar(&p, &s, "R13");
}

#[test]
fn muchas_piezas_en_una_plancha() {
    // 100 000 piezas de 1×1 con kerf 1 en 1000×1000: barrido eficiente.
    let mut p = pedido("libre", 1, vec![pieza("u", 1, 1, 100_000, "fija")]);
    p["plancha"] = json!({ "ancho": 1000, "alto": 1000 });
    let cols: Vec<Value> = (0..100_000)
        .map(|i| col("u", (i % 500) * 2, (i / 500) * 2, false))
        .collect();
    let s = solucion(&p, vec![plancha(cols.clone())]);
    esperar(&p, &s, "VALID");
    // La última pieza, 1 unidad más cerca de su vecina: R14.
    let mut cols = cols;
    cols[99_999] = col("u", 997, 398, false);
    esperar(&p, &solucion(&p, vec![plancha(cols)]), "R14");
}
