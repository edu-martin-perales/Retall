//! Errores de formato (FORMATO.md §5.2): un caso válido y uno inválido por cada uno.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::{
    codigo, codigo_bytes, col, ejemplo, esperar, pedido, pieza, plancha, solucion, texto_ejemplo,
};
use serde_json::{Value, json};

fn libre() -> (Value, Value) {
    (
        ejemplo("ejemplo-libre.pedido"),
        ejemplo("ejemplo-libre.solucion"),
    )
}

fn g2() -> (Value, Value) {
    (ejemplo("ejemplo-g2.pedido"), ejemplo("ejemplo-g2.solucion"))
}

fn textos_libre() -> (String, String) {
    (
        texto_ejemplo("ejemplo-libre.pedido"),
        texto_ejemplo("ejemplo-libre.solucion"),
    )
}

/// Reemplaza un fragmento de texto exactamente una vez.
fn cambiar(t: &str, de: &str, a: &str) -> String {
    assert_eq!(t.matches(de).count(), 1, "fragmento {de:?}");
    t.replacen(de, a, 1)
}

#[test]
fn json_invalido() {
    let (p, s) = textos_libre();
    assert_eq!(codigo_bytes(p.as_bytes(), s.as_bytes()), "VALID");
    assert_eq!(codigo_bytes(b"{", s.as_bytes()), "F");
    assert_eq!(codigo_bytes(b"", s.as_bytes()), "F");
    assert_eq!(
        codigo_bytes(p.as_bytes(), &s.as_bytes()[..s.len() - 2]),
        "F"
    );
    let coma = cambiar(
        &s,
        "\"x\": 720, \"y\": 15,  \"girada\": false }",
        "\"x\": 720, \"y\": 15,  \"girada\": false },",
    );
    assert_eq!(codigo_bytes(p.as_bytes(), coma.as_bytes()), "F");
    // Contenido tras la raíz.
    assert_eq!(
        codigo_bytes(format!("{p} {{}}").as_bytes(), s.as_bytes()),
        "F"
    );
}

#[test]
fn utf8_invalido() {
    let (p, s) = textos_libre();
    // La unidad admite cualquier texto UTF-8.
    let p_ok = cambiar(&p, "\"unidad\": \"mm\"", "\"unidad\": \"milímetros ✓\"");
    assert_eq!(codigo_bytes(p_ok.as_bytes(), s.as_bytes()), "VALID");
    let mut p_mal = cambiar(&p, "\"unidad\": \"mm\"", "\"unidad\": \"m#\"").into_bytes();
    let i = p_mal.iter().position(|&c| c == b'#').unwrap();
    p_mal[i] = 0xFF;
    assert_eq!(codigo_bytes(&p_mal, s.as_bytes()), "F");
    let mut s_mal = s.clone().into_bytes();
    s_mal.insert(0, 0xC3);
    assert_eq!(codigo_bytes(p.as_bytes(), &s_mal), "F");
    // BOM al principio.
    assert_eq!(
        codigo_bytes(format!("\u{feff}{p}").as_bytes(), s.as_bytes()),
        "F"
    );
}

#[test]
fn raiz_no_objeto() {
    let (p, s) = libre();
    esperar(&p, &s, "VALID");
    assert_eq!(codigo(&json!([p.clone()]), &s), "F");
    assert_eq!(codigo(&p, &json!([s.clone()])), "F");
    assert_eq!(codigo(&json!("x"), &s), "F");
}

#[test]
fn claves_duplicadas() {
    let (p, s) = textos_libre();
    let pd = cambiar(&p, "\"kerf\": 5,", "\"kerf\": 5, \"kerf\": 5,");
    assert_eq!(codigo_bytes(pd.as_bytes(), s.as_bytes()), "F");
    let sd = cambiar(
        &s,
        "{ \"pieza\": \"C\", \"x\": 720,",
        "{ \"pieza\": \"C\", \"pieza\": \"C\", \"x\": 720,",
    );
    assert_eq!(codigo_bytes(p.as_bytes(), sd.as_bytes()), "F");
    // Clave duplicada escrita con un escape.
    let pd = cambiar(&p, "\"kerf\": 5,", "\"kerf\": 5, \"k\\u0065rf\": 5,");
    assert_eq!(codigo_bytes(pd.as_bytes(), s.as_bytes()), "F");
    // Una clave escrita con escape, sin duplicar, es válida.
    let pe = cambiar(&p, "\"kerf\": 5,", "\"k\\u0065rf\": 5,");
    assert_eq!(codigo_bytes(pe.as_bytes(), s.as_bytes()), "VALID");
}

