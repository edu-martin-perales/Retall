//! Un test válido y uno inválido por cada regla (R1–R22) y por cada error de formato de
//! FORMATO.md §5.2, más los ejemplos de FORMATO.md como casos válidos.

use validator_a::validar_bytes;

// ---------------------------------------------------------------------------
// Utilidades

/// "VALID" o el código del primer fallo ("F", "R1"…).
fn cod_bytes(p: &[u8], s: &[u8]) -> String {
    match validar_bytes(p, s) {
        Ok(()) => "VALID".into(),
        Err(f) => f.codigo.to_string(),
    }
}

fn cod(p: &str, s: &str) -> String {
    cod_bytes(p.as_bytes(), s.as_bytes())
}

/// Sustituye `de` por `a` exigiendo que `de` aparezca exactamente una vez.
fn sub(s: &str, de: &str, a: &str) -> String {
    assert_eq!(s.matches(de).count(), 1, "patrón no único o ausente: {de}");
    s.replacen(de, a, 1)
}

// Ejemplos de FORMATO.md (2.2 + 3.3 y 3.4) en forma compacta, para mutarlos.
const PED_LIBRE: &str = r#"{"formato":"retall-pedido/1","id":"ejemplo-libre","unidad":"mm","plancha":{"ancho":1000,"alto":700,"margenes":{"izquierdo":10,"derecho":20,"inferior":15,"superior":5}},"kerf":5,"corte":"libre","piezas":[{"id":"A","ancho":400,"alto":300,"cantidad":2,"giro":"giro90"},{"id":"B","ancho":300,"alto":200,"cantidad":3,"giro":"fija"},{"id":"C","ancho":200,"alto":200,"cantidad":1,"giro":"fija"}]}"#;

const SOL_LIBRE: &str = r#"{"formato":"retall-solucion/1","pedido":"ejemplo-libre","planchas":[{"colocaciones":[{"pieza":"A","x":10,"y":15,"girada":false},{"pieza":"A","x":415,"y":15,"girada":true},{"pieza":"B","x":10,"y":320,"girada":false},{"pieza":"B","x":415,"y":420,"girada":false},{"pieza":"C","x":720,"y":15,"girada":false}]},{"colocaciones":[{"pieza":"B","x":10,"y":15,"girada":false}]}],"aprovechamiento":{"num":460000,"den":1319200}}"#;

const PED_G2: &str = r#"{"formato":"retall-pedido/1","id":"ejemplo-g2","unidad":"mm","plancha":{"ancho":1000,"alto":700,"margenes":{"izquierdo":10,"derecho":20,"inferior":15,"superior":5}},"kerf":5,"corte":"g2","piezas":[{"id":"A","ancho":400,"alto":300,"cantidad":2,"giro":"giro90"},{"id":"B","ancho":300,"alto":200,"cantidad":1,"giro":"fija"},{"id":"D","ancho":970,"alto":680,"cantidad":1,"giro":"fija"},{"id":"E","ancho":300,"alto":680,"cantidad":3,"giro":"fija"},{"id":"F","ancho":300,"alto":677,"cantidad":1,"giro":"fija"}]}"#;

const SOL_G2: &str = r#"{"formato":"retall-solucion/1","pedido":"ejemplo-g2","planchas":[{"colocaciones":[{"pieza":"A","x":10,"y":15,"girada":false},{"pieza":"A","x":415,"y":15,"girada":true},{"pieza":"B","x":10,"y":420,"girada":false}],"arbol":{"tipo":"corte","cortes":"horizontales","hijos":[{"desde":15,"hasta":415,"tipo":"corte","cortes":"verticales","hijos":[{"desde":10,"hasta":410,"tipo":"pieza","colocacion":0},{"desde":415,"hasta":715,"tipo":"pieza","colocacion":1},{"desde":720,"hasta":980,"tipo":"desperdicio"}]},{"desde":420,"hasta":620,"tipo":"pieza","colocacion":2},{"desde":625,"hasta":695,"tipo":"desperdicio"}]}},{"colocaciones":[{"pieza":"D","x":10,"y":15,"girada":false}],"arbol":{"tipo":"pieza","colocacion":0}},{"colocaciones":[{"pieza":"E","x":10,"y":15,"girada":false},{"pieza":"E","x":315,"y":15,"girada":false}],"arbol":{"tipo":"corte","cortes":"horizontales","hijos":[{"desde":15,"hasta":695,"tipo":"corte","cortes":"verticales","hijos":[{"desde":10,"hasta":310,"tipo":"pieza","colocacion":0},{"desde":315,"hasta":615,"tipo":"pieza","colocacion":1},{"desde":620,"hasta":977,"tipo":"desperdicio"}]}]}},{"colocaciones":[{"pieza":"E","x":10,"y":15,"girada":false}],"arbol":{"tipo":"corte","cortes":"horizontales","hijos":[{"desde":15,"hasta":695,"tipo":"pieza","colocacion":0}]}},{"colocaciones":[{"pieza":"F","x":10,"y":15,"girada":false}],"arbol":{"tipo":"corte","cortes":"horizontales","hijos":[{"desde":15,"hasta":692,"tipo":"pieza","colocacion":0}]}}],"aprovechamiento":{"num":1774700,"den":3298000}}"#;

/// Pedido con id "p", unidad "u" y sin márgenes salvo que `plancha` los incluya.
fn ped(plancha: &str, kerf: i64, corte: &str, piezas: &str) -> String {
    format!(
        r#"{{"formato":"retall-pedido/1","id":"p","unidad":"u","plancha":{plancha},"kerf":{kerf},"corte":"{corte}","piezas":[{piezas}]}}"#
    )
}

