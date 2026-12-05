//! R15–R20 (guillotina de 2 etapas).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::{col, corte, desp, esperar, hoja, pedido, pieza, plancha, plancha_g2, raiz, solucion};
use serde_json::{Value, json};

/// 100×100 con márgenes 1/2/3/4: U = [1, 98] × [3, 96]; K = 2.
fn ped() -> Value {
    let mut p = pedido(
        "g2",
        2,
        vec![
            pieza("A", 40, 30, 2, "giro90"),
            pieza("B", 20, 20, 1, "fija"),
        ],
    );
    p["plancha"]["margenes"] =
        json!({ "izquierdo": 1, "derecho": 2, "inferior": 3, "superior": 4 });
    p
}

fn cols() -> Vec<Value> {
    vec![
        col("A", 1, 3, false),  // [1,41]×[3,33]
        col("A", 43, 3, true),  // [43,73]×[3,43]
        col("B", 1, 45, false), // [1,21]×[45,65]
    ]
}

fn franja1() -> Value {
    corte(
        3,
        43,
        "verticales",
        vec![hoja(1, 41, 0), hoja(43, 73, 1), desp(75, 98)],
    )
}

fn arbol() -> Value {
    raiz(
        "horizontales",
        vec![franja1(), hoja(45, 65, 2), desp(67, 96)],
    )
}

#[track_caller]
fn con_arbol(a: Value, esperado: &str) {
    let p = ped();
    esperar(&p, &solucion(&p, vec![plancha_g2(cols(), a)]), esperado);
}

#[track_caller]
fn con(c: Vec<Value>, a: Value, esperado: &str) {
    let p = ped();
    esperar(&p, &solucion(&p, vec![plancha_g2(c, a)]), esperado);
}

#[test]
fn base_valida() {
    con_arbol(arbol(), "VALID");
}

#[test]
fn r15_arbol_obligatorio() {
    let p = ped();
    esperar(&p, &solucion(&p, vec![plancha(cols())]), "R15");
    // Falta en la segunda plancha.
    let s = solucion(
        &p,
        vec![
            plancha_g2(
                vec![col("A", 1, 3, false), col("A", 43, 3, true)],
                raiz(
                    "horizontales",
                    vec![
                        corte(
                            3,
                            43,
                            "verticales",
                            vec![hoja(1, 41, 0), hoja(43, 73, 1), desp(75, 98)],
                        ),
                        desp(45, 96),
                    ],
                ),
            ),
            plancha(vec![col("B", 1, 3, false)]),
        ],
    );
    esperar(&p, &s, "R15");
}

#[test]
fn r16_particion() {
    // Un solo hijo.
    con_arbol(raiz("horizontales", vec![desp(3, 96)]), "R16");
    // Sin hijos.
    con_arbol(raiz("horizontales", vec![]), "R16");
    // El primer hijo no empieza en el inicio de la región.
    con_arbol(
        raiz(
            "horizontales",
            vec![franja1(), hoja(45, 65, 2), desp(67, 96)],
        )
        .pipe(|mut a| {
            a["hijos"][0]["desde"] = json!(4);
            a
        }),
        "R16",
    );
    // El último no acaba en el fin.
    con_arbol(
        raiz(
            "horizontales",
            vec![franja1(), hoja(45, 65, 2), desp(67, 95)],
        ),
        "R16",
    );
    con_arbol(
        raiz(
            "horizontales",
            vec![franja1(), hoja(45, 65, 2), desp(67, 97)],
        ),
        "R16",
    );
    // hasta ≤ desde.
    con_arbol(
        raiz(
            "horizontales",
            vec![franja1(), hoja(45, 65, 2), desp(67, 67), desp(69, 96)],
        ),
        "R16",
    );
    // Separación K − 1 y K + 1 en un nodo de profundidad 2.
    for (d, e) in [(74, 98), (76, 98)] {
        con_arbol(
            raiz(
                "horizontales",
                vec![
                    corte(
                        3,
                        43,
                        "verticales",
                        vec![hoja(1, 41, 0), hoja(43, 73, 1), desp(d, e)],
                    ),
                    hoja(45, 65, 2),
                    desp(67, 96),
                ],
            ),
            "R16",
        );
    }
    // Valores hostiles: no desborda.
    con_arbol(
        raiz(
            "horizontales",
            vec![
                franja1(),
                hoja(45, 65, 2),
                desp(i64::MAX, i64::MIN),
                desp(i64::MIN, i64::MAX),
            ],
        ),
        "R16",
    );
    // El nodo de profundidad 2 no cubre su región en x.
    con_arbol(
        raiz(
            "horizontales",
            vec![
                corte(3, 43, "verticales", vec![hoja(1, 41, 0), hoja(43, 73, 1)]),
                hoja(45, 65, 2),
                desp(67, 96),
            ],
        ),
        "R16",
    );
}

