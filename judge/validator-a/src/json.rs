//! Lectura de JSON con las comprobaciones de FORMATO.md §1 y §5.2 que serde_json no hace
//! por sí solo: claves duplicadas, profundidad máxima y enteros exactos.

use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use std::collections::BTreeSet;
use std::fmt;

/// Profundidad máxima de anidamiento (FORMATO.md §5.2). La raíz es el nivel 1.
pub const PROFUNDIDAD_MAXIMA: usize = 32;

/// Valor JSON tal como lo necesita el validador.
#[derive(Debug)]
pub enum Json {
    Null,
    Bool(bool),
    /// Literal entero sin parte decimal ni exponente, dentro de [−2^63, 2^63 − 1].
    Int(i64),
    /// Número con parte decimal o exponente, o entero fuera de [−2^63, 2^63 − 1].
    NumNoEntero,
    Str(String),
    Arr(Vec<Json>),
    /// Pares en el orden del documento, sin claves repetidas.
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn nombre_tipo(&self) -> &'static str {
        match self {
            Json::Null => "null",
            Json::Bool(_) => "booleano",
            Json::Int(_) => "entero",
            Json::NumNoEntero => "número no entero",
            Json::Str(_) => "cadena",
            Json::Arr(_) => "array",
            Json::Obj(_) => "objeto",
        }
    }
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Visitante)
    }
}

struct Visitante;