/// FORMATO.md §5.2: BOM, sustitutos UTF-16 sin pareja y claves duplicadas después de
/// desescapar son errores de formato.
#[test]
fn bom_sustitutos_sueltos_y_claves_desescapadas() {
    let (p, s) = textos_libre();
    assert_eq!(
        codigo_bytes(format!("\u{feff}{p}").as_bytes(), s.as_bytes()),
        "F"
    );
    assert_eq!(
        codigo_bytes(p.as_bytes(), format!("\u{feff}{s}").as_bytes()),
        "F"
    );
    let unidad = |u: &str| cambiar(&p, "\"unidad\": \"mm\"", &format!("\"unidad\": \"{u}\""));
    // Pareja alto + bajo: válida.
    assert_eq!(
        codigo_bytes(unidad(r"\uD83D\uDE00").as_bytes(), s.as_bytes()),
        "VALID"
    );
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
        assert_eq!(codigo_bytes(unidad(u).as_bytes(), s.as_bytes()), "F", "{u}");
    }
    // También en una clave de la solución.
    let sk = cambiar(&s, "\"formato\"", "\"\\uDE00x\": 1, \"formato\"");
    assert_eq!(codigo_bytes(p.as_bytes(), sk.as_bytes()), "F");
    // "kerf" y "k\u0065rf" son la misma clave.
    let pd = cambiar(&p, "\"kerf\": 5,", "\"kerf\": 5, \"k\\u0065rf\": 5,");
    assert_eq!(codigo_bytes(pd.as_bytes(), s.as_bytes()), "F");
    let pe = cambiar(&p, "\"kerf\": 5,", "\"k\\u0065rf\": 5,");
    assert_eq!(codigo_bytes(pe.as_bytes(), s.as_bytes()), "VALID");
}

#[test]
fn anidamiento_excesivo() {
    let (p, s) = textos_libre();
    // La solución g2 del ejemplo anida 10 niveles y es válida.
    let (pg, sg) = g2();
    esperar(&pg, &sg, "VALID");
    let profundo = format!("{}1{}", "[".repeat(40), "]".repeat(40));
    let pp = cambiar(
        &p,
        "\"kerf\": 5,",
        &format!("\"kerf\": 5, \"x\": {profundo},"),
    );
    assert_eq!(codigo_bytes(pp.as_bytes(), s.as_bytes()), "F");
    let muy_profundo = format!("{{\"a\":{}1{}}}", "[".repeat(200_000), "]".repeat(200_000));
    assert_eq!(codigo_bytes(p.as_bytes(), muy_profundo.as_bytes()), "F");
}

#[test]
fn campo_ausente() {
    let (p, s) = libre();
    for k in [
        "formato", "id", "unidad", "plancha", "kerf", "corte", "piezas",
    ] {
        let mut p2 = p.clone();
        p2.as_object_mut().unwrap().remove(k);
        assert_eq!(codigo(&p2, &s), "F", "pedido sin {k}");
    }
    for k in ["ancho", "alto"] {
        let mut p2 = p.clone();
        p2["plancha"].as_object_mut().unwrap().remove(k);
        assert_eq!(codigo(&p2, &s), "F", "plancha sin {k}");
    }
    for k in ["izquierdo", "derecho", "inferior", "superior"] {
        let mut p2 = p.clone();
        p2["plancha"]["margenes"].as_object_mut().unwrap().remove(k);
        assert_eq!(codigo(&p2, &s), "F", "márgenes sin {k}");
    }
    for k in ["id", "ancho", "alto", "cantidad", "giro"] {
        let mut p2 = p.clone();
        p2["piezas"][0].as_object_mut().unwrap().remove(k);
        assert_eq!(codigo(&p2, &s), "F", "pieza sin {k}");
    }
    for k in ["formato", "pedido", "planchas", "aprovechamiento"] {
        let mut s2 = s.clone();
        s2.as_object_mut().unwrap().remove(k);
        assert_eq!(codigo(&p, &s2), "F", "solución sin {k}");
    }
    let mut s2 = s.clone();
    s2["planchas"][0]
        .as_object_mut()
        .unwrap()
        .remove("colocaciones");
    assert_eq!(codigo(&p, &s2), "F");
    for k in ["pieza", "x", "y", "girada"] {
        let mut s2 = s.clone();
        s2["planchas"][0]["colocaciones"][0]
            .as_object_mut()
            .unwrap()
            .remove(k);
        assert_eq!(codigo(&p, &s2), "F", "colocación sin {k}");
    }
    for k in ["num", "den"] {
        let mut s2 = s.clone();
        s2["aprovechamiento"].as_object_mut().unwrap().remove(k);
        assert_eq!(codigo(&p, &s2), "F", "aprovechamiento sin {k}");
    }
}

