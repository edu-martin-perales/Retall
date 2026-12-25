//! Comparación de dos resultados de no regresión (SPEC.md §2.4, nivel 4, y
//! A4a).

use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde_json::Value;

use crate::variante::Variante;

/// Tope de CPU por variante, en ms, sobre las 500 instancias y todas las
/// semillas (SPEC.md A4a).
pub const TOPE_CPU_MS: u64 = 120_000;

/// Planchas que tiene que bajar la suma de una variante para marcarla como
/// mejora (SPEC.md A4a).
pub const UMBRAL_MEJORA: u64 = 22;

/// Opciones de la comparación.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Opciones {
    /// No comprobar [`TOPE_CPU_MS`].
    pub sin_tope_cpu: bool,
    /// Admitir un `limite` distinto en cada resultado.
    pub a_igual_cpu: bool,
}

/// Sumas de una variante.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Suma {
    /// Nombre de la variante.
    pub variante: String,
    /// Planchas de antes, sobre los pares válidos en los dos resultados.
    pub antes: u64,
    /// Planchas de después, sobre los mismos pares.
    pub despues: u64,
    /// CPU (ms) de todas las filas de antes con medida.
    pub cpu_antes: u64,
    /// CPU (ms) de todas las filas de después con medida.
    pub cpu_despues: u64,
    /// Si mejora al menos [`UMBRAL_MEJORA`]; `None` si el conjunto no es `todas`.
    pub mejora: Option<bool>,
}

/// Resultado de comparar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Comparacion {
    /// Pares (instancia, variante) comparados.
    pub pares: u64,
    /// Pares con menos planchas después (o inválidos antes y válidos después).
    pub mejoran: u64,
    /// Pares válidos en los dos con más planchas después. Uno suelto no es
    /// una regresión: cuenta la suma de la variante.
    pub empeoran: u64,
    /// Pares iguales.
    pub iguales: u64,
    /// Pares inválidos antes y después: no son una regresión (SPEC.md §2.4,
    /// nivel 4) y se cuentan aparte.
    pub invalidas: u64,
    /// Una línea `ERROR ...` por regresión: par de antes que falta después,
    /// par válido antes e inválido después y variante cuya suma sube.
    pub errores: Vec<String>,
    /// Una línea `ERROR CPU ...` por variante que pasa de [`TOPE_CPU_MS`].
    pub errores_cpu: Vec<String>,
    /// Tiempo de CPU total antes y después (ms), sobre los pares con medida en los dos.
    pub cpu: (u64, u64),
    /// Sumas por variante, en el orden de [`Variante::TODAS`].
    pub sumas: Vec<Suma>,
}

/// Filas de un resultado, por `<instancia>.<variante>`, con su variante.
fn pares(v: &Value) -> Result<BTreeMap<String, (&str, &Value)>, String> {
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
        if m.insert(format!("{i}.{var}"), (var, r)).is_some() {
            return Err(format!("{i}.{var} repetido"));
        }
    }
    Ok(m)
}

fn numero(fila: &Value, campo: &str) -> Option<u64> {
    fila.get(campo).and_then(Value::as_u64)
}