impl<'de> Visitor<'de> for Visitante {
    type Value = Json;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("un valor JSON")
    }

    fn visit_unit<E: de::Error>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_none<E: de::Error>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Json, E> {
        Ok(Json::Bool(v))
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Json, E> {
        Ok(Json::Int(v))
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Json, E> {
        Ok(i64::try_from(v).map_or(Json::NumNoEntero, Json::Int))
    }

    fn visit_f64<E: de::Error>(self, _v: f64) -> Result<Json, E> {
        // serde_json solo entrega f64 si el literal tiene parte decimal o exponente,
        // o si es un entero que no cabe en i64/u64. "-0" se normaliza antes de parsear.
        Ok(Json::NumNoEntero)
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Json, E> {
        Ok(Json::Str(v.to_owned()))
    }

    fn visit_string<E: de::Error>(self, v: String) -> Result<Json, E> {
        Ok(Json::Str(v))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut s: A) -> Result<Json, A::Error> {
        let mut v = Vec::new();
        while let Some(e) = s.next_element::<Json>()? {
            v.push(e);
        }
        Ok(Json::Arr(v))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Json, A::Error> {
        let mut vistas = BTreeSet::new();
        let mut v = Vec::new();
        while let Some(k) = m.next_key::<String>()? {
            if !vistas.insert(k.clone()) {
                return Err(de::Error::custom(format!("clave duplicada \"{k}\"")));
            }
            let valor = m.next_value::<Json>()?;
            v.push((k, valor));
        }
        Ok(Json::Obj(v))
    }
}

/// serde_json convierte el literal entero `-0` en el f64 −0.0, indistinguible de `-0.0`.
/// Para RFC 8259 y FORMATO.md, `-0` es un entero (vale 0). Este paso sustituye el `-` de
/// cada literal `-0` (fuera de cadenas, no seguido de dígito, `.`, `e` o `E`, y no
/// precedido de `e`/`E`, que sería un exponente) por un espacio. Solo separa tokens, así
/// que nunca convierte un documento inválido en válido.
fn normalizar_menos_cero(b: &[u8]) -> Vec<u8> {
    let mut out = b.to_vec();
    let mut en_cadena = false;
    let mut escape = false;
    for (i, &c) in b.iter().enumerate() {
        if en_cadena {
            if escape {
                escape = false;
            } else if c == b'\\' {
                escape = true;
            } else if c == b'"' {
                en_cadena = false;
            }
            continue;
        }
        if c == b'"' {
            en_cadena = true;
            continue;
        }
        let es_menos_cero = c == b'-'
            && b.get(i + 1) == Some(&b'0')
            && !matches!(b.get(i + 2), Some(b'0'..=b'9' | b'.' | b'e' | b'E'))
            && !matches!(i.checked_sub(1).and_then(|p| b.get(p)), Some(b'e' | b'E'));
        if es_menos_cero && let Some(o) = out.get_mut(i) {
            *o = b' ';
        }
    }
    out
}

fn profundidad(j: &Json) -> usize {
    match j {
        Json::Arr(v) => 1 + v.iter().map(profundidad).max().unwrap_or(0),
        Json::Obj(v) => 1 + v.iter().map(|(_, x)| profundidad(x)).max().unwrap_or(0),
        _ => 0,
    }
}

/// Lee un documento: JSON válido en UTF-8, raíz objeto, sin claves duplicadas y con
/// profundidad ≤ 32. Cualquier fallo es un error de formato.
pub fn analizar(bytes: &[u8]) -> Result<Json, String> {
    let normal = normalizar_menos_cero(bytes);
    let j: Json =
        serde_json::from_slice(&normal).map_err(|e| format!("JSON inválido o no UTF-8: {e}"))?;
    if !matches!(j, Json::Obj(_)) {
        return Err(format!("la raíz es {}, no un objeto", j.nombre_tipo()));
    }
    let p = profundidad(&j);
    if p > PROFUNDIDAD_MAXIMA {
        return Err(format!(
            "{p} niveles de anidamiento (máximo {PROFUNDIDAD_MAXIMA})"
        ));
    }
    Ok(j)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menos_cero_es_entero_cero() {
        assert!(matches!(
            analizar(br#"{"a":-0}"#),
            Ok(Json::Obj(v)) if matches!(v[0].1, Json::Int(0))
        ));
    }

    #[test]
    fn menos_cero_con_decimal_o_exponente_no_es_entero() {
        for doc in [&br#"{"a":-0.0}"#[..], br#"{"a":-0e0}"#, br#"{"a":-0E1}"#] {
            assert!(matches!(
                analizar(doc),
                Ok(Json::Obj(v)) if matches!(v[0].1, Json::NumNoEntero)
            ));
        }
    }

    #[test]
    fn exponente_negativo_cero_no_se_toca() {
        assert!(matches!(
            analizar(br#"{"a":1e-0}"#),
            Ok(Json::Obj(v)) if matches!(v[0].1, Json::NumNoEntero)
        ));
    }

    #[test]
    fn menos_cero_dentro_de_cadena_no_se_toca() {
        assert!(matches!(
            analizar(br#"{"a":"x-0\"-0"}"#),
            Ok(Json::Obj(v)) if matches!(&v[0].1, Json::Str(s) if s == "x-0\"-0")
        ));
    }

    #[test]
    fn menos_cero_cero_sigue_siendo_invalido() {
        assert!(analizar(br#"{"a":-00}"#).is_err());
    }

    #[test]
    fn limites_de_i64() {
        assert!(matches!(
            analizar(br#"{"a":-9223372036854775808,"b":9223372036854775807}"#),
            Ok(Json::Obj(v)) if matches!(v[0].1, Json::Int(i64::MIN)) && matches!(v[1].1, Json::Int(i64::MAX))
        ));
        for doc in [
            &br#"{"a":9223372036854775808}"#[..],
            br#"{"a":-9223372036854775809}"#,
            br#"{"a":18446744073709551616}"#,
        ] {
            assert!(matches!(
                analizar(doc),
                Ok(Json::Obj(v)) if matches!(v[0].1, Json::NumNoEntero)
            ));
        }
    }

    #[test]
    fn profundidad_cuenta_objetos_y_arrays() {
        assert!(matches!(analizar(br#"{"a":[{"b":[]}]}"#), Ok(ref j) if profundidad(j) == 4));
        assert_eq!(profundidad(&Json::Obj(vec![("a".into(), Json::Int(1))])), 1);
    }

    #[test]
    fn treinta_y_dos_niveles_si_treinta_y_tres_no() {
        let doc = |n: usize| format!("{{\"a\":{}{}}}", "[".repeat(n - 1), "]".repeat(n - 1));
        assert!(analizar(doc(32).as_bytes()).is_ok());
        assert!(analizar(doc(33).as_bytes()).is_err());
        // Muy por encima del límite de recursión de serde_json: error, no pánico.
        assert!(analizar(doc(5000).as_bytes()).is_err());
    }

    #[test]
    fn claves_duplicadas() {
        assert!(analizar(br#"{"a":1,"a":1}"#).is_err());
        assert!(analizar(br#"{"a":{"b":1,"b":2}}"#).is_err());
        assert!(analizar(br#"{"a":{"b":1},"b":{"b":1}}"#).is_ok());
    }
}