#[test]
fn margenes_opcionales() {
    // Sin `margenes`: los cuatro valen 0.
    let p = pedido("libre", 0, vec![pieza("A", 100, 100, 1, "fija")]);
    let s = solucion(&p, vec![plancha(vec![col("A", 0, 0, false)])]);
    esperar(&p, &s, "VALID");
    let mut p0 = p.clone();
    p0["plancha"]["margenes"] =
        json!({ "izquierdo": 0, "derecho": 0, "inferior": 0, "superior": 0 });
    esperar(&p0, &s, "VALID");
    let mut p1 = p;
    p1["plancha"]["margenes"] = json!({});
    esperar(&p1, &s, "F");
}

#[test]
fn campo_desconocido() {
    let (p, s) = libre();
    let mut p2 = p.clone();
    p2["extra"] = json!(1);
    assert_eq!(codigo(&p2, &s), "F");
    let mut p2 = p.clone();
    p2["plancha"]["margenes"]["centro"] = json!(0);
    assert_eq!(codigo(&p2, &s), "F");
    let mut p2 = p.clone();
    p2["piezas"][0]["veta"] = json!(true);
    assert_eq!(codigo(&p2, &s), "F");
    let mut s2 = s.clone();
    s2["semilla"] = json!(1);
    assert_eq!(codigo(&p, &s2), "F");
    let mut s2 = s.clone();
    s2["planchas"][0]["colocaciones"][0]["rot"] = json!(true);
    assert_eq!(codigo(&p, &s2), "F");
    let mut s2 = s.clone();
    s2["planchas"][0]["indice"] = json!(0);
    assert_eq!(codigo(&p, &s2), "F");
    let mut s2 = s;
    s2["aprovechamiento"]["porcentaje"] = json!(34);
    assert_eq!(codigo(&p, &s2), "F");
    // En un nodo del árbol.
    let (pg, mut sg) = g2();
    sg["planchas"][0]["arbol"]["hijos"][2]["nota"] = json!("x");
    assert_eq!(codigo(&pg, &sg), "F");
    let (pg, mut sg) = g2();
    sg["planchas"][0]["arbol"]["hijos"][2]["colocacion"] = json!(0);
    assert_eq!(codigo(&pg, &sg), "F");
}

#[test]
fn null_y_tipos() {
    let (p, s) = libre();
    let malos_p: Vec<(&[&str], Value)> = vec![
        (&["unidad"], Value::Null),
        (&["kerf"], Value::Null),
        (&["kerf"], json!("5")),
        (&["kerf"], json!(true)),
        (&["unidad"], json!(3)),
        (&["plancha"], json!([1000, 700])),
        (&["piezas"], json!({})),
        (&["piezas", "0", "cantidad"], json!([2])),
        (&["corte"], json!(["libre"])),
        (&["plancha", "margenes"], Value::Null),
    ];
    for (ruta, v) in malos_p {
        let mut p2 = p.clone();
        let mut x = &mut p2;
        for k in ruta {
            x = match k.parse::<usize>() {
                Ok(i) => &mut x[i],
                Err(_) => &mut x[*k],
            };
        }
        *x = v;
        assert_eq!(codigo(&p2, &s), "F", "{ruta:?}");
    }
    let malos_s: Vec<(&[&str], Value)> = vec![
        (&["planchas"], json!({})),
        (&["planchas", "0"], json!([])),
        (&["planchas", "0", "colocaciones"], json!({})),
        (&["planchas", "0", "colocaciones", "0", "girada"], json!(0)),
        (
            &["planchas", "0", "colocaciones", "0", "girada"],
            json!("false"),
        ),
        (&["planchas", "0", "colocaciones", "0", "x"], json!("10")),
        (&["planchas", "0", "colocaciones", "0", "x"], Value::Null),
        (&["aprovechamiento"], json!([460_000, 1_319_200])),
        (&["aprovechamiento", "num"], json!("460000")),
    ];
    for (ruta, v) in malos_s {
        let mut s2 = s.clone();
        let mut x = &mut s2;
        for k in ruta {
            x = match k.parse::<usize>() {
                Ok(i) => &mut x[i],
                Err(_) => &mut x[*k],
            };
        }
        *x = v;
        assert_eq!(codigo(&p, &s2), "F", "{ruta:?}");
    }
}

