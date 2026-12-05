//! Serialización y mutaciones del texto JSON: reescrituras equivalentes
//! (siguen siendo válidas) y errores de formato (FORMATO.md §1 y §5.2).

use serde_json::{Map, Value};

use crate::azar::Azar;

/// Marca que se sustituye por texto JSON en bruto tras serializar.
const MARCA: &str = "@@MARCA@@";

/// Serializa en una línea.
pub fn compacto<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

/// Serializa con sangría.
fn bonito<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

/// Rutas (JSON pointer) de todos los objetos del documento.
fn objetos(v: &Value, ruta: &str, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            out.push(ruta.to_owned());
            for (k, h) in m {
                objetos(h, &format!("{ruta}/{k}"), out);
            }
        }
        Value::Array(a) => {
            for (i, h) in a.iter().enumerate() {
                objetos(h, &format!("{ruta}/{i}"), out);
            }
        }
        _ => {}
    }
}

/// Rutas de todos los campos (pares clave/valor de objetos).
fn campos(v: &Value) -> Vec<String> {
    let mut objs = Vec::new();
    objetos(v, "", &mut objs);
    let mut out = Vec::new();
    for o in objs {
        if let Some(Value::Object(m)) = v.pointer(&o) {
            for k in m.keys() {
                out.push(format!("{o}/{k}"));
            }
        }
    }
    out
}

fn ultima_clave(ruta: &str) -> &str {
    ruta.rsplit('/').next().unwrap_or("")
}

fn padre(ruta: &str) -> &str {
    ruta.rsplit_once('/').map_or("", |(p, _)| p)
}

/// Campos cuyo valor cumple el predicado.
fn campos_si(v: &Value, f: impl Fn(&str, &Value) -> bool) -> Vec<String> {
    campos(v)
        .into_iter()
        .filter(|r| v.pointer(r).is_some_and(|x| f(r, x)))
        .collect()
}

/// Sustituye el valor en `ruta` por texto en bruto.
fn en_bruto(v: &Value, ruta: &str, raw: &str) -> Option<String> {
    let mut c = v.clone();
    *c.pointer_mut(ruta)? = Value::String(MARCA.to_owned());
    Some(compacto(&c).replacen(&format!("\"{MARCA}\""), raw, 1))
}

/// Escapa el primer carácter ASCII de `s` como `\u00XX`.
fn escapar_uno(az: &mut Azar, s: &str) -> Option<String> {
    let ascii: Vec<usize> = s
        .char_indices()
        .filter(|(_, c)| c.is_ascii_alphanumeric())
        .map(|(i, _)| i)
        .collect();
    if ascii.is_empty() {
        return None;
    }
    let i = ascii[az.indice(ascii.len())];
    let c = s[i..].chars().next()?;
    let esc = if az.pm(500) {
        format!("\\u{:04x}", c as u32)
    } else {
        format!("\\u{:04X}", c as u32)
    };
    Some(format!("{}{}{}", &s[..i], esc, &s[i + c.len_utf8()..]))
}

