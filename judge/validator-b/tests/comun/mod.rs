//! Utilidades compartidas por los tests de integración.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use serde_json::{Value, json};

/// Contenido de un archivo de tests/ejemplos/ (sin `.json`).
pub fn texto_ejemplo(nombre: &str) -> String {
    let ruta = format!(
        "{}/tests/ejemplos/{nombre}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(ruta).unwrap()
}

/// Ejemplo de tests/ejemplos/ como JSON.
pub fn ejemplo(nombre: &str) -> Value {
    serde_json::from_str(&texto_ejemplo(nombre)).unwrap()
}

/// `VALID` o el código del primer fallo (`F`, `R7`…).
pub fn codigo_bytes(pedido: &[u8], solucion: &[u8]) -> String {
    match validator_b::validar(pedido, || Ok(solucion.to_vec())) {
        Ok(()) => "VALID".into(),
        Err(f) => f.codigo.to_string(),
    }
}

/// Como [`codigo_bytes`], con documentos JSON.
pub fn codigo(pedido: &Value, solucion: &Value) -> String {
    codigo_bytes(
        pedido.to_string().as_bytes(),
        solucion.to_string().as_bytes(),
    )
}

/// Comprueba el código y muestra el motivo si no coincide.
#[track_caller]
pub fn esperar(pedido: &Value, solucion: &Value, esperado: &str) {
    let r = validator_b::validar(pedido.to_string().as_bytes(), || {
        Ok(solucion.to_string().into_bytes())
    });
    let obtenido = match &r {
        Ok(()) => "VALID".to_string(),
        Err(f) => f.codigo.to_string(),
    };
    assert_eq!(obtenido, esperado, "resultado: {r:?}");
}

/// Pedido de 100×100 sin márgenes.
pub fn pedido(corte: &str, kerf: i64, piezas: Vec<Value>) -> Value {
    json!({
        "formato": "retall-pedido/1",
        "id": "t",
        "unidad": "mm",
        "plancha": { "ancho": 100, "alto": 100 },
        "kerf": kerf,
        "corte": corte,
        "piezas": piezas,
    })
}

/// Tipo de pieza.
pub fn pieza(id: &str, ancho: i64, alto: i64, cantidad: i64, giro: &str) -> Value {
    json!({ "id": id, "ancho": ancho, "alto": alto, "cantidad": cantidad, "giro": giro })
}

/// Colocación.
pub fn col(pieza: &str, x: i64, y: i64, girada: bool) -> Value {
    json!({ "pieza": pieza, "x": x, "y": y, "girada": girada })
}

/// Plancha de corte libre.
pub fn plancha(cols: Vec<Value>) -> Value {
    json!({ "colocaciones": cols })
}

/// Plancha de guillotina.
pub fn plancha_g2(cols: Vec<Value>, arbol: Value) -> Value {
    json!({ "colocaciones": cols, "arbol": arbol })
}

fn n(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0)
}

/// Solución con el aprovechamiento exacto calculado a partir del pedido.
pub fn solucion(pedido: &Value, planchas: Vec<Value>) -> Value {
    let pl = &pedido["plancha"];
    let m = &pl["margenes"];
    let wu = n(&pl["ancho"]) - n(&m["izquierdo"]) - n(&m["derecho"]);
    let hu = n(&pl["alto"]) - n(&m["inferior"]) - n(&m["superior"]);
    let mut num: i64 = 0;
    for p in &planchas {
        for c in p["colocaciones"].as_array().unwrap() {
            if let Some(t) = pedido["piezas"]
                .as_array()
                .unwrap()
                .iter()
                .find(|t| t["id"] == c["pieza"])
            {
                num += n(&t["ancho"]) * n(&t["alto"]);
            }
        }
    }
    let den = i64::try_from(planchas.len()).unwrap() * wu * hu;
    json!({
        "formato": "retall-solucion/1",
        "pedido": pedido["id"],
        "planchas": planchas,
        "aprovechamiento": { "num": num, "den": den },
    })
}

/// Nodo interno raíz.
pub fn raiz(cortes: &str, hijos: Vec<Value>) -> Value {
    json!({ "tipo": "corte", "cortes": cortes, "hijos": hijos })
}

/// Nodo interno no raíz.
pub fn corte(desde: i64, hasta: i64, cortes: &str, hijos: Vec<Value>) -> Value {
    json!({ "desde": desde, "hasta": hasta, "tipo": "corte", "cortes": cortes, "hijos": hijos })
}

/// Hoja «pieza» no raíz.
pub fn hoja(desde: i64, hasta: i64, colocacion: i64) -> Value {
    json!({ "desde": desde, "hasta": hasta, "tipo": "pieza", "colocacion": colocacion })
}

/// Hoja «desperdicio» no raíz.
pub fn desp(desde: i64, hasta: i64) -> Value {
    json!({ "desde": desde, "hasta": hasta, "tipo": "desperdicio" })
}