#[test]
fn r16_tambien_en_profundidad_3() {
    // Nodo interno de profundidad 3 con partición mal hecha: R16 antes que R18.
    con_arbol(
        raiz(
            "horizontales",
            vec![
                corte(
                    3,
                    43,
                    "verticales",
                    vec![
                        corte(1, 41, "horizontales", vec![hoja(3, 33, 0), desp(34, 43)]),
                        hoja(43, 73, 1),
                        desp(75, 98),
                    ],
                ),
                hoja(45, 65, 2),
                desp(67, 96),
            ],
        ),
        "R16",
    );
}

#[test]
fn r17_orientacion() {
    // Raíz con cortes verticales.
    con_arbol(
        raiz("verticales", vec![hoja(1, 41, 0), desp(43, 98)]),
        "R17",
    );
    // Profundidad 2 con cortes horizontales.
    con_arbol(
        raiz(
            "horizontales",
            vec![
                corte(3, 43, "horizontales", vec![hoja(3, 33, 0), desp(35, 43)]),
                hoja(45, 65, 2),
                desp(67, 96),
            ],
        ),
        "R17",
    );
}

#[test]
fn r18_profundidad_maxima() {
    // Nodo interno de profundidad 3 con partición correcta.
    con_arbol(
        raiz(
            "horizontales",
            vec![
                corte(
                    3,
                    43,
                    "verticales",
                    vec![
                        corte(1, 41, "horizontales", vec![hoja(3, 33, 0), desp(35, 43)]),
                        hoja(43, 73, 1),
                        desp(75, 98),
                    ],
                ),
                hoja(45, 65, 2),
                desp(67, 96),
            ],
        ),
        "R18",
    );
}

#[test]
fn r19_huella_en_su_hoja() {
    // Hoja de profundidad 2: la huella no coincide en y (eje de los cortes).
    con_arbol(
        raiz(
            "horizontales",
            vec![franja1(), hoja(45, 66, 2), desp(68, 96)],
        ),
        "R19",
    );
    // La huella no empieza en el inicio de la hoja (en x).
    let mut c = cols();
    c[2] = col("B", 2, 45, false);
    con(c, arbol(), "R19");
    // Hoja de profundidad 3: la huella no coincide en x.
    con_arbol(
        raiz(
            "horizontales",
            vec![
                corte(
                    3,
                    43,
                    "verticales",
                    vec![hoja(1, 42, 0), hoja(44, 73, 1), desp(75, 98)],
                ),
                hoja(45, 65, 2),
                desp(67, 96),
            ],
        ),
        "R19",
    );
    // Hojas intercambiadas.
    con_arbol(
        raiz(
            "horizontales",
            vec![
                corte(
                    3,
                    43,
                    "verticales",
                    vec![hoja(1, 41, 1), hoja(43, 73, 0), desp(75, 98)],
                ),
                hoja(45, 65, 2),
                desp(67, 96),
            ],
        ),
        "R19",
    );
}

#[test]
fn r19_recorte_en_el_otro_eje() {
    // P 50×60 en 100×100 sin márgenes ni kerf.
    let p = pedido("g2", 0, vec![pieza("P", 50, 60, 1, "fija")]);
    let c = vec![col("P", 0, 0, false)];
    let franja = |alto: i64| {
        raiz(
            "horizontales",
            vec![
                corte(0, alto, "verticales", vec![hoja(0, 50, 0), desp(50, 100)]),
                desp(alto, 100),
            ],
        )
    };
    // Franja de 60: coincide en x, 60 ≤ 60 en y.
    esperar(
        &p,
        &solucion(&p, vec![plancha_g2(c.clone(), franja(60))]),
        "VALID",
    );
    // Franja de 70: recorte en y, válido.
    esperar(
        &p,
        &solucion(&p, vec![plancha_g2(c.clone(), franja(70))]),
        "VALID",
    );
    // Franja de 50: la huella (60) supera la hoja en y.
    esperar(&p, &solucion(&p, vec![plancha_g2(c, franja(50))]), "R19");
}