/// Reescritura que no cambia el significado del documento.
pub fn equivalente(az: &mut Azar, v: &Value) -> (Vec<u8>, &'static str) {
    let base = if az.pm(300) { bonito(v) } else { compacto(v) };
    let modo = az.rango(0, 5);
    let r = match modo {
        // -0 en un entero que vale 0.
        0 => {
            let ceros = campos_si(v, |_, x| x.as_i64() == Some(0));
            if ceros.is_empty() {
                None
            } else {
                let r = az.elegir(&ceros);
                en_bruto(v, &r, "-0").map(|t| (t, "menos-cero"))
            }
        }
        // Clave con un carácter escapado.
        1 => {
            let cs = campos(v);
            let r = az.elegir(&cs);
            let k = ultima_clave(&r).to_owned();
            escapar_uno(az, &k).map(|e| {
                (
                    compacto(v).replacen(&format!("\"{k}\":"), &format!("\"{e}\":"), 1),
                    "clave-escapada",
                )
            })
        }
        // Valor de cadena con un carácter escapado.
        2 => {
            let cs = campos_si(v, |_, x| x.is_string());
            let r = az.elegir(&cs);
            let s = v
                .pointer(&r)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            // Solo cadenas que se serializan sin otros escapes: así el
            // carácter escapado no cae dentro de un escape existente.
            if compacto(&s) != format!("\"{s}\"") {
                return (base.into_bytes(), "normal");
            }
            escapar_uno(az, &s)
                .and_then(|e| en_bruto(v, &r, &format!("\"{e}\"")).map(|t| (t, "valor-escapado")))
        }
        // Espacios en blanco variados entre símbolos.
        3 => Some((
            compacto(v)
                .replace(",\"", " ,\t\"")
                .replace(":", " :\n ")
                .replace("[{", "[ \r\n{"),
            "espacios",
        )),
        _ => None,
    };
    match r {
        Some((t, m)) => (t.into_bytes(), m),
        None => (
            base.into_bytes(),
            if modo == 4 { "bonito" } else { "normal" },
        ),
    }
}

/// Clave de un campo «desconocido».
const DESCONOCIDAS: [&str; 5] = ["extra", "Kerf", "ID", "comentario", "semilla"];

/// Error de formato sobre un documento. `solucion` indica de qué documento se
/// trata, para no quitar campos opcionales o cuya ausencia es una regla.
pub fn error_formato(
    az: &mut Azar,
    v: &Value,
    solucion: bool,
    g2: bool,
) -> (Vec<u8>, &'static str) {
    loop {
        if let Some(r) = intento_f(az, v, solucion, g2) {
            return r;
        }
    }
}