#[test]
fn enteros() {
    let (p, s) = textos_libre();
    for malo in [
        "\"kerf\": 5.0,",
        "\"kerf\": 5e0,",
        "\"kerf\": 0.5e1,",
        "\"kerf\": 5E+0,",
    ] {
        let p2 = cambiar(&p, "\"kerf\": 5,", malo);
        assert_eq!(codigo_bytes(p2.as_bytes(), s.as_bytes()), "F", "{malo}");
    }
    // Fuera de [−2^63, 2^63 − 1]: F. Dentro pero fuera de la regla: la regla.
    let p2 = cambiar(&p, "\"kerf\": 5,", "\"kerf\": 9223372036854775808,");
    assert_eq!(codigo_bytes(p2.as_bytes(), s.as_bytes()), "F");
    let p2 = cambiar(&p, "\"kerf\": 5,", "\"kerf\": -9223372036854775809,");
    assert_eq!(codigo_bytes(p2.as_bytes(), s.as_bytes()), "F");
    let p2 = cambiar(&p, "\"kerf\": 5,", "\"kerf\": 9223372036854775807,");
    assert_eq!(codigo_bytes(p2.as_bytes(), s.as_bytes()), "R2");
    let p2 = cambiar(&p, "\"kerf\": 5,", "\"kerf\": -9223372036854775808,");
    assert_eq!(codigo_bytes(p2.as_bytes(), s.as_bytes()), "R2");
    let s2 = cambiar(&s, "\"x\": 720,", "\"x\": 9223372036854775807,");
    assert_eq!(codigo_bytes(p.as_bytes(), s2.as_bytes()), "R11");
    let s2 = cambiar(&s, "\"x\": 720,", "\"x\": 9223372036854775808,");
    assert_eq!(codigo_bytes(p.as_bytes(), s2.as_bytes()), "F");
    let s2 = cambiar(&s, "\"x\": 720,", "\"x\": 720.0,");
    assert_eq!(codigo_bytes(p.as_bytes(), s2.as_bytes()), "F");
    let s2 = cambiar(&s, "\"num\": 460000", "\"num\": 4.6e5");
    assert_eq!(codigo_bytes(p.as_bytes(), s2.as_bytes()), "F");

    // `-0` es un entero válido que vale 0.
    let q = pedido("libre", 0, vec![pieza("A", 100, 100, 1, "fija")]);
    let r = solucion(&q, vec![plancha(vec![col("A", 0, 0, false)])]);
    let q_txt = cambiar(&q.to_string(), "\"kerf\":0", "\"kerf\":-0");
    let r_txt = cambiar(&r.to_string(), "\"x\":0", "\"x\":-0");
    assert_eq!(codigo_bytes(q_txt.as_bytes(), r_txt.as_bytes()), "VALID");
    let q_mal = cambiar(&q.to_string(), "\"kerf\":0", "\"kerf\":-0.0");
    assert_eq!(codigo_bytes(q_mal.as_bytes(), r_txt.as_bytes()), "F");
}

#[test]
fn identificadores() {
    let (p, s) = libre();
    let largo = "a".repeat(64);
    // 64 caracteres con todos los símbolos permitidos: válido.
    let id = format!("Az09._-{}", &largo[7..]);
    let mut p2 = p.clone();
    let mut s2 = s.clone();
    p2["id"] = json!(id);
    s2["pedido"] = json!(id);
    esperar(&p2, &s2, "VALID");
    for malo in [
        String::new(),
        "a".repeat(65),
        "a b".into(),
        "ñ".into(),
        "a/b".into(),
        "a+".into(),
    ] {
        let mut p3 = p.clone();
        let mut s3 = s.clone();
        p3["id"] = json!(malo);
        s3["pedido"] = json!(malo);
        assert_eq!(codigo(&p3, &s3), "F", "{malo:?}");
        // En el id de una pieza.
        let mut p3 = p.clone();
        p3["piezas"][0]["id"] = json!(malo);
        assert_eq!(codigo(&p3, &s), "F", "{malo:?}");
        // En la pieza de una colocación: F, no R8.
        let mut s3 = s.clone();
        s3["planchas"][0]["colocaciones"][0]["pieza"] = json!(malo);
        assert_eq!(codigo(&p, &s3), "F", "{malo:?}");
    }
}

