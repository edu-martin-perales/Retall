//! Comparación de dos resultados de no regresión (SPEC.md §2.4, nivel 4).

use std::collections::BTreeMap;

use serde_json::Value;

/// Resultado de comparar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Comparacion {
    /// Pares (instancia, variante) comparados.
    pub pares: u64,
    /// Pares con menos planchas después (o inválidos antes y válidos después).
    pub mejoran: u64,
    /// Pares iguales.
    pub iguales: u64,
    /// Pares inválidos antes y después: no son una regresión (SPEC.md §2.4,
    /// nivel 4) y se cuentan aparte.
    pub invalidas: u64,
    /// Una línea `ERROR ...` por par de antes que falta después, y por par
    /// válido antes que es inválido después o usa más planchas.
    pub errores: Vec<String>,
    /// Tiempo de CPU total antes y después (ms), sobre los pares con medida en los dos.
    pub cpu: (u64, u64),
}

fn pares(v: &Value) -> Result<BTreeMap<String, &Value>, String> {
    let rs = v
        .get("resultados")
        .and_then(Value::as_array)
        .ok_or("falta resultados")?;
    let mut m = BTreeMap::new();
    for r in rs {
        let i = r
            .get("instancia")
            .and_then(Value::as_str)
            .ok_or("resultado sin instancia")?;
        let var = r
            .get("variante")
            .and_then(Value::as_str)
            .ok_or("resultado sin variante")?;
        if m.insert(format!("{i}.{var}"), r).is_some() {
            return Err(format!("{i}.{var} repetido"));
        }
    }
    Ok(m)
}

/// Compara `antes` con `despues`, dos salidas de `regression.sh`.
///
/// # Errors
///
/// Si alguno no es una salida del modo de no regresión, o si no son
/// comparables (distinta semilla, presupuesto de iteraciones o conjunto).
pub fn comparar(antes: &Value, despues: &Value) -> Result<Comparacion, String> {
    for (nombre, v) in [("antes", antes), ("después", despues)] {
        if v.get("formato").and_then(Value::as_str) != Some(crate::juez::FORMATO_RESULTADOS)
            || v.get("modo").and_then(Value::as_str) != Some("regresion")
        {
            return Err(format!(
                "{nombre} no es una salida del modo de no regresión"
            ));
        }
    }
    for campo in ["semilla", "limite", "conjunto"] {
        if antes.get(campo) != despues.get(campo) {
            return Err(format!(
                "no comparables: {campo} distinto ({} frente a {})",
                antes.get(campo).unwrap_or(&Value::Null),
                despues.get(campo).unwrap_or(&Value::Null)
            ));
        }
    }
    let (a, d) = (pares(antes)?, pares(despues)?);
    let mut c = Comparacion::default();
    for (k, ra) in &a {
        c.pares += 1;
        let pa = ra.get("planchas").and_then(Value::as_u64);
        let Some(rd) = d.get(k) else {
            c.errores
                .push(format!("ERROR {k} falta en el resultado de después"));
            continue;
        };
        let pd = rd.get("planchas").and_then(Value::as_u64);
        if let (Some(x), Some(y)) = (
            ra.get("cpu_ms").and_then(Value::as_u64),
            rd.get("cpu_ms").and_then(Value::as_u64),
        ) {
            c.cpu.0 = c.cpu.0.saturating_add(x);
            c.cpu.1 = c.cpu.1.saturating_add(y);
        }
        match (pa, pd) {
            (Some(_), None) => {
                let cod = rd.get("codigo").and_then(Value::as_str).unwrap_or("?");
                c.errores
                    .push(format!("ERROR {k} inválida después ({cod})"));
            }
            (None, None) => c.invalidas += 1,
            (None, Some(_)) => c.mejoran += 1,
            (Some(x), Some(y)) if y > x => {
                c.errores
                    .push(format!("ERROR {k} empeora: {x} -> {y} planchas"));
            }
            (Some(x), Some(y)) if y < x => c.mejoran += 1,
            _ => c.iguales += 1,
        }
    }
    Ok(c)
}