fn intento_f(
    az: &mut Azar,
    v: &Value,
    solucion: bool,
    g2: bool,
) -> Option<(Vec<u8>, &'static str)> {
    let t = |s: String, m: &'static str| Some((s.into_bytes(), m));
    let modos = if solucion { 21 } else { 17 };
    match az.rango(0, modos - 1) {
        0 => {
            let cs: Vec<String> = campos(v)
                .into_iter()
                .filter(|r| {
                    let k = ultima_clave(r);
                    !(k == "margenes" && !solucion || k == "arbol" && solucion)
                })
                .collect();
            let r = az.elegir(&cs);
            let mut c = v.clone();
            if let Some(Value::Object(m)) = c.pointer_mut(padre(&r)) {
                m.remove(ultima_clave(&r));
            }
            t(compacto(&c), "falta-campo")
        }
        1 => {
            let mut os = Vec::new();
            objetos(v, "", &mut os);
            let o = az.elegir(&os);
            let k = az.elegir(&DESCONOCIDAS);
            let mut c = v.clone();
            if let Some(Value::Object(m)) = c.pointer_mut(&o) {
                m.insert(k.to_owned(), Value::from(1));
            }
            t(compacto(&c), "campo-desconocido")
        }
        2 => {
            let r = az.elegir(&campos(v));
            let mut c = v.clone();
            *c.pointer_mut(&r)? = Value::Null;
            t(compacto(&c), "null")
        }
        3 => {
            let r = az.elegir(&campos(v));
            let mut c = v.clone();
            let x = c.pointer_mut(&r)?;
            *x = match x {
                Value::Number(n) => Value::String(n.to_string()),
                Value::String(_) => Value::from(1),
                Value::Bool(b) => Value::from(i64::from(*b)),
                Value::Array(_) => Value::Object(Map::new()),
                Value::Object(_) => Value::Array(Vec::new()),
                Value::Null => return None,
            };
            t(compacto(&c), "tipo-incorrecto")
        }
        4 => {
            let r = az.elegir(&campos_si(v, |_, x| x.is_i64()));
            let n = v.pointer(&r)?.as_i64()?;
            let raw = az.elegir(&[
                format!("{n}.0"),
                format!("{n}e0"),
                format!("{n}E+0"),
                format!("{n}.5"),
                "1e1".to_owned(),
                format!("{n}.00"),
            ]);
            t(en_bruto(v, &r, &raw)?, "no-entero")
        }
        5 => {
            let r = az.elegir(&campos_si(v, |_, x| x.is_i64()));
            let raw = az.elegir(&[
                "9223372036854775808",
                "-9223372036854775809",
                "18446744073709551616",
                "99999999999999999999999",
            ]);
            t(en_bruto(v, &r, raw)?, "fuera-de-i64")
        }
        6 => {
            let cs = campos_si(v, |r, _| {
                matches!(ultima_clave(r), "formato" | "giro" | "cortes" | "tipo")
            });
            let r = az.elegir(&cs);
            let nuevo = match ultima_clave(&r) {
                "formato" => az.elegir(&[
                    "retall-pedido/2",
                    "retall-solucion/1 ",
                    "Retall-pedido/1",
                    "retall-solucion/2",
                    "",
                ]),
                "giro" => az.elegir(&["Fija", "giro180", "", "giro 90", "libre"]),
                "cortes" => az.elegir(&["Horizontales", "diagonales", "horizontal", ""]),
                _ => az.elegir(&["hoja", "Pieza", "corte ", "desperdicios", ""]),
            };
            let mut c = v.clone();
            let x = c.pointer_mut(&r)?;
            let nuevo = if !solucion && x.as_str() == Some("retall-pedido/1") && nuevo.is_empty() {
                "retall-solucion/1"
            } else if solucion && x.as_str() == Some("retall-solucion/1") && nuevo.is_empty() {
                "retall-pedido/1"
            } else {
                nuevo
            };
            if x.as_str() == Some(nuevo) {
                return None;
            }
            *x = Value::from(nuevo);
            t(compacto(&c), "valor-no-admitido")
        }
        7 => {
            let cs = campos_si(v, |r, _| {
                let k = ultima_clave(r);
                k == "pieza" || k == "pedido" || (k == "id" && !solucion)
            });
            let r = az.elegir(&cs);
            let malo = az.elegir(&[
                String::new(),
                "a b".to_owned(),
                "x".repeat(65),
                "ñ".to_owned(),
                "a/b".to_owned(),
                "p1\u{0}".to_owned(),
                "é1".to_owned(),
            ]);
            let mut c = v.clone();
            *c.pointer_mut(&r)? = Value::from(malo);
            t(compacto(&c), "identificador")
        }
        8 => t(format!("\u{feff}{}", compacto(v)), "bom"),
        9 => {
            let s = compacto(v);
            let m = az.rango(0, 3);
            let r = match m {
                0 => s[..s.len() - 1].to_owned(),
                1 => format!("{s}x"),
                2 => s.replacen(':', "=", 1),
                _ => {
                    let i = s.rfind('}')?;
                    format!("{},{}", &s[..i], &s[i..])
                }
            };
            t(r, "json-roto")
        }
        10 | 11 => {
            let mut os = Vec::new();
            objetos(v, "", &mut os);
            let o = az.elegir(&os);
            let m = v.pointer(&o)?.as_object()?;
            if m.is_empty() {
                return None;
            }
            let k = az.elegir(&m.keys().cloned().collect::<Vec<_>>());
            let val = compacto(m.get(&k)?);
            let clave = if az.pm(500) {
                k.clone()
            } else {
                escapar_uno(az, &k)?
            };
            let mut c = v.clone();
            if let Some(Value::Object(mm)) = c.pointer_mut(&o) {
                mm.insert(MARCA.to_owned(), Value::from(MARCA));
            }
            let s = compacto(&c).replacen(
                &format!("\"{MARCA}\":\"{MARCA}\""),
                &format!("\"{clave}\":{val}"),
                1,
            );
            t(s, "clave-duplicada")
        }
        12 => {
            let r = az.elegir(&campos_si(v, |_, x| x.is_string()));
            let raw = az.elegir(&[
                "\"a\\ud800\"",
                "\"\\udc00\"",
                "\"\\ud800\\u0041\"",
                "\"\\uDBFF\"",
                "\"x\\udfffy\"",
            ]);
            t(en_bruto(v, &r, raw)?, "surrogate-suelto")
        }
        13 => {
            let r = az.elegir(&campos(v));
            let d = az.rango(32, 40) as usize;
            let raw = format!("{}{}", "[".repeat(d), "]".repeat(d));
            t(en_bruto(v, &r, &raw)?, "anidamiento")
        }
        14 => {
            let s = compacto(v);
            let r = az.elegir(&[
                format!("[{s}]"),
                "null".to_owned(),
                "42".to_owned(),
                "\"x\"".to_owned(),
            ]);
            t(r, "raiz-no-objeto")
        }
        15 => {
            let r = az.elegir(&["", "   ", "\n"]);
            t(r.to_owned(), "vacio")
        }
        16 => {
            // Byte que no es UTF-8 dentro de una cadena, o carácter de
            // control sin escapar.
            let r = az.elegir(&campos_si(v, |_, x| x.is_string()));
            let mut c = v.clone();
            *c.pointer_mut(&r)? = Value::String(MARCA.to_owned());
            let s = compacto(&c);
            let i = s.find(MARCA)?;
            let mut b = s.as_bytes()[..i].to_vec();
            match az.rango(0, 2) {
                0 => b.extend_from_slice(&[b'a', 0xFF, b'b']),
                1 => b.extend_from_slice(&[0xC3]),
                _ => b.extend_from_slice(b"a\x01b"),
            }
            b.extend_from_slice(&s.as_bytes()[i + MARCA.len()..]);
            Some((b, "bytes-invalidos"))
        }
        // A partir de aquí, solo soluciones.
        17 => {
            let p = v.get("pedido")?.as_str()?;
            let otro = if p.len() < 64 {
                format!("{p}x")
            } else {
                format!("y{}", &p[1..])
            };
            let mut c = v.clone();
            *c.pointer_mut("/pedido")? = Value::from(otro);
            t(compacto(&c), "pedido-distinto")
        }
        18 => {
            let n = v.get("planchas")?.as_array()?.len();
            if n == 0 {
                return None;
            }
            let k = az.indice(n);
            let mut c = v.clone();
            let pl = c.pointer_mut(&format!("/planchas/{k}"))?.as_object_mut()?;
            if g2 {
                let arbol = pl.get_mut("arbol")?.as_object_mut()?;
                let clave = az.elegir(&["desde", "hasta"]);
                arbol.insert(clave.to_owned(), Value::from(0));
                t(compacto(&c), "intervalo-en-raiz")
            } else {
                pl.insert(
                    "arbol".to_owned(),
                    serde_json::json!({"tipo": "desperdicio"}),
                );
                t(compacto(&c), "arbol-en-libre")
            }
        }
        19 => {
            // Hijo sin desde/hasta (solo g2).
            if !g2 {
                return None;
            }
            let cs = campos_si(v, |r, _| {
                let k = ultima_clave(r);
                (k == "desde" || k == "hasta") && r.contains("/hijos/")
            });
            if cs.is_empty() {
                return None;
            }
            let r = az.elegir(&cs);
            let mut c = v.clone();
            if let Some(Value::Object(m)) = c.pointer_mut(padre(&r)) {
                m.remove(ultima_clave(&r));
            }
            t(compacto(&c), "hijo-sin-intervalo")
        }
        _ => {
            // Índice de colocación o booleano con otro tipo JSON.
            let cs = campos_si(v, |r, _| matches!(ultima_clave(r), "girada" | "colocacion"));
            if cs.is_empty() {
                return None;
            }
            let r = az.elegir(&cs);
            let raw = if ultima_clave(&r) == "girada" {
                az.elegir(&["0", "\"true\"", "1", "False"])
            } else {
                az.elegir(&["0.0", "\"0\"", "true", "1e0"])
            };
            t(en_bruto(v, &r, raw)?, "tipo-incorrecto")
        }
    }
}