#[test]
fn r19_raiz_hoja() {
    let p = pedido("g2", 0, vec![pieza("P", 100, 100, 1, "fija")]);
    let a = json!({ "tipo": "pieza", "colocacion": 0 });
    let s = solucion(&p, vec![plancha_g2(vec![col("P", 0, 0, false)], a.clone())]);
    esperar(&p, &s, "VALID");
    // La huella no coincide con U.
    let p = pedido("g2", 0, vec![pieza("P", 100, 99, 1, "fija")]);
    let s = solucion(&p, vec![plancha_g2(vec![col("P", 0, 0, false)], a)]);
    esperar(&p, &s, "R19");
    // Raíz desperdicio: la colocación queda sin hoja (R20).
    let p = pedido("g2", 0, vec![pieza("P", 100, 100, 1, "fija")]);
    let s = solucion(
        &p,
        vec![plancha_g2(
            vec![col("P", 0, 0, false)],
            json!({ "tipo": "desperdicio" }),
        )],
    );
    esperar(&p, &s, "R20");
}

#[test]
fn r20_correspondencia() {
    // Índice fuera de rango.
    con_arbol(
        raiz(
            "horizontales",
            vec![franja1(), hoja(45, 65, 3), desp(67, 96)],
        ),
        "R20",
    );
    // Índice negativo.
    con_arbol(
        raiz(
            "horizontales",
            vec![franja1(), hoja(45, 65, -1), desp(67, 96)],
        ),
        "R20",
    );
    con_arbol(
        raiz(
            "horizontales",
            vec![franja1(), hoja(45, 65, i64::MIN), desp(67, 96)],
        ),
        "R20",
    );
    // Colocación sin hoja.
    con_arbol(
        raiz("horizontales", vec![franja1(), desp(45, 65), desp(67, 96)]),
        "R20",
    );
    // Colocación referenciada por dos hojas: la segunda hoja no puede
    // contener su huella, así que R19 salta antes.
    con_arbol(
        raiz(
            "horizontales",
            vec![franja1(), hoja(45, 65, 2), hoja(67, 96, 2)],
        ),
        "R19",
    );
    // El índice es de la misma plancha, no global.
    let p = ped();
    let s = solucion(
        &p,
        vec![
            plancha_g2(
                vec![col("A", 1, 3, false), col("A", 43, 3, true)],
                raiz(
                    "horizontales",
                    vec![
                        corte(
                            3,
                            43,
                            "verticales",
                            vec![hoja(1, 41, 0), hoja(43, 73, 1), desp(75, 98)],
                        ),
                        desp(45, 96),
                    ],
                ),
            ),
            plancha_g2(
                vec![col("B", 1, 3, false)],
                raiz("horizontales", vec![hoja(3, 23, 2), desp(25, 96)]),
            ),
        ],
    );
    esperar(&p, &s, "R20");
}

#[test]
fn orden_g2() {
    // R16 en la plancha 1 y R17 en la plancha 0: se informa R16.
    let p = ped();
    let s = solucion(
        &p,
        vec![
            plancha_g2(
                vec![col("A", 1, 3, false), col("A", 43, 3, true)],
                raiz(
                    "verticales",
                    vec![hoja(1, 41, 0), hoja(43, 73, 1), desp(75, 98)],
                ),
            ),
            plancha_g2(
                vec![col("B", 1, 3, false)],
                raiz("horizontales", vec![hoja(3, 23, 0), desp(26, 96)]),
            ),
        ],
    );
    esperar(&p, &s, "R16");
    // Con la plancha 1 corregida queda R17 de la plancha 0.
    let mut s = s;
    s["planchas"][1]["arbol"]["hijos"][1]["desde"] = json!(25);
    esperar(&p, &s, "R17");
    // Un R14 se informa antes que cualquier regla del árbol.
    let mut c = cols();
    c[2] = col("B", 1, 34, false);
    con(c, raiz("verticales", vec![]), "R14");
}

trait Pipe: Sized {
    fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T {
        f(self)
    }
}
impl Pipe for Value {}
