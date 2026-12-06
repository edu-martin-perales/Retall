//! Solución trivial: cada pieza sola en su propia plancha, en la esquina
//! inferior izquierda del área útil, sin girar si cabe y girada si no (R4
//! garantiza que cabe de una de las dos formas). En `g2` declara el árbol
//! mínimo: una franja con la pieza y, si sobra más que el kerf, una franja de
//! desperdicio (FORMATO.md §3.2).
//!
//! Sirve para probar el ejecutor (bloque 3.8): siempre es válida y siempre
//! es mala.

use serde_json::{Value, json};

fn entero(v: &Value, campo: &str) -> Result<i64, String> {
    v.get(campo)
        .and_then(Value::as_i64)
        .ok_or_else(|| format!("falta el entero {campo}"))
}

fn suma(a: i64, b: i64) -> Result<i64, String> {
    a.checked_add(b).ok_or_else(|| "desbordamiento".to_owned())
}

/// Construye la solución trivial de un pedido (FORMATO.md §2).
///
/// # Errors
///
/// Si el pedido no tiene los campos esperados o alguna pieza no cabe.
pub fn resolver(pedido: &Value) -> Result<Value, String> {
    let plancha = pedido.get("plancha").ok_or("falta plancha")?;
    let (w, h) = (entero(plancha, "ancho")?, entero(plancha, "alto")?);
    let (mi, md, minf, msup) = match plancha.get("margenes") {
        Some(m) => (
            entero(m, "izquierdo")?,
            entero(m, "derecho")?,
            entero(m, "inferior")?,
            entero(m, "superior")?,
        ),
        None => (0, 0, 0, 0),
    };
    let k = entero(pedido, "kerf")?;
    let g2 = pedido.get("corte").and_then(Value::as_str) == Some("g2");
    let wu = w - mi - md;
    let hu = h - minf - msup;
    let fin_y = h - msup;
    let mut planchas = Vec::new();
    let mut num: i128 = 0;
    for p in pedido
        .get("piezas")
        .and_then(Value::as_array)
        .ok_or("faltan piezas")?
    {
        let id = p.get("id").cloned().ok_or("pieza sin id")?;
        let (pw, ph) = (entero(p, "ancho")?, entero(p, "alto")?);
        let gira = p.get("giro").and_then(Value::as_str) == Some("giro90");
        let girada = if pw <= wu && ph <= hu {
            false
        } else if gira && ph <= wu && pw <= hu {
            true
        } else {
            return Err(format!("la pieza {id} no cabe"));
        };
        let b = if girada { pw } else { ph };
        for _ in 0..entero(p, "cantidad")? {
            num += i128::from(pw) * i128::from(ph);
            let mut plancha = json!({
                "colocaciones": [ { "pieza": id, "x": mi, "y": minf, "girada": girada } ]
            });
            if g2 {
                let e1 = suma(minf, b)?;
                let mut hijos =
                    vec![json!({ "desde": minf, "hasta": e1, "tipo": "pieza", "colocacion": 0 })];
                if suma(e1, k)? < fin_y {
                    hijos.push(
                        json!({ "desde": suma(e1, k)?, "hasta": fin_y, "tipo": "desperdicio" }),
                    );
                }
                plancha["arbol"] =
                    json!({ "tipo": "corte", "cortes": "horizontales", "hijos": hijos });
            }
            planchas.push(plancha);
        }
    }
    let den = i128::try_from(planchas.len()).map_err(|e| e.to_string())?
        * i128::from(wu)
        * i128::from(hu);
    Ok(json!({
        "formato": "retall-solucion/1",
        "pedido": pedido.get("id").cloned().ok_or("falta id")?,
        "planchas": planchas,
        "aprovechamiento": {
            "num": i64::try_from(num).map_err(|e| e.to_string())?,
            "den": i64::try_from(den).map_err(|e| e.to_string())?,
        },
    }))
}