#[test]
fn formato_y_enumerados() {
    let (p, s) = libre();
    let mut p2 = p.clone();
    p2["formato"] = json!("retall-pedido/2");
    assert_eq!(codigo(&p2, &s), "F");
    let mut s2 = s.clone();
    s2["formato"] = json!("retall-pedido/1");
    assert_eq!(codigo(&p, &s2), "F");
    for malo in ["libre", "Fija", "giro180", ""] {
        let mut p2 = p.clone();
        p2["piezas"][0]["giro"] = json!(malo);
        assert_eq!(codigo(&p2, &s), "F", "{malo}");
    }
    let (pg, sg) = g2();
    for malo in ["diagonales", "Horizontales", ""] {
        let mut s2 = sg.clone();
        s2["planchas"][0]["arbol"]["cortes"] = json!(malo);
        assert_eq!(codigo(&pg, &s2), "F", "{malo}");
    }
    for malo in ["hoja", "Pieza", ""] {
        let mut s2 = sg.clone();
        s2["planchas"][0]["arbol"]["hijos"][2]["tipo"] = json!(malo);
        assert_eq!(codigo(&pg, &s2), "F", "{malo}");
    }
    let mut s2 = sg.clone();
    s2["planchas"][0]["arbol"]["hijos"][2]
        .as_object_mut()
        .unwrap()
        .remove("tipo");
    assert_eq!(codigo(&pg, &s2), "F");
    let mut s2 = sg;
    s2["planchas"][1]["arbol"]["colocacion"] = json!("0");
    assert_eq!(codigo(&pg, &s2), "F");
}

#[test]
fn pedido_distinto() {
    let (p, s) = libre();
    let mut s2 = s.clone();
    s2["pedido"] = json!("ejemplo-g2");
    assert_eq!(codigo(&p, &s2), "F");
    let mut s2 = s;
    s2["pedido"] = json!("Ejemplo-libre");
    assert_eq!(codigo(&p, &s2), "F");
}

#[test]
fn arbol_con_corte_libre() {
    let (p, mut s) = libre();
    s["planchas"][1]["arbol"] = json!({ "tipo": "pieza", "colocacion": 0 });
    assert_eq!(codigo(&p, &s), "F");
}

#[test]
fn desde_hasta() {
    let (pg, sg) = g2();
    let mut s2 = sg.clone();
    s2["planchas"][1]["arbol"]["desde"] = json!(15);
    s2["planchas"][1]["arbol"]["hasta"] = json!(695);
    assert_eq!(codigo(&pg, &s2), "F");
    let mut s2 = sg.clone();
    s2["planchas"][0]["arbol"]["desde"] = json!(15);
    assert_eq!(codigo(&pg, &s2), "F");
    for k in ["desde", "hasta"] {
        let mut s2 = sg.clone();
        s2["planchas"][0]["arbol"]["hijos"][0]["hijos"][1]
            .as_object_mut()
            .unwrap()
            .remove(k);
        assert_eq!(codigo(&pg, &s2), "F", "sin {k}");
    }
    let mut s2 = sg;
    s2["planchas"][0]["arbol"]["hijos"][1]["desde"] = json!(420.5);
    assert_eq!(codigo(&pg, &s2), "F");
}

#[test]
fn archivo_ilegible() {
    let d = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ejemplos/");
    let p = std::path::PathBuf::from(format!("{d}ejemplo-libre.pedido.json"));
    let s = std::path::PathBuf::from(format!("{d}ejemplo-libre.solucion.json"));
    let no = std::path::PathBuf::from(format!("{d}no-existe.json"));
    assert!(validator_b::validar_rutas(&p, &s).is_ok());
    let e = validator_b::validar_rutas(&p, &no).unwrap_err();
    assert_eq!(e.codigo, validator_b::Codigo::F);
    let e = validator_b::validar_rutas(&no, &s).unwrap_err();
    assert_eq!(e.codigo, validator_b::Codigo::F);
    // Un directorio tampoco se puede leer como archivo.
    let e = validator_b::validar_rutas(&p, std::path::Path::new(d)).unwrap_err();
    assert_eq!(e.codigo, validator_b::Codigo::F);
}

#[test]
fn orden_formato() {
    let (p, s) = libre();
    // F del pedido antes que reglas del pedido.
    let mut p2 = p.clone();
    p2["unidad"] = json!("");
    p2["extra"] = json!(0);
    assert_eq!(codigo(&p2, &s), "F");
    // F de la solución antes que R7.
    let mut s2 = s.clone();
    s2["planchas"] = json!([]);
    assert_eq!(codigo(&p, &s2), "R7");
    s2["extra"] = json!(0);
    assert_eq!(codigo(&p, &s2), "F");
    // g2 sin árbol es R15, no F.
    let (pg, mut sg) = g2();
    sg["planchas"][0].as_object_mut().unwrap().remove("arbol");
    assert_eq!(codigo(&pg, &sg), "R15");
    // Un `hijos` vacío es formato válido (R16).
    let (pg, mut sg) = g2();
    sg["planchas"][0]["arbol"]["hijos"] = json!([]);
    assert_eq!(codigo(&pg, &sg), "R16");
}