fn pz(id: &str, w: i64, h: i64, q: i64, giro: &str) -> String {
    format!(r#"{{"id":"{id}","ancho":{w},"alto":{h},"cantidad":{q},"giro":"{giro}"}}"#)
}

fn col(id: &str, x: i64, y: i64, girada: bool) -> String {
    format!(r#"{{"pieza":"{id}","x":{x},"y":{y},"girada":{girada}}}"#)
}

/// Solución del pedido "p". `planchas` es el contenido del array.
fn sol(planchas: &str, num: i64, den: i64) -> String {
    format!(
        r#"{{"formato":"retall-solucion/1","pedido":"p","planchas":[{planchas}],"aprovechamiento":{{"num":{num},"den":{den}}}}}"#
    )
}

fn plancha(cols: &[String]) -> String {
    format!(r#"{{"colocaciones":[{}]}}"#, cols.join(","))
}

fn plancha_g2(cols: &[String], arbol: &str) -> String {
    format!(r#"{{"colocaciones":[{}],"arbol":{arbol}}}"#, cols.join(","))
}

const P10: &str = r#"{"ancho":10,"alto":10}"#;

// ---------------------------------------------------------------------------
// Ejemplos de FORMATO.md, literales

#[test]
fn ejemplo_libre_de_formato_es_valido() {
    assert_eq!(
        cod_bytes(
            include_bytes!("ejemplos/pedido-libre.json"),
            include_bytes!("ejemplos/solucion-libre.json")
        ),
        "VALID"
    );
}

#[test]
fn ejemplo_g2_de_formato_es_valido() {
    assert_eq!(
        cod_bytes(
            include_bytes!("ejemplos/pedido-g2.json"),
            include_bytes!("ejemplos/solucion-g2.json")
        ),
        "VALID"
    );
}

#[test]
fn copias_compactas_son_validas() {
    assert_eq!(cod(PED_LIBRE, SOL_LIBRE), "VALID");
    assert_eq!(cod(PED_G2, SOL_G2), "VALID");
}

/// FORMATO.md §1: `-0` es un literal entero válido y vale 0; `-0.0` no es entero.
#[test]
fn menos_cero_es_entero_valido() {
    assert_eq!(
        cod(&sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":-0"#), SOL_LIBRE),
        "VALID"
    );
    assert_eq!(
        cod(&sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":-0.0"#), SOL_LIBRE),
        "F"
    );
}

// ---------------------------------------------------------------------------
// R1–R6: pedido

#[test]
fn r1() {
    assert_eq!(
        cod(
            &sub(PED_LIBRE, r#""unidad":"mm""#, r#""unidad":"u""#),
            SOL_LIBRE
        ),
        "VALID"
    );
    assert_eq!(
        cod(
            &sub(PED_LIBRE, r#""unidad":"mm""#, r#""unidad":"""#),
            SOL_LIBRE
        ),
        "R1"
    );
}

/// FORMATO.md §2.1: «no vacía» es al menos un carácter, aunque sea un espacio o un
/// carácter de control escapado.
#[test]
fn r1_unidad_de_un_caracter_cualquiera() {
    for u in [r#"" ""#, r#""\u0000""#, r#""\t""#, r#""\n""#, r#""\u001f""#] {
        let p = sub(PED_LIBRE, r#""unidad":"mm""#, &format!(r#""unidad":{u}"#));
        assert_eq!(cod(&p, SOL_LIBRE), "VALID", "{u}");
    }
}

#[test]
fn r2_limites_maximos_validos() {
    let p = ped(
        r#"{"ancho":1000000,"alto":1000000}"#,
        1_000_000,
        "libre",
        &pz("P", 1_000_000, 1_000_000, 1, "fija"),
    );
    let s = sol(
        &plancha(&[col("P", 0, 0, false)]),
        1_000_000_000_000,
        1_000_000_000_000,
    );
    assert_eq!(cod(&p, &s), "VALID");
}

#[test]
fn r2_maxpiezas_exacto_es_valido() {
    // 100 000 piezas de 1x1 en una plancha 1000x100.
    let p = ped(
        r#"{"ancho":1000,"alto":100}"#,
        0,
        "libre",
        &pz("P", 1, 1, 100_000, "fija"),
    );
    let cols: Vec<String> = (0..100_000)
        .map(|i| col("P", i % 1000, i / 1000, false))
        .collect();
    let s = sol(&plancha(&cols), 100_000, 100_000);
    assert_eq!(cod(&p, &s), "VALID");
}

#[test]
fn r2_invalidos() {
    let s = SOL_LIBRE;
    for (de, a) in [
        (r#""ancho":1000,"alto":700"#, r#""ancho":0,"alto":700"#),
        (
            r#""ancho":1000,"alto":700"#,
            r#""ancho":1000001,"alto":700"#,
        ),
        (r#""ancho":1000,"alto":700"#, r#""ancho":1000,"alto":-700"#),
        (r#""izquierdo":10"#, r#""izquierdo":-1"#),
        (r#""superior":5"#, r#""superior":1000001"#),
        (r#""kerf":5"#, r#""kerf":-1"#),
        (r#""kerf":5"#, r#""kerf":1000001"#),
        (r#""kerf":5"#, r#""kerf":9223372036854775807"#),
        (r#""kerf":5"#, r#""kerf":-9223372036854775808"#),
        (r#""ancho":400,"alto":300"#, r#""ancho":0,"alto":300"#),
        (
            r#""ancho":300,"alto":200,"cantidad":3"#,
            r#""ancho":300,"alto":-1,"cantidad":3"#,
        ),
        (r#""cantidad":1"#, r#""cantidad":0"#),
        (r#""cantidad":1"#, r#""cantidad":100001"#),
    ] {
        assert_eq!(cod(&sub(PED_LIBRE, de, a), s), "R2", "{a}");
    }
    // Suma de cantidades > MAXPIEZAS con cada una en rango.
    let p = ped(
        P10,
        0,
        "libre",
        &[pz("a", 1, 1, 50_000, "fija"), pz("b", 1, 1, 50_001, "fija")].join(","),
    );
    assert_eq!(cod(&p, "no se lee"), "R2");
}

#[test]
fn r3() {
    let m = |d: i64, s: i64| {
        format!(
            r#"{{"ancho":3,"alto":3,"margenes":{{"izquierdo":1,"derecho":{d},"inferior":1,"superior":{s}}}}}"#
        )
    };
    let s = sol(&plancha(&[col("P", 1, 1, false)]), 1, 1);
    assert_eq!(
        cod(&ped(&m(1, 1), 0, "libre", &pz("P", 1, 1, 1, "fija")), &s),
        "VALID"
    );
    assert_eq!(
        cod(&ped(&m(2, 1), 0, "libre", &pz("P", 1, 1, 1, "fija")), &s),
        "R3"
    );
    assert_eq!(
        cod(&ped(&m(1, 2), 0, "libre", &pz("P", 1, 1, 1, "fija")), &s),
        "R3"
    );
}

#[test]
fn r4() {
    let plancha105 = r#"{"ancho":10,"alto":5}"#;
    // 3x8 solo cabe girada (8x3).
    let s = sol(&plancha(&[col("P", 0, 0, true)]), 24, 50);
    assert_eq!(
        cod(
            &ped(plancha105, 0, "libre", &pz("P", 3, 8, 1, "giro90")),
            &s
        ),
        "VALID"
    );
    assert_eq!(
        cod(&ped(plancha105, 0, "libre", &pz("P", 3, 8, 1, "fija")), &s),
        "R4"
    );
    assert_eq!(
        cod(
            &ped(plancha105, 0, "libre", &pz("P", 11, 1, 1, "giro90")),
            &s
        ),
        "R4"
    );
}

#[test]
fn r5() {
    for corte in ["g3", "LIBRE", "", "g2 "] {
        let p = sub(
            PED_LIBRE,
            r#""corte":"libre""#,
            &format!(r#""corte":"{corte}""#),
        );
        assert_eq!(cod(&p, SOL_LIBRE), "R5", "{corte}");
    }
}

#[test]
fn r6() {
    let piezas = |b: &str| [pz("a", 1, 1, 1, "fija"), pz(b, 1, 1, 1, "fija")].join(",");
    let s = sol(
        &plancha(&[col("a", 0, 0, false), col("A", 2, 0, false)]),
        2,
        100,
    );
    // Los identificadores distinguen mayúsculas.
    assert_eq!(cod(&ped(P10, 0, "libre", &piezas("A")), &s), "VALID");
    assert_eq!(cod(&ped(P10, 0, "libre", &piezas("a")), &s), "R6");
}

#[test]
fn fallo_del_pedido_impide_leer_la_solucion() {
    let p = sub(PED_LIBRE, r#""unidad":"mm""#, r#""unidad":"""#);
    assert_eq!(cod(&p, "esto no es JSON"), "R1");
}

// ---------------------------------------------------------------------------
// R7–R14: estructura, recuento y geometría (corte libre)

#[test]
fn r7() {
    let sin_planchas = sub(
        SOL_LIBRE,
        &SOL_LIBRE[SOL_LIBRE.find(r#""planchas":"#).unwrap()
            ..SOL_LIBRE.find(r#","aprovechamiento""#).unwrap()],
        r#""planchas":[]"#,
    );
    assert_eq!(cod(PED_LIBRE, &sin_planchas), "R7");
    let plancha_vacia = sub(
        SOL_LIBRE,
        r#"{"colocaciones":[{"pieza":"B","x":10,"y":15,"girada":false}]}"#,
        r#"{"colocaciones":[]}"#,
    );
    assert_eq!(cod(PED_LIBRE, &plancha_vacia), "R7");
    // Válido: el ejemplo, con dos planchas no vacías.
    assert_eq!(cod(PED_LIBRE, SOL_LIBRE), "VALID");
}

#[test]
fn r7_pedido_sin_piezas_no_admite_solucion_valida() {
    let p = ped(P10, 0, "libre", "");
    assert_eq!(cod(&p, &sol(r#"{"colocaciones":[]}"#, 0, 100)), "R7");
}

#[test]
fn r8() {
    let b1 = r#"{"pieza":"B","x":10,"y":15,"girada":false}"#;
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, b1, &col("Z", 10, 15, false))),
        "R8"
    );
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, b1, &col("b", 10, 15, false))),
        "R8"
    );
    assert_eq!(cod(PED_LIBRE, SOL_LIBRE), "VALID");
}

#[test]
fn r9() {
    let p1 = r#",{"colocaciones":[{"pieza":"B","x":10,"y":15,"girada":false}]}"#;
    assert_eq!(cod(PED_LIBRE, &sub(SOL_LIBRE, p1, "")), "R9");
    let mas = sub(
        SOL_LIBRE,
        r#"{"colocaciones":[{"pieza":"B","x":10,"y":15,"girada":false}]}"#,
        &plancha(&[col("B", 10, 15, false), col("C", 320, 15, false)]),
    );
    assert_eq!(cod(PED_LIBRE, &mas), "R9");
    assert_eq!(cod(PED_LIBRE, SOL_LIBRE), "VALID");
}

#[test]
fn r10() {
    // C es cuadrada y fija: girarla falla igualmente.
    let s = sub(
        SOL_LIBRE,
        r#""pieza":"C","x":720,"y":15,"girada":false"#,
        r#""pieza":"C","x":720,"y":15,"girada":true"#,
    );
    assert_eq!(cod(PED_LIBRE, &s), "R10");
    // A tiene giro90 y aparece girada en el ejemplo.
    assert_eq!(cod(PED_LIBRE, SOL_LIBRE), "VALID");
}

#[test]
fn r11() {
    let b1 = r#"{"pieza":"B","x":10,"y":15,"girada":false}"#;
    for (x, y) in [
        (-1, 15),
        (10, -1),
        (1_000_001, 15),
        (10, 1_000_001),
        (i64::MIN, 15),
    ] {
        assert_eq!(
            cod(PED_LIBRE, &sub(SOL_LIBRE, b1, &col("B", x, y, false))),
            "R11",
            "({x},{y})"
        );
    }
    assert_eq!(cod(PED_LIBRE, SOL_LIBRE), "VALID");
}

#[test]
fn r12() {
    let c = r#"{"pieza":"C","x":720,"y":15,"girada":false}"#;
    let a = r#"{"pieza":"A","x":10,"y":15,"girada":false}"#;
    let b = r#"{"pieza":"B","x":415,"y":420,"girada":false}"#;
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, a, &col("A", 9, 15, false))),
        "R12"
    );
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, c, &col("C", 781, 15, false))),
        "R12"
    );
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, c, &col("C", 720, 14, false))),
        "R12"
    );
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, b, &col("B", 415, 496, false))),
        "R12"
    );
    // Tocar los bordes de U es válido (C acaba en 980 = W − mD).
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, c, &col("C", 780, 15, false))),
        "VALID"
    );
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, b, &col("B", 415, 495, false))),
        "VALID"
    );
}

#[test]
fn r13() {
    let b = r#"{"pieza":"B","x":415,"y":420,"girada":false}"#;
    // Solape de 1 unidad con A girada [415,715]x[15,415].
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, b, &col("B", 415, 414, false))),
        "R13"
    );
    // Con K = 0, tocarse es válido.
    let p0 = sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":0"#);
    assert_eq!(
        cod(&p0, &sub(SOL_LIBRE, b, &col("B", 415, 415, false))),
        "VALID"
    );
    // Misma pieza dos veces en la misma posición.
    let p = ped(P10, 0, "libre", &pz("P", 2, 2, 2, "fija"));
    let s = sol(
        &plancha(&[col("P", 0, 0, false), col("P", 0, 0, false)]),
        8,
        100,
    );
    assert_eq!(cod(&p, &s), "R13");
}

#[test]
fn r13_tras_pieza_larga() {
    // La primera huella es larga; la tercera solapa con ella y la segunda no.
    let p = ped(
        P10,
        0,
        "libre",
        &[pz("L", 10, 1, 1, "fija"), pz("Q", 1, 1, 2, "fija")].join(","),
    );
    let s = sol(
        &plancha(&[
            col("L", 0, 0, false),
            col("Q", 1, 5, false),
            col("Q", 8, 0, false),
        ]),
        12,
        100,
    );
    assert_eq!(cod(&p, &s), "R13");
}

#[test]
fn r14() {
    let b = r#"{"pieza":"B","x":415,"y":420,"girada":false}"#;
    // Hueco de 4 < K = 5.
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, b, &col("B", 415, 419, false))),
        "R14"
    );
    // Hueco exacto de K (ejemplo) y piezas pegadas a los bordes de U: válido.
    assert_eq!(cod(PED_LIBRE, SOL_LIBRE), "VALID");
    // Separadas en diagonal: basta la separación en un eje.
    let p = ped(P10, 3, "libre", &pz("P", 2, 2, 2, "fija"));
    let s = sol(
        &plancha(&[col("P", 0, 0, false), col("P", 5, 1, false)]),
        8,
        100,
    );
    assert_eq!(cod(&p, &s), "VALID");
    let s = sol(
        &plancha(&[col("P", 0, 0, false), col("P", 4, 1, false)]),
        8,
        100,
    );
    assert_eq!(cod(&p, &s), "R14");
}