/// La suma de `variante`, que se crea si no está.
fn suma<'a, 'b>(sumas: &'b mut BTreeMap<&'a str, Suma>, variante: &'a str) -> &'b mut Suma {
    sumas.entry(variante).or_insert_with(|| Suma {
        variante: variante.to_owned(),
        ..Suma::default()
    })
}

/// Compara `antes` con `despues`, dos salidas de `regression.sh`.
///
/// # Errors
///
/// Si alguno no es una salida del modo de no regresión, o si no son
/// comparables (distintas semillas, presupuesto de iteraciones o conjunto).
pub fn comparar(antes: &Value, despues: &Value, opciones: Opciones) -> Result<Comparacion, String> {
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
        if campo == "limite" && opciones.a_igual_cpu {
            continue;
        }
        if antes.get(campo) != despues.get(campo) {
            return Err(format!(
                "no comparables: {campo} distinto ({} frente a {})",
                antes.get(campo).unwrap_or(&Value::Null),
                despues.get(campo).unwrap_or(&Value::Null)
            ));
        }
    }
    let todas = despues.get("conjunto").and_then(Value::as_str) == Some("todas");
    let (a, d) = (pares(antes)?, pares(despues)?);
    let mut c = Comparacion::default();
    let mut sumas = BTreeMap::new();
    for (v, r) in a.values() {
        let s = suma(&mut sumas, v);
        s.cpu_antes = s.cpu_antes.saturating_add(numero(r, "cpu_ms").unwrap_or(0));
    }
    for (v, r) in d.values() {
        let s = suma(&mut sumas, v);
        s.cpu_despues = s
            .cpu_despues
            .saturating_add(numero(r, "cpu_ms").unwrap_or(0));
    }
    for (k, (v, ra)) in &a {
        c.pares += 1;
        let Some((_, rd)) = d.get(k) else {
            c.errores
                .push(format!("ERROR {k} falta en el resultado de después"));
            continue;
        };
        if let (Some(x), Some(y)) = (numero(ra, "cpu_ms"), numero(rd, "cpu_ms")) {
            c.cpu.0 = c.cpu.0.saturating_add(x);
            c.cpu.1 = c.cpu.1.saturating_add(y);
        }
        match (numero(ra, "planchas"), numero(rd, "planchas")) {
            (Some(_), None) => {
                let cod = rd.get("codigo").and_then(Value::as_str).unwrap_or("?");
                c.errores
                    .push(format!("ERROR {k} inválida después ({cod})"));
            }
            (None, None) => c.invalidas += 1,
            (None, Some(_)) => c.mejoran += 1,
            (Some(x), Some(y)) => {
                let desborda = || format!("las planchas de {v} desbordan");
                let s = suma(&mut sumas, v);
                s.antes = s.antes.checked_add(x).ok_or_else(desborda)?;
                s.despues = s.despues.checked_add(y).ok_or_else(desborda)?;
                match y.cmp(&x) {
                    Ordering::Greater => c.empeoran += 1,
                    Ordering::Less => c.mejoran += 1,
                    Ordering::Equal => c.iguales += 1,
                }
            }
        }
    }
    c.sumas = sumas.into_values().collect();
    // Orden de los informes; una variante desconocida, al final.
    c.sumas
        .sort_by_key(|s| Variante::leer(&s.variante).map_or(u64::MAX, Variante::indice));
    for s in &mut c.sumas {
        if s.despues > s.antes {
            c.errores.push(format!(
                "ERROR {} empeora: {} -> {} planchas en total",
                s.variante, s.antes, s.despues
            ));
        }
        if todas {
            s.mejora = Some(s.antes.saturating_sub(s.despues) >= UMBRAL_MEJORA);
            if !opciones.sin_tope_cpu && s.cpu_despues > TOPE_CPU_MS {
                c.errores_cpu.push(format!(
                    "ERROR CPU {}: {} ms de CPU, más que el tope de {TOPE_CPU_MS} ms (SPEC.md A4a)",
                    s.variante, s.cpu_despues
                ));
            }
        }
    }
    Ok(c)
}

impl Suma {
    /// Línea `SUMA ...` de la salida.
    #[must_use]
    pub fn linea(&self) -> String {
        format!(
            "SUMA {} antes={} despues={} dif={:+} cpu_antes={} ms cpu_despues={} ms{}",
            self.variante,
            self.antes,
            self.despues,
            i128::from(self.despues) - i128::from(self.antes),
            self.cpu_antes,
            self.cpu_despues,
            match self.mejora {
                Some(true) => " mejora=si",
                Some(false) => " mejora=no",
                None => "",
            }
        )
    }
}

impl Comparacion {
    /// Las líneas de la salida de `compare.sh`, en orden.
    #[must_use]
    pub fn lineas(&self) -> Vec<String> {
        let mut l: Vec<String> = self
            .errores
            .iter()
            .chain(&self.errores_cpu)
            .cloned()
            .collect();
        l.push(format!(
            "COMPARAR pares={} mejoran={} empeoran={} iguales={} invalidas={} regresiones={}",
            self.pares,
            self.mejoran,
            self.empeoran,
            self.iguales,
            self.invalidas,
            self.errores.len()
        ));
        l.push(format!(
            "CPU antes={} ms despues={} ms",
            self.cpu.0, self.cpu.1
        ));
        l.extend(self.sumas.iter().map(Suma::linea));
        l.push(format!(
            "RESULTADO {}",
            if !self.errores.is_empty() {
                "REGRESION"
            } else if !self.errores_cpu.is_empty() {
                "TOPE DE CPU"
            } else {
                "OK"
            }
        ));
        l
    }

    /// Código de salida: 0 bien; 1 si hay regresión o se pasa del tope.
    #[must_use]
    pub fn codigo(&self) -> u8 {
        u8::from(!self.errores.is_empty() || !self.errores_cpu.is_empty())
    }
}