#[test]
fn reglas_se_comprueban_en_todas_las_planchas_en_orden() {
    // R12 en la plancha 0 y R11 en la plancha 1: se informa R11.
    let s = sub(
        SOL_LIBRE,
        r#"{"pieza":"C","x":720,"y":15,"girada":false}"#,
        &col("C", 781, 15, false),
    );
    let s = sub(
        &s,
        r#"{"pieza":"B","x":10,"y":15,"girada":false}"#,
        &col("B", -1, 15, false),
    );
    assert_eq!(cod(PED_LIBRE, &s), "R11");
}

// ---------------------------------------------------------------------------
// R15–R20: guillotina de 2 etapas

#[test]
fn r15() {
    let s = sub(SOL_G2, r#","arbol":{"tipo":"pieza","colocacion":0}"#, "");
    assert_eq!(cod(PED_G2, &s), "R15");
    assert_eq!(cod(PED_G2, SOL_G2), "VALID");
}

#[test]
fn r16() {
    let casos = [
        // El primer hijo no empieza en el inicio de la región (15 = mInf).
        (
            r#"{"desde":15,"hasta":415,"tipo":"corte""#,
            r#"{"desde":16,"hasta":415,"tipo":"corte""#,
        ),
        // El último acaba más de K antes del final (695 = H − mSup, K = 5).
        (
            r#"{"desde":625,"hasta":695,"tipo":"desperdicio"}"#,
            r#"{"desde":625,"hasta":689,"tipo":"desperdicio"}"#,
        ),
        // El último acaba después del final.
        (
            r#"{"desde":625,"hasta":695,"tipo":"desperdicio"}"#,
            r#"{"desde":625,"hasta":696,"tipo":"desperdicio"}"#,
        ),
        // Hueco distinto de K.
        (
            r#"{"desde":420,"hasta":620,"tipo":"pieza","colocacion":2}"#,
            r#"{"desde":421,"hasta":620,"tipo":"pieza","colocacion":2}"#,
        ),
        // Hueco distinto de K en profundidad 2.
        (
            r#"{"desde":720,"hasta":980,"tipo":"desperdicio"}"#,
            r#"{"desde":719,"hasta":980,"tipo":"desperdicio"}"#,
        ),
        // Valores extremos: sin desbordamiento.
        (
            r#"{"desde":625,"hasta":695,"tipo":"desperdicio"}"#,
            r#"{"desde":9223372036854775807,"hasta":-9223372036854775808,"tipo":"desperdicio"}"#,
        ),
        // Un solo hijo (m = 1) en un nodo de profundidad 2.
        (
            r#"{"desde":15,"hasta":695,"tipo":"corte","cortes":"verticales","hijos":[{"desde":10,"hasta":310,"tipo":"pieza","colocacion":0},{"desde":315,"hasta":615,"tipo":"pieza","colocacion":1},{"desde":620,"hasta":977,"tipo":"desperdicio"}]}"#,
            r#"{"desde":15,"hasta":695,"tipo":"corte","cortes":"verticales","hijos":[{"desde":10,"hasta":980,"tipo":"desperdicio"}]}"#,
        ),
        // Sin hijos.
        (
            r#""arbol":{"tipo":"pieza","colocacion":0}"#,
            r#""arbol":{"tipo":"corte","cortes":"horizontales","hijos":[]}"#,
        ),
        // Hijo de longitud 0 (e_j = s_j).
        (
            r#""arbol":{"tipo":"pieza","colocacion":0}"#,
            r#""arbol":{"tipo":"corte","cortes":"horizontales","hijos":[{"desde":15,"hasta":15,"tipo":"desperdicio"},{"desde":20,"hasta":695,"tipo":"pieza","colocacion":0}]}"#,
        ),
        // Hijo de longitud negativa.
        (
            r#""arbol":{"tipo":"pieza","colocacion":0}"#,
            r#""arbol":{"tipo":"corte","cortes":"horizontales","hijos":[{"desde":15,"hasta":10,"tipo":"desperdicio"},{"desde":15,"hasta":695,"tipo":"pieza","colocacion":0}]}"#,
        ),
    ];
    for (de, a) in casos {
        assert_eq!(cod(PED_G2, &sub(SOL_G2, de, a)), "R16", "{a}");
    }
    assert_eq!(cod(PED_G2, SOL_G2), "VALID");
}

#[test]
fn r16_kerf_cero() {
    let p = ped(P10, 0, "g2", &pz("P", 10, 5, 2, "fija"));
    let arbol = r#"{"tipo":"corte","cortes":"horizontales","hijos":[{"desde":0,"hasta":5,"tipo":"pieza","colocacion":0},{"desde":5,"hasta":10,"tipo":"pieza","colocacion":1}]}"#;
    let s = sol(
        &plancha_g2(&[col("P", 0, 0, false), col("P", 0, 5, false)], arbol),
        100,
        100,
    );
    assert_eq!(cod(&p, &s), "VALID");
    let p1 = ped(P10, 1, "g2", &pz("P", 10, 4, 2, "fija"));
    let s1 = sol(
        &plancha_g2(&[col("P", 0, 0, false), col("P", 0, 5, false)], arbol),
        80,
        100,
    );
    assert_eq!(cod(&p1, &s1), "R16");
}

/// Caso de los textos aprobados de R16 (raíz con un hijo y sobrante final): plancha de 10×10
/// con márgenes (mI, mD, mInf, mSup), corte g2, piezas fijas de cantidad 1 en el orden de
/// `piezas`, una sola plancha con una colocación por pieza en `pos` (sin girar) y `arbol`.
fn caso_g2_10(
    kerf: i64,
    m: [i64; 4],
    piezas: &[(i64, i64)],
    pos: &[(i64, i64)],
    arbol: &str,
) -> String {
    let plancha = format!(
        r#"{{"ancho":10,"alto":10,"margenes":{{"izquierdo":{},"derecho":{},"inferior":{},"superior":{}}}}}"#,
        m[0], m[1], m[2], m[3]
    );
    let tipos: Vec<String> = piezas
        .iter()
        .enumerate()
        .map(|(i, &(w, h))| pz(&format!("P{i}"), w, h, 1, "fija"))
        .collect();
    let p = ped(&plancha, kerf, "g2", &tipos.join(","));
    let cols: Vec<String> = pos
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| col(&format!("P{i}"), x, y, false))
        .collect();
    let num: i64 = piezas.iter().map(|&(w, h)| w * h).sum();
    let den = (10 - m[0] - m[1]) * (10 - m[2] - m[3]);
    let s = sol(&plancha_g2(&cols, arbol), num, den);
    cod(&p, &s)
}

/// Raíz horizontal con los hijos dados.
fn raiz_h(hijos: &str) -> String {
    format!(r#"{{"tipo":"corte","cortes":"horizontales","hijos":[{hijos}]}}"#)
}

const SIN_M: [i64; 4] = [0, 0, 0, 0];

#[test]
fn r16_texto_raiz_m1_y_sobrante_final() {
    // REGLAS.md R16: m ≥ 1 en la raíz y f − K ≤ e_m ≤ f. Casos aprobados V1–V9, I1–I6.
    let h = |d: i64, e: i64, c: i64| {
        format!(r#"{{"desde":{d},"hasta":{e},"tipo":"pieza","colocacion":{c}}}"#)
    };
    let w = |d: i64, e: i64| format!(r#"{{"desde":{d},"hasta":{e},"tipo":"desperdicio"}}"#);
    let v = |d: i64, e: i64, hijos: &str| {
        format!(
            r#"{{"desde":{d},"hasta":{e},"tipo":"corte","cortes":"verticales","hijos":[{hijos}]}}"#
        )
    };
    let casos: Vec<(&str, String, &str)> = vec![
        (
            "V1",
            caso_g2_10(2, SIN_M, &[(10, 9)], &[(0, 0)], &raiz_h(&h(0, 9, 0))),
            "VALID",
        ),
        (
            "V2",
            caso_g2_10(2, SIN_M, &[(10, 8)], &[(0, 0)], &raiz_h(&h(0, 8, 0))),
            "VALID",
        ),
        (
            "V3",
            caso_g2_10(2, SIN_M, &[(9, 9)], &[(0, 0)], &raiz_h(&h(0, 9, 0))),
            "VALID",
        ),
        (
            "V4",
            caso_g2_10(
                2,
                SIN_M,
                &[(4, 9), (3, 9)],
                &[(0, 0), (6, 0)],
                &raiz_h(&v(0, 9, &format!("{},{}", h(0, 4, 0), h(6, 9, 1)))),
            ),
            "VALID",
        ),
        (
            "V5",
            caso_g2_10(
                2,
                SIN_M,
                &[(10, 7)],
                &[(0, 0)],
                &raiz_h(&format!("{},{}", h(0, 7, 0), w(9, 10))),
            ),
            "VALID",
        ),
        (
            "V6",
            caso_g2_10(
                2,
                SIN_M,
                &[(10, 4), (10, 3)],
                &[(0, 0), (0, 6)],
                &raiz_h(&format!("{},{}", h(0, 4, 0), h(6, 9, 1))),
            ),
            "VALID",
        ),
        (
            "V7",
            caso_g2_10(2, [0, 0, 0, 1], &[(10, 8)], &[(0, 0)], &raiz_h(&h(0, 8, 0))),
            "VALID",
        ),
        (
            "V8",
            caso_g2_10(
                2,
                [0, 1, 0, 0],
                &[(4, 9), (2, 9)],
                &[(0, 0), (6, 0)],
                &raiz_h(&v(0, 9, &format!("{},{}", h(0, 4, 0), h(6, 8, 1)))),
            ),
            "VALID",
        ),
        (
            "V9",
            caso_g2_10(
                2,
                SIN_M,
                &[(10, 5)],
                &[(0, 0)],
                &raiz_h(&format!("{},{}", h(0, 5, 0), w(7, 9))),
            ),
            "VALID",
        ),
        (
            "raíz con un hijo vertical, K = 0",
            caso_g2_10(
                0,
                SIN_M,
                &[(4, 10)],
                &[(0, 0)],
                &raiz_h(&v(0, 10, &format!("{},{}", h(0, 4, 0), w(4, 10)))),
            ),
            "VALID",
        ),
        (
            "I1",
            caso_g2_10(2, SIN_M, &[(10, 7)], &[(0, 0)], &raiz_h(&h(0, 7, 0))),
            "R16",
        ),
        (
            "I2",
            caso_g2_10(0, SIN_M, &[(10, 9)], &[(0, 0)], &raiz_h(&h(0, 9, 0))),
            "R16",
        ),
        (
            "I3",
            caso_g2_10(
                2,
                SIN_M,
                &[(10, 7)],
                &[(0, 0)],
                &raiz_h(&format!("{},{}", h(0, 7, 0), w(9, 12))),
            ),
            "R16",
        ),
        (
            "I4",
            caso_g2_10(2, SIN_M, &[(10, 9)], &[(0, 1)], &raiz_h(&h(1, 10, 0))),
            "R16",
        ),
        (
            "I5",
            caso_g2_10(
                2,
                SIN_M,
                &[(9, 9)],
                &[(0, 0)],
                &raiz_h(&v(0, 9, &h(0, 9, 0))),
            ),
            "R16",
        ),
        (
            "I6",
            caso_g2_10(
                2,
                SIN_M,
                &[(3, 9), (2, 9)],
                &[(0, 0), (5, 0)],
                &raiz_h(&v(0, 9, &format!("{},{}", h(0, 3, 0), h(5, 7, 1)))),
            ),
            "R16",
        ),
        (
            "raíz vertical con un hijo",
            caso_g2_10(
                2,
                SIN_M,
                &[(10, 10)],
                &[(0, 0)],
                r#"{"tipo":"corte","cortes":"verticales","hijos":[{"desde":0,"hasta":10,"tipo":"pieza","colocacion":0}]}"#,
            ),
            "R17",
        ),
        (
            "raíz sin hijos",
            caso_g2_10(2, SIN_M, &[(10, 9)], &[(0, 0)], &raiz_h("")),
            "R16",
        ),
    ];
    for (nombre, obtenido, esperado) in casos {
        assert_eq!(obtenido, esperado, "{nombre}");
    }
}

#[test]
fn formato_raiz_con_un_solo_hijo() {
    // FORMATO.md §3.2, «Raíz con un solo hijo».
    // Hijo = U entera: la primera etapa no corta.
    let hoja_u = r#"{"desde":0,"hasta":10,"tipo":"pieza","colocacion":0}"#;
    assert_eq!(
        caso_g2_10(2, SIN_M, &[(10, 10)], &[(0, 0)], &raiz_h(hoja_u)),
        "VALID"
    );
    // Hoja «pieza» con recorte en x; en y coincide con [desde, hasta].
    assert_eq!(
        caso_g2_10(2, SIN_M, &[(6, 10)], &[(0, 0)], &raiz_h(hoja_u)),
        "VALID"
    );
    // Recortarla en y no vale: los cortes que la crearon son los horizontales de la raíz.
    assert_eq!(
        caso_g2_10(2, SIN_M, &[(10, 6)], &[(0, 0)], &raiz_h(hoja_u)),
        "R19"
    );
    // Nodo hijo con cortes horizontales: R17.
    let nodo_h = r#"{"desde":0,"hasta":10,"tipo":"corte","cortes":"horizontales","hijos":[{"desde":0,"hasta":4,"tipo":"pieza","colocacion":0},{"desde":6,"hasta":10,"tipo":"desperdicio"}]}"#;
    assert_eq!(
        caso_g2_10(2, SIN_M, &[(10, 4)], &[(0, 0)], &raiz_h(nodo_h)),
        "R17"
    );
    // Una franja con una sola pieza como nodo de un hijo: R16.
    let nodo_1 = r#"{"desde":0,"hasta":10,"tipo":"corte","cortes":"verticales","hijos":[{"desde":0,"hasta":10,"tipo":"pieza","colocacion":0}]}"#;
    assert_eq!(
        caso_g2_10(2, SIN_M, &[(10, 10)], &[(0, 0)], &raiz_h(nodo_1)),
        "R16"
    );
    // Hoja «desperdicio» como hijo único: colocación sin hoja (R20).
    let desp = r#"{"desde":0,"hasta":10,"tipo":"desperdicio"}"#;
    assert_eq!(
        caso_g2_10(2, SIN_M, &[(10, 10)], &[(0, 0)], &raiz_h(desp)),
        "R20"
    );
    // … o plancha sin colocaciones (R7).
    let p = ped(P10, 2, "g2", &pz("P", 10, 10, 1, "fija"));
    let s = sol(&plancha_g2(&[], &raiz_h(desp)), 0, 100);
    assert_eq!(cod(&p, &s), "R7");
}

#[test]
fn formato_sobrante_final() {
    // FORMATO.md §3.2, «Sobrante final»: el ejemplo literal.
    let p = ped(P10, 2, "g2", &pz("P", 10, 9, 1, "fija"));
    let arbol = r#"{ "tipo": "corte", "cortes": "horizontales", "hijos": [ { "desde": 0, "hasta": 9, "tipo": "pieza", "colocacion": 0 } ] }"#;
    let s = sol(&plancha_g2(&[col("P", 0, 0, false)], arbol), 90, 100);
    assert_eq!(cod(&p, &s), "VALID");
    // Hasta K antes del fin, no más.
    let h = |e: i64| format!(r#"{{"desde":0,"hasta":{e},"tipo":"pieza","colocacion":0}}"#);
    assert_eq!(
        caso_g2_10(2, SIN_M, &[(10, 8)], &[(0, 0)], &raiz_h(&h(8))),
        "VALID"
    );
    assert_eq!(
        caso_g2_10(2, SIN_M, &[(10, 7)], &[(0, 0)], &raiz_h(&h(7))),
        "R16"
    );
    // Con K = 0 acaba siempre en el fin.
    assert_eq!(
        caso_g2_10(0, SIN_M, &[(10, 9)], &[(0, 0)], &raiz_h(&h(9))),
        "R16"
    );
    // Un sobrante mayor que K se declara como desperdicio después del kerf.
    let con_desp = format!(r#"{},{{"desde":9,"hasta":10,"tipo":"desperdicio"}}"#, h(7));
    assert_eq!(
        caso_g2_10(2, SIN_M, &[(10, 7)], &[(0, 0)], &raiz_h(&con_desp)),
        "VALID"
    );
    // El kerf que pasa de U cae en el margen (mSup = 1).
    assert_eq!(
        caso_g2_10(2, [0, 0, 0, 1], &[(10, 7)], &[(0, 0)], &raiz_h(&h(7))),
        "VALID"
    );
    // Al inicio no hay sobrante.
    let tarde = r#"{"desde":1,"hasta":10,"tipo":"pieza","colocacion":0}"#;
    assert_eq!(
        caso_g2_10(2, SIN_M, &[(10, 9)], &[(0, 1)], &raiz_h(tarde)),
        "R16"
    );
}

#[test]
fn r17() {
    // Raíz con cortes verticales.
    let p = ped(P10, 0, "g2", &pz("P", 5, 10, 2, "fija"));
    let arbol = r#"{"tipo":"corte","cortes":"verticales","hijos":[{"desde":0,"hasta":5,"tipo":"pieza","colocacion":0},{"desde":5,"hasta":10,"tipo":"pieza","colocacion":1}]}"#;
    let s = sol(
        &plancha_g2(&[col("P", 0, 0, false), col("P", 5, 0, false)], arbol),
        100,
        100,
    );
    assert_eq!(cod(&p, &s), "R17");

    // Nodo de profundidad 2 con cortes horizontales.
    let p = ped(P10, 0, "g2", &pz("P", 10, 5, 1, "fija"));
    let arbol = r#"{"tipo":"corte","cortes":"horizontales","hijos":[{"desde":0,"hasta":5,"tipo":"corte","cortes":"horizontales","hijos":[{"desde":0,"hasta":3,"tipo":"desperdicio"},{"desde":3,"hasta":5,"tipo":"desperdicio"}]},{"desde":5,"hasta":10,"tipo":"pieza","colocacion":0}]}"#;
    let s = sol(&plancha_g2(&[col("P", 0, 5, false)], arbol), 50, 100);
    assert_eq!(cod(&p, &s), "R17");

    // Lo mismo con cortes verticales en profundidad 2: válido.
    let arbol = r#"{"tipo":"corte","cortes":"horizontales","hijos":[{"desde":0,"hasta":5,"tipo":"corte","cortes":"verticales","hijos":[{"desde":0,"hasta":3,"tipo":"desperdicio"},{"desde":3,"hasta":10,"tipo":"desperdicio"}]},{"desde":5,"hasta":10,"tipo":"pieza","colocacion":0}]}"#;
    let s = sol(&plancha_g2(&[col("P", 0, 5, false)], arbol), 50, 100);
    assert_eq!(cod(&p, &s), "VALID");
}

#[test]
fn r18() {
    let p = ped(P10, 0, "g2", &pz("P", 10, 5, 1, "fija"));
    let arbol = |interno: &str| {
        format!(
            r#"{{"tipo":"corte","cortes":"horizontales","hijos":[{{"desde":0,"hasta":5,"tipo":"pieza","colocacion":0}},{{"desde":5,"hasta":10,"tipo":"corte","cortes":"verticales","hijos":[{interno},{{"desde":5,"hasta":10,"tipo":"desperdicio"}}]}}]}}"#
        )
    };
    let profundo = r#"{"desde":0,"hasta":5,"tipo":"corte","cortes":"horizontales","hijos":[{"desde":5,"hasta":7,"tipo":"desperdicio"},{"desde":7,"hasta":10,"tipo":"desperdicio"}]}"#;
    let s = sol(
        &plancha_g2(&[col("P", 0, 0, false)], &arbol(profundo)),
        50,
        100,
    );
    assert_eq!(cod(&p, &s), "R18");
    let hoja = r#"{"desde":0,"hasta":5,"tipo":"desperdicio"}"#;
    let s = sol(&plancha_g2(&[col("P", 0, 0, false)], &arbol(hoja)), 50, 100);
    assert_eq!(cod(&p, &s), "VALID");
}

#[test]
fn r19() {
    // Huella que no empieza en el inicio de la hoja (B en x = 20, hoja desde x = 10).
    let b = r#"{"pieza":"B","x":10,"y":420,"girada":false}"#;
    assert_eq!(
        cod(PED_G2, &sub(SOL_G2, b, &col("B", 20, 420, false))),
        "R19"
    );
    // Huella más corta que la hoja en el eje de los cortes que la crearon (A girada: 300 en x
    // dentro de la hoja [10,410]).
    let a = r#"{"pieza":"A","x":10,"y":15,"girada":false}"#;
    assert_eq!(cod(PED_G2, &sub(SOL_G2, a, &col("A", 10, 15, true))), "R19");
    // Raíz hoja cuya huella no es U.
    let p = sub(
        PED_G2,
        r#""ancho":970,"alto":680"#,
        r#""ancho":970,"alto":670"#,
    );
    assert_eq!(cod(&p, SOL_G2), "R19");
    // Dos hojas que apuntan a la misma colocación: la segunda no encaja (R19 antes que R20).
    let s = sub(
        SOL_G2,
        r#""hasta":715,"tipo":"pieza","colocacion":1"#,
        r#""hasta":715,"tipo":"pieza","colocacion":0"#,
    );
    assert_eq!(cod(PED_G2, &s), "R19");
    // Ejemplo con recortes permitidos.
    assert_eq!(cod(PED_G2, SOL_G2), "VALID");
}

#[test]
fn r19_supera_la_hoja_en_el_otro_eje() {
    let arbol = r#"{"tipo":"corte","cortes":"horizontales","hijos":[{"desde":0,"hasta":5,"tipo":"corte","cortes":"verticales","hijos":[{"desde":0,"hasta":4,"tipo":"pieza","colocacion":0},{"desde":4,"hasta":10,"tipo":"desperdicio"}]},{"desde":5,"hasta":10,"tipo":"desperdicio"}]}"#;
    let caso = |alto: i64| {
        let p = ped(P10, 0, "g2", &pz("P", 4, alto, 1, "fija"));
        let s = sol(&plancha_g2(&[col("P", 0, 0, false)], arbol), 4 * alto, 100);
        cod(&p, &s)
    };
    assert_eq!(caso(6), "R19");
    assert_eq!(caso(5), "VALID");
    assert_eq!(caso(3), "VALID");
}

#[test]
fn r20() {
    let raiz1 = r#""arbol":{"tipo":"pieza","colocacion":0}"#;
    for idx in ["1", "-1", "9223372036854775807"] {
        let s = sub(
            SOL_G2,
            raiz1,
            &format!(r#""arbol":{{"tipo":"pieza","colocacion":{idx}}}"#),
        );
        assert_eq!(cod(PED_G2, &s), "R20", "{idx}");
    }
    // Colocación que ninguna hoja referencia.
    let s = sub(
        SOL_G2,
        r#"{"desde":420,"hasta":620,"tipo":"pieza","colocacion":2}"#,
        r#"{"desde":420,"hasta":620,"tipo":"desperdicio"}"#,
    );
    assert_eq!(cod(PED_G2, &s), "R20");
    assert_eq!(cod(PED_G2, SOL_G2), "VALID");
}

// ---------------------------------------------------------------------------
// R21–R22

#[test]
fn r21() {
    let ap = r#""aprovechamiento":{"num":460000,"den":1319200}"#;
    for (n, d) in [
        (460_001, 1_319_200),
        (460_000, 1_319_201),
        (230_000, 659_600),
        (-460_000, -1_319_200),
    ] {
        let s = sub(
            SOL_LIBRE,
            ap,
            &format!(r#""aprovechamiento":{{"num":{n},"den":{d}}}"#),
        );
        assert_eq!(cod(PED_LIBRE, &s), "R21", "{n}/{d}");
    }
    assert_eq!(cod(PED_LIBRE, SOL_LIBRE), "VALID");
}

#[test]
fn r22() {
    // No se puede provocar con una entrada que cumpla R1–R21; se prueba la comprobación.
    use validator_a::reglas::r22;
    assert!(r22(2, 959_600, 970, 680).is_ok());
    let e = r22(1, 959_600, 970, 680).unwrap_err();
    assert_eq!(e.codigo.to_string(), "R22");
    assert_eq!(
        validator_a::linea("c", &Err(e)),
        "ERROR c R22 fallo del juez"
    );
}

// ---------------------------------------------------------------------------
// Errores de formato (F), FORMATO.md §5.2

#[test]
fn f_json_invalido() {
    assert_eq!(cod("{", SOL_LIBRE), "F");
    assert_eq!(cod(PED_LIBRE, &SOL_LIBRE[..SOL_LIBRE.len() - 1]), "F");
    assert_eq!(cod(&format!("{PED_LIBRE}x"), SOL_LIBRE), "F");
    assert_eq!(
        cod(&sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":05"#), SOL_LIBRE),
        "F"
    );
    assert_eq!(
        cod(&sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":+5"#), SOL_LIBRE),
        "F"
    );
    // Válido: espacios y orden de campos libres.
    let p = sub(
        PED_LIBRE,
        r#"{"formato":"retall-pedido/1","id":"ejemplo-libre","#,
        "\n{ \"id\" :\t\"ejemplo-libre\" ,\r\n \"formato\":\"retall-pedido/1\",",
    );
    assert_eq!(cod(&format!("{p}\n\n"), SOL_LIBRE), "VALID");
}

#[test]
fn f_utf8() {
    let mut p = PED_LIBRE.as_bytes().to_vec();
    let i = PED_LIBRE.find(r#""mm""#).unwrap() + 1;
    p[i] = 0xFF;
    assert_eq!(cod_bytes(&p, SOL_LIBRE.as_bytes()), "F");
    // Unidad con texto UTF-8 válido.
    let p = sub(
        PED_LIBRE,
        r#""unidad":"mm""#,
        r#""unidad":"milímetros ü 毫米""#,
    );
    assert_eq!(cod(&p, SOL_LIBRE), "VALID");
}

#[test]
fn f_raiz_no_objeto() {
    assert_eq!(cod("[]", SOL_LIBRE), "F");
    assert_eq!(cod(PED_LIBRE, "\"x\""), "F");
    assert_eq!(cod(PED_LIBRE, &format!("[{SOL_LIBRE}]")), "F");
}

#[test]
fn f_claves_duplicadas() {
    assert_eq!(
        cod(
            &sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":5,"kerf":5"#),
            SOL_LIBRE
        ),
        "F"
    );
    let s = sub(
        SOL_LIBRE,
        r#"{"pieza":"C","x":720,"y":15,"girada":false}"#,
        r#"{"pieza":"C","x":720,"x":720,"y":15,"girada":false}"#,
    );
    assert_eq!(cod(PED_LIBRE, &s), "F");
    // La misma clave en objetos distintos es válida (ya ocurre en el ejemplo).
    assert_eq!(cod(PED_LIBRE, SOL_LIBRE), "VALID");
}

/// FORMATO.md §5.2: BOM, sustitutos UTF-16 sin pareja y claves duplicadas después de
/// desescapar son errores de formato.
#[test]
fn f_bom_sustitutos_sueltos_y_claves_desescapadas() {
    assert_eq!(cod(&format!("\u{feff}{PED_LIBRE}"), SOL_LIBRE), "F");
    assert_eq!(cod(PED_LIBRE, &format!("\u{feff}{SOL_LIBRE}")), "F");
    let unidad = |u: &str| sub(PED_LIBRE, r#""unidad":"mm""#, &format!(r#""unidad":"{u}""#));
    // Pareja alto + bajo: válida.
    assert_eq!(cod(&unidad(r"\uD83D\uDE00"), SOL_LIBRE), "VALID");
    for u in [
        r"\uD800",
        r"\uDBFF",
        r"\uDC00",
        r"\uDFFF",
        r"x\uD800y",
        r"\uD800\u0041",
        r"\uD800\uD800",
        r"\uDC00\uD800",
    ] {
        assert_eq!(cod(&unidad(u), SOL_LIBRE), "F", "{u}");
    }
    // También en una clave de la solución.
    let s = sub(SOL_LIBRE, r#""formato""#, r#""\uDE00x":1,"formato""#);
    assert_eq!(cod(PED_LIBRE, &s), "F");
    // "kerf" y "k\u0065rf" son la misma clave.
    let dup = sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":5,"k\u0065rf":5"#);
    assert_eq!(cod(&dup, SOL_LIBRE), "F");
    let esc = sub(PED_LIBRE, r#""kerf":5"#, r#""k\u0065rf":5"#);
    assert_eq!(cod(&esc, SOL_LIBRE), "VALID");
}

/// Árbol en cadena: `n` nodos «corte» con un solo hijo cada uno y `hoja` al final.
fn cadena(n: usize, hoja: &str) -> String {
    let mut s = hoja.to_owned();
    for i in (0..n).rev() {
        let (iv, cortes) = if i == 0 {
            ("", "horizontales")
        } else {
            (r#""desde":0,"hasta":10,"#, "verticales")
        };
        s = format!(r#"{{{iv}"tipo":"corte","cortes":"{cortes}","hijos":[{s}]}}"#);
    }
    s
}

#[test]
fn f_profundidad() {
    // Solución: raíz 1, planchas 2, plancha 3, árbol 4; cada nodo «corte» suma 2 niveles.
    let p = ped(P10, 0, "g2", &pz("P", 10, 10, 1, "fija"));
    let hoja = r#"{"desde":0,"hasta":10,"tipo":"desperdicio"}"#;
    // 14 nodos «corte»: la hoja está en el nivel 4 + 2 × 14 = 32. No es F (falla R16).
    let s = sol(
        &plancha_g2(&[col("P", 0, 0, false)], &cadena(14, hoja)),
        100,
        100,
    );
    assert_eq!(cod(&p, &s), "R16");
    // Un array vacío más dentro: nivel 33.
    let hoja33 = r#"{"desde":0,"hasta":10,"tipo":"corte","cortes":"verticales","hijos":[]}"#;
    let s = sol(
        &plancha_g2(&[col("P", 0, 0, false)], &cadena(14, hoja33)),
        100,
        100,
    );
    assert_eq!(cod(&p, &s), "F");
    // Anidamiento enorme: F, sin pánico.
    let enorme = format!(r#"{{"a":{}{}}}"#, "[".repeat(100_000), "]".repeat(100_000));
    assert_eq!(cod(&enorme, SOL_LIBRE), "F");
}

#[test]
fn f_campo_ausente() {
    assert_eq!(cod(&sub(PED_LIBRE, r#","kerf":5"#, ""), SOL_LIBRE), "F");
    assert_eq!(cod(&sub(PED_LIBRE, r#","superior":5"#, ""), SOL_LIBRE), "F");
    assert_eq!(
        cod(&sub(PED_LIBRE, r#","giro":"fija"}]"#, "}]"), SOL_LIBRE),
        "F"
    );
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, r#","den":1319200"#, "")),
        "F"
    );
    let s = sub(
        SOL_LIBRE,
        r#"{"pieza":"C","x":720,"y":15,"girada":false}"#,
        r#"{"pieza":"C","x":720,"y":15}"#,
    );
    assert_eq!(cod(PED_LIBRE, &s), "F");
    // `margenes` es opcional: sin él valen 0 (U = [0,1000]x[0,700]).
    let p = sub(
        PED_LIBRE,
        r#","margenes":{"izquierdo":10,"derecho":20,"inferior":15,"superior":5}"#,
        "",
    );
    let s = sub(SOL_LIBRE, r#""den":1319200"#, r#""den":1400000"#);
    assert_eq!(cod(&p, &s), "VALID");
}

#[test]
fn f_campo_desconocido() {
    assert_eq!(
        cod(
            &sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":5,"semilla":1"#),
            SOL_LIBRE
        ),
        "F"
    );
    assert_eq!(
        cod(
            &sub(PED_LIBRE, r#""ancho":1000,"#, r#""ancho":1000,"grosor":3,"#),
            SOL_LIBRE
        ),
        "F"
    );
    assert_eq!(
        cod(
            PED_LIBRE,
            &sub(
                SOL_LIBRE,
                r#""den":1319200}"#,
                r#""den":1319200},"tiempo":3"#
            )
        ),
        "F"
    );
    let s = sub(SOL_LIBRE, r#""girada":true}"#, r#""girada":true,"rot":90}"#);
    assert_eq!(cod(PED_LIBRE, &s), "F");
    let s = sub(
        SOL_LIBRE,
        r#""planchas":[{"colocaciones""#,
        r#""planchas":[{"id":1,"colocaciones""#,
    );
    assert_eq!(cod(PED_LIBRE, &s), "F");
    // Campo de otro tipo de nodo en una hoja.
    let s = sub(
        SOL_G2,
        r#"{"tipo":"pieza","colocacion":0}"#,
        r#"{"tipo":"pieza","colocacion":0,"cortes":"verticales"}"#,
    );
    assert_eq!(cod(PED_G2, &s), "F");
    let s = sub(
        SOL_G2,
        r#"{"desde":625,"hasta":695,"tipo":"desperdicio"}"#,
        r#"{"desde":625,"hasta":695,"tipo":"desperdicio","colocacion":0}"#,
    );
    assert_eq!(cod(PED_G2, &s), "F");
}

#[test]
fn f_null() {
    assert_eq!(
        cod(&sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":null"#), SOL_LIBRE),
        "F"
    );
    let p = sub(
        PED_LIBRE,
        r#""margenes":{"izquierdo":10,"derecho":20,"inferior":15,"superior":5}"#,
        r#""margenes":null"#,
    );
    assert_eq!(cod(&p, SOL_LIBRE), "F");
    assert_eq!(
        cod(
            PED_G2,
            &sub(
                SOL_G2,
                r#""arbol":{"tipo":"pieza","colocacion":0}"#,
                r#""arbol":null"#
            )
        ),
        "F"
    );
    // Con corte libre, `arbol: null` tampoco es «ausente».
    let s = sub(
        SOL_LIBRE,
        r#"{"colocaciones":[{"pieza":"B","x":10"#,
        r#"{"arbol":null,"colocaciones":[{"pieza":"B","x":10"#,
    );
    assert_eq!(cod(PED_LIBRE, &s), "F");
}

#[test]
fn f_tipo_incorrecto() {
    for (de, a) in [
        (r#""kerf":5"#, r#""kerf":"5""#),
        (r#""kerf":5"#, r#""kerf":true"#),
        (r#""unidad":"mm""#, r#""unidad":5"#),
        (r#""corte":"libre""#, r#""corte":["libre"]"#),
        (r#""id":"C""#, r#""id":3"#),
    ] {
        assert_eq!(cod(&sub(PED_LIBRE, de, a), SOL_LIBRE), "F", "{a}");
    }
    let corte = PED_LIBRE.find(r#""piezas":"#).unwrap();
    let piezas_obj = format!(r#"{}"piezas":{{}}}}"#, &PED_LIBRE[..corte]);
    assert_eq!(cod(&piezas_obj, SOL_LIBRE), "F");
    assert_eq!(
        cod(
            PED_LIBRE,
            &sub(SOL_LIBRE, r#""girada":true"#, r#""girada":1"#)
        ),
        "F"
    );
    assert_eq!(
        cod(
            PED_LIBRE,
            &sub(SOL_LIBRE, r#""girada":true"#, r#""girada":"true""#)
        ),
        "F"
    );
    assert_eq!(
        cod(
            PED_LIBRE,
            &sub(SOL_LIBRE, r#""num":460000"#, r#""num":"460000""#)
        ),
        "F"
    );
    assert_eq!(
        cod(
            PED_G2,
            &sub(SOL_G2, r#"{"tipo":"pieza","colocacion":0}"#, "5")
        ),
        "F"
    );
    assert_eq!(
        cod(
            PED_G2,
            &sub(
                SOL_G2,
                r#"{"tipo":"pieza","colocacion":0}"#,
                r#"{"tipo":"pieza","colocacion":"0"}"#
            )
        ),
        "F"
    );
    assert_eq!(
        cod(
            PED_G2,
            &sub(
                SOL_G2,
                r#"{"tipo":"pieza","colocacion":0}"#,
                r#"{"colocacion":0}"#
            )
        ),
        "F"
    );
}

#[test]
fn f_enteros() {
    for k in [
        "5.0",
        "5e0",
        "5E0",
        "0.5e1",
        "9223372036854775808",
        "-9223372036854775809",
        "-0.0",
        "-0e0",
    ] {
        let p = sub(PED_LIBRE, r#""kerf":5"#, &format!(r#""kerf":{k}"#));
        assert_eq!(cod(&p, SOL_LIBRE), "F", "{k}");
    }
    assert_eq!(
        cod(PED_LIBRE, &sub(SOL_LIBRE, r#""x":720"#, r#""x":720.0"#)),
        "F"
    );
    assert_eq!(
        cod(PED_G2, &sub(SOL_G2, r#""desde":625"#, r#""desde":6.25e2"#)),
        "F"
    );
    // Válidos como enteros: los extremos de i64 (los rechaza la regla, no el formato) y -0.
    let p = sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":-0"#);
    assert_eq!(cod(&p, SOL_LIBRE), "VALID");
    let p = sub(PED_LIBRE, r#""kerf":5"#, r#""kerf":9223372036854775807"#);
    assert_eq!(cod(&p, SOL_LIBRE), "R2");
    let s = sub(SOL_LIBRE, r#""x":720"#, r#""x":-9223372036854775808"#);
    assert_eq!(cod(PED_LIBRE, &s), "R11");
}

#[test]
fn f_identificador() {
    let mal = ["ejemplo libre", "", "a/b", "ñ", "a\"b", &"x".repeat(65)];
    for id in mal {
        let id_json = id.replace('"', "\\\"");
        let p = sub(
            PED_LIBRE,
            r#""id":"ejemplo-libre""#,
            &format!(r#""id":"{id_json}""#),
        );
        let s = sub(
            SOL_LIBRE,
            r#""pedido":"ejemplo-libre""#,
            &format!(r#""pedido":"{id_json}""#),
        );
        assert_eq!(cod(&p, &s), "F", "{id}");
    }
    let p = sub(PED_LIBRE, r#"{"id":"C""#, r#"{"id":"C C""#);
    assert_eq!(cod(&p, SOL_LIBRE), "F");
    assert_eq!(
        cod(
            PED_LIBRE,
            &sub(SOL_LIBRE, r#""pieza":"C""#, r#""pieza":"C ""#)
        ),
        "F"
    );
    // Válidos: 64 caracteres, todos los símbolos admitidos y un "-0" dentro de la cadena.
    for id in [&"x".repeat(64), "a._-Z9", "a-0"] {
        let p = sub(
            PED_LIBRE,
            r#""id":"ejemplo-libre""#,
            &format!(r#""id":"{id}""#),
        );
        let s = sub(
            SOL_LIBRE,
            r#""pedido":"ejemplo-libre""#,
            &format!(r#""pedido":"{id}""#),
        );
        assert_eq!(cod(&p, &s), "VALID", "{id}");
    }
}

#[test]
fn f_formato() {
    let p = sub(PED_LIBRE, r#""retall-pedido/1""#, r#""retall-pedido/2""#);
    assert_eq!(cod(&p, SOL_LIBRE), "F");
    let s = sub(
        SOL_LIBRE,
        r#""retall-solucion/1""#,
        r#""retall-solucion/2""#,
    );
    assert_eq!(cod(PED_LIBRE, &s), "F");
    let s = sub(SOL_LIBRE, r#""retall-solucion/1""#, r#""retall-pedido/1""#);
    assert_eq!(cod(PED_LIBRE, &s), "F");
}

#[test]
fn f_giro() {
    for g in ["Giro90", "giro180", ""] {
        let p = sub(
            PED_LIBRE,
            r#""cantidad":1,"giro":"fija""#,
            &format!(r#""cantidad":1,"giro":"{g}""#),
        );
        assert_eq!(cod(&p, SOL_LIBRE), "F", "{g}");
    }
}

#[test]
fn f_cortes() {
    let s = sub(
        SOL_G2,
        r#""hasta":415,"tipo":"corte","cortes":"verticales""#,
        r#""hasta":415,"tipo":"corte","cortes":"diagonales""#,
    );
    assert_eq!(cod(PED_G2, &s), "F");
    let s = sub(
        SOL_G2,
        r#""cortes":"horizontales","hijos":[{"desde":15,"hasta":415"#,
        r#""cortes":"horizontal","hijos":[{"desde":15,"hasta":415"#,
    );
    assert_eq!(cod(PED_G2, &s), "F");
}

#[test]
fn f_tipo_de_nodo() {
    let s = sub(
        SOL_G2,
        r#"{"desde":720,"hasta":980,"tipo":"desperdicio"}"#,
        r#"{"desde":720,"hasta":980,"tipo":"hoja"}"#,
    );
    assert_eq!(cod(PED_G2, &s), "F");
    let s = sub(
        SOL_G2,
        r#"{"tipo":"pieza","colocacion":0}"#,
        r#"{"tipo":"Pieza","colocacion":0}"#,
    );
    assert_eq!(cod(PED_G2, &s), "F");
}

#[test]
fn f_pedido_distinto() {
    let s = sub(
        SOL_LIBRE,
        r#""pedido":"ejemplo-libre""#,
        r#""pedido":"ejemplo-g2""#,
    );
    assert_eq!(cod(PED_LIBRE, &s), "F");
    let s = sub(
        SOL_LIBRE,
        r#""pedido":"ejemplo-libre""#,
        r#""pedido":"Ejemplo-libre""#,
    );
    assert_eq!(cod(PED_LIBRE, &s), "F");
}

#[test]
fn f_arbol_con_corte_libre() {
    let s = sub(
        SOL_LIBRE,
        r#"{"colocaciones":[{"pieza":"B","x":10,"y":15,"girada":false}]}"#,
        r#"{"colocaciones":[{"pieza":"B","x":10,"y":15,"girada":false}],"arbol":{"tipo":"desperdicio"}}"#,
    );
    assert_eq!(cod(PED_LIBRE, &s), "F");
}

#[test]
fn f_desde_hasta() {
    // En la raíz.
    let raiz = r#""arbol":{"tipo":"pieza","colocacion":0}"#;
    let s = sub(
        SOL_G2,
        raiz,
        r#""arbol":{"desde":15,"hasta":695,"tipo":"pieza","colocacion":0}"#,
    );
    assert_eq!(cod(PED_G2, &s), "F");
    let s = sub(
        SOL_G2,
        raiz,
        r#""arbol":{"hasta":695,"tipo":"pieza","colocacion":0}"#,
    );
    assert_eq!(cod(PED_G2, &s), "F");
    // Ausentes en otro nodo.
    let s = sub(
        SOL_G2,
        r#"{"desde":625,"hasta":695,"tipo":"desperdicio"}"#,
        r#"{"hasta":695,"tipo":"desperdicio"}"#,
    );
    assert_eq!(cod(PED_G2, &s), "F");
    let s = sub(
        SOL_G2,
        r#"{"desde":15,"hasta":415,"tipo":"corte""#,
        r#"{"desde":15,"tipo":"corte""#,
    );
    assert_eq!(cod(PED_G2, &s), "F");
}

#[test]
fn f_de_solucion_va_antes_que_r7() {
    let s = sub(
        SOL_LIBRE,
        &SOL_LIBRE[SOL_LIBRE.find(r#""planchas":"#).unwrap()
            ..SOL_LIBRE.find(r#","aprovechamiento""#).unwrap()],
        r#""planchas":[],"extra":1"#,
    );
    assert_eq!(cod(PED_LIBRE, &s), "F");
}

#[test]
fn f_de_pedido_va_antes_que_todo() {
    let p = sub(PED_LIBRE, r#""unidad":"mm""#, r#""unidad":"","x":1"#);
    assert_eq!(cod(&p, "no es JSON"), "F");
}

#[test]
fn g2_ausente_es_r15_y_no_f() {
    // Con corte g2, `arbol` ausente no es error de formato.
    let s = sub(SOL_G2, r#","arbol":{"tipo":"pieza","colocacion":0}"#, "");
    assert_eq!(cod(PED_G2, &s), "R15");
}
