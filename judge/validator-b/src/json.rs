//! Analizador JSON estricto (RFC 8259) con las restricciones de FORMATO.md §1 y §5.2.
//!
//! Rechaza, como error de formato: UTF-8 inválido, sintaxis inválida, claves
//! duplicadas, más de [`PROFUNDIDAD_MAXIMA`] niveles, `null`, números con parte
//! decimal o exponente y enteros fuera de [−2^63, 2^63 − 1]. Ningún campo válido
//! admite `null` ni números no enteros, así que se rechazan al leerlos.

use std::collections::BTreeSet;

/// Profundidad máxima de anidamiento: cada objeto o array cuenta un nivel y la
/// raíz es el nivel 1 (FORMATO.md §5.2).
pub const PROFUNDIDAD_MAXIMA: usize = 32;

/// Valor JSON ya restringido a lo que FORMATO.md puede aceptar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Valor {
    /// `true` o `false`.
    Booleano(bool),
    /// Literal entero sin parte decimal ni exponente.
    Entero(i64),
    /// Cadena ya desescapada.
    Texto(String),
    /// Array.
    Lista(Vec<Valor>),
    /// Objeto, con los campos en el orden del documento (sin claves repetidas).
    Objeto(Vec<(String, Valor)>),
}

/// Analiza un documento completo, cuya raíz debe ser un objeto.
///
/// # Errors
///
/// Devuelve el motivo si el documento no cumple FORMATO.md §1 y §5.2.
pub fn analizar(bytes: &[u8]) -> Result<Valor, String> {
    let texto =
        std::str::from_utf8(bytes).map_err(|_| "el documento no es UTF-8 válido".to_string())?;
    let mut a = Analizador {
        t: texto,
        b: texto.as_bytes(),
        i: 0,
    };
    a.espacios();
    let valor = a.valor(1)?;
    a.espacios();
    if a.i != a.b.len() {
        return Err(format!(
            "contenido sobrante tras el JSON en el byte {}",
            a.i
        ));
    }
    if !matches!(valor, Valor::Objeto(_)) {
        return Err("la raíz del documento no es un objeto".into());
    }
    // Red de seguridad: lo que acepta este analizador también debe aceptarlo
    // serde_json (salvo `-0`, que serde_json lee como flotante pero acepta).
    if serde_json::from_slice::<serde::de::IgnoredAny>(bytes).is_err() {
        return Err("JSON rechazado por serde_json".into());
    }
    Ok(valor)
}

struct Analizador<'a> {
    t: &'a str,
    b: &'a [u8],
    i: usize,
}

impl Analizador<'_> {
    fn ver(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn avanzar(&mut self) {
        self.i = self.i.saturating_add(1);
    }

    fn espacios(&mut self) {
        while matches!(self.ver(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.avanzar();
        }
    }

    fn literal(&mut self, lit: &str) -> Result<(), String> {
        let resto = self.b.get(self.i..).unwrap_or_default();
        if resto.starts_with(lit.as_bytes()) {
            self.i = self.i.saturating_add(lit.len());
            Ok(())
        } else {
            Err(format!("literal inválido en el byte {}", self.i))
        }
    }

    fn valor(&mut self, prof: usize) -> Result<Valor, String> {
        match self.ver() {
            None => Err("fin inesperado del documento".into()),
            Some(b'{') => self.objeto(prof),
            Some(b'[') => self.lista(prof),
            Some(b'"') => self.cadena().map(Valor::Texto),
            Some(b't') => self.literal("true").map(|()| Valor::Booleano(true)),
            Some(b'f') => self.literal("false").map(|()| Valor::Booleano(false)),
            Some(b'n') => {
                self.literal("null")?;
                Err(format!("null no está permitido (byte {})", self.i))
            }
            Some(b'-' | b'0'..=b'9') => self.numero(),
            Some(_) => Err(format!("carácter inesperado en el byte {}", self.i)),
        }
    }

    fn comprobar_profundidad(&self, prof: usize) -> Result<(), String> {
        if prof > PROFUNDIDAD_MAXIMA {
            Err(format!(
                "más de {PROFUNDIDAD_MAXIMA} niveles de anidamiento (byte {})",
                self.i
            ))
        } else {
            Ok(())
        }
    }

    fn objeto(&mut self, prof: usize) -> Result<Valor, String> {
        self.comprobar_profundidad(prof)?;
        self.avanzar();
        self.espacios();
        let mut campos = Vec::new();
        let mut claves = BTreeSet::new();
        if self.ver() == Some(b'}') {
            self.avanzar();
            return Ok(Valor::Objeto(campos));
        }
        loop {
            self.espacios();
            if self.ver() != Some(b'"') {
                return Err(format!("se esperaba una clave en el byte {}", self.i));
            }
            let clave = self.cadena()?;
            if !claves.insert(clave.clone()) {
                return Err(format!("clave duplicada `{clave}`"));
            }
            self.espacios();
            if self.ver() != Some(b':') {
                return Err(format!("se esperaba `:` en el byte {}", self.i));
            }
            self.avanzar();
            self.espacios();
            let v = self.valor(prof.saturating_add(1))?;
            campos.push((clave, v));
            self.espacios();
            match self.ver() {
                Some(b',') => self.avanzar(),
                Some(b'}') => {
                    self.avanzar();
                    return Ok(Valor::Objeto(campos));
                }
                _ => return Err(format!("se esperaba `,` o `}}` en el byte {}", self.i)),
            }
        }
    }

    fn lista(&mut self, prof: usize) -> Result<Valor, String> {
        self.comprobar_profundidad(prof)?;
        self.avanzar();
        self.espacios();
        let mut elementos = Vec::new();
        if self.ver() == Some(b']') {
            self.avanzar();
            return Ok(Valor::Lista(elementos));
        }
        loop {
            self.espacios();
            elementos.push(self.valor(prof.saturating_add(1))?);
            self.espacios();
            match self.ver() {
                Some(b',') => self.avanzar(),
                Some(b']') => {
                    self.avanzar();
                    return Ok(Valor::Lista(elementos));
                }
                _ => return Err(format!("se esperaba `,` o `]` en el byte {}", self.i)),
            }
        }
    }

    fn digitos(&mut self) -> usize {
        let inicio = self.i;
        while matches!(self.ver(), Some(b'0'..=b'9')) {
            self.avanzar();
        }
        self.i.saturating_sub(inicio)
    }

    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.i;
        let negativo = self.ver() == Some(b'-');
        if negativo {
            self.avanzar();
        }
        let ini_dig = self.i;
        match self.ver() {
            Some(b'0') => self.avanzar(),
            Some(b'1'..=b'9') => {
                self.digitos();
            }
            _ => return Err(format!("número mal formado en el byte {inicio}")),
        }
        let fin_dig = self.i;
        let mut no_entero = false;
        if self.ver() == Some(b'.') {
            self.avanzar();
            if self.digitos() == 0 {
                return Err(format!("número mal formado en el byte {inicio}"));
            }
            no_entero = true;
        }
        if matches!(self.ver(), Some(b'e' | b'E')) {
            self.avanzar();
            if matches!(self.ver(), Some(b'+' | b'-')) {
                self.avanzar();
            }
            if self.digitos() == 0 {
                return Err(format!("número mal formado en el byte {inicio}"));
            }
            no_entero = true;
        }
        if no_entero {
            return Err(format!(
                "número con parte decimal o exponente en el byte {inicio}"
            ));
        }
        let digitos = self.b.get(ini_dig..fin_dig).unwrap_or_default();
        // i64 tiene como mucho 19 cifras; con 20 o más ya está fuera de rango.
        if digitos.len() > 19 {
            return Err(format!(
                "entero fuera de [-2^63, 2^63-1] en el byte {inicio}"
            ));
        }
        let mut v: i128 = 0;
        for d in digitos {
            v = v
                .saturating_mul(10)
                .saturating_add(i128::from(d.saturating_sub(b'0')));
        }
        if negativo {
            v = v.saturating_neg();
        }
        i64::try_from(v)
            .map(Valor::Entero)
            .map_err(|_| format!("entero fuera de [-2^63, 2^63-1] en el byte {inicio}"))
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let mut v: u32 = 0;
        for _ in 0..4 {
            let d = match self.ver() {
                Some(c @ b'0'..=b'9') => c.saturating_sub(b'0'),
                Some(c @ b'a'..=b'f') => c.saturating_sub(b'a').saturating_add(10),
                Some(c @ b'A'..=b'F') => c.saturating_sub(b'A').saturating_add(10),
                _ => return Err(format!("escape \\u mal formado en el byte {}", self.i)),
            };
            v = v.saturating_mul(16).saturating_add(u32::from(d));
            self.avanzar();
        }
        Ok(v)
    }

    fn cadena(&mut self) -> Result<String, String> {
        self.avanzar(); // comilla de apertura
        let mut s = String::new();
        loop {
            let inicio = self.i;
            while let Some(c) = self.ver() {
                if c == b'"' || c == b'\\' || c < 0x20 {
                    break;
                }
                self.avanzar();
            }
            // Solo se para en bytes ASCII, así que el corte cae en límite de carácter.
            s.push_str(self.t.get(inicio..self.i).unwrap_or_default());
            match self.ver() {
                None => return Err("cadena sin cerrar".into()),
                Some(b'"') => {
                    self.avanzar();
                    return Ok(s);
                }
                Some(b'\\') => {
                    self.avanzar();
                    let c = self.escape()?;
                    s.push(c);
                }
                Some(_) => {
                    return Err(format!(
                        "carácter de control sin escapar en una cadena (byte {})",
                        self.i
                    ));
                }
            }
        }
    }

    fn escape(&mut self) -> Result<char, String> {
        let c = match self.ver() {
            Some(b'"') => '"',
            Some(b'\\') => '\\',
            Some(b'/') => '/',
            Some(b'b') => '\u{8}',
            Some(b'f') => '\u{c}',
            Some(b'n') => '\n',
            Some(b'r') => '\r',
            Some(b't') => '\t',
            Some(b'u') => {
                self.avanzar();
                let alto = self.hex4()?;
                return match alto {
                    0xD800..=0xDBFF => {
                        if self.literal("\\u").is_err() {
                            return Err("sustituto UTF-16 alto sin pareja".into());
                        }
                        let bajo = self.hex4()?;
                        if !(0xDC00..=0xDFFF).contains(&bajo) {
                            return Err("sustituto UTF-16 alto sin pareja".into());
                        }
                        let cp = 0x10000u32
                            .saturating_add((alto.saturating_sub(0xD800)) << 10)
                            .saturating_add(bajo.saturating_sub(0xDC00));
                        char::from_u32(cp).ok_or_else(|| "escape \\u inválido".to_string())
                    }
                    0xDC00..=0xDFFF => Err("sustituto UTF-16 bajo sin pareja".into()),
                    _ => char::from_u32(alto).ok_or_else(|| "escape \\u inválido".to_string()),
                };
            }
            _ => return Err(format!("escape inválido en el byte {}", self.i)),
        };
        self.avanzar();
        Ok(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anidado(niveles: usize) -> String {
        // Raíz objeto (nivel 1) y niveles − 1 arrays dentro.
        let mut s = String::from("{\"a\":");
        for _ in 1..niveles {
            s.push('[');
        }
        s.push('1');
        for _ in 1..niveles {
            s.push(']');
        }
        s.push('}');
        s
    }

    #[test]
    fn profundidad_32_valida_33_invalida() {
        assert!(analizar(anidado(32).as_bytes()).is_ok());
        let e = analizar(anidado(33).as_bytes()).unwrap_err();
        assert!(e.contains("niveles"), "{e}");
    }

    #[test]
    fn profundidad_hostil_no_desborda_la_pila() {
        assert!(analizar(anidado(100_000).as_bytes()).is_err());
    }

    #[test]
    fn enteros() {
        assert_eq!(
            analizar(b"{\"a\":-0}").unwrap(),
            Valor::Objeto(vec![("a".into(), Valor::Entero(0))])
        );
        assert_eq!(
            analizar(b"{\"a\":9223372036854775807,\"b\":-9223372036854775808}").unwrap(),
            Valor::Objeto(vec![
                ("a".into(), Valor::Entero(i64::MAX)),
                ("b".into(), Valor::Entero(i64::MIN))
            ])
        );
        for malo in [
            "{\"a\":9223372036854775808}",
            "{\"a\":-9223372036854775809}",
            "{\"a\":100000000000000000000000}",
            "{\"a\":10.0}",
            "{\"a\":1e1}",
            "{\"a\":1E+1}",
            "{\"a\":-0.0}",
            "{\"a\":01}",
            "{\"a\":+1}",
            "{\"a\":-}",
            "{\"a\":1.}",
            "{\"a\":.5}",
        ] {
            assert!(analizar(malo.as_bytes()).is_err(), "{malo}");
        }
    }

    #[test]
    fn claves_duplicadas_tras_desescapar() {
        assert!(analizar(b"{\"a\":1,\"a\":2}").is_err());
        assert!(analizar(b"{\"a\":1,\"\\u0061\":2}").is_err());
        assert!(analizar(b"{\"a\":{\"a\":1}}").is_ok());
    }

    #[test]
    fn cadenas() {
        let v = analizar("{\"a\":\"\\u00e1\\ud83d\\ude00\\n\\/ñ\"}".as_bytes()).unwrap();
        assert_eq!(
            v,
            Valor::Objeto(vec![("a".into(), Valor::Texto("á😀\n/ñ".into()))])
        );
        for malo in [
            "{\"a\":\"\\ud800\"}",
            "{\"a\":\"\\udc00\"}",
            "{\"a\":\"\\ud800\\u0041\"}",
            "{\"a\":\"\\x\"}",
            "{\"a\":\"\u{1}\"}",
            "{\"a\":\"sin cerrar}",
        ] {
            assert!(analizar(malo.as_bytes()).is_err(), "{malo:?}");
        }
    }

    #[test]
    fn documentos_invalidos() {
        for malo in [
            &b""[..],
            b"[]",
            b"1",
            b"\"x\"",
            b"null",
            b"{\"a\":null}",
            b"{} {}",
            b"{\"a\":1,}",
            b"{\"a\" 1}",
            b"{'a':1}",
            b"\xEF\xBB\xBF{}",
            b"{\"a\":\"\xff\"}",
            b"{\"a\":tru}",
        ] {
            assert!(
                analizar(malo).is_err(),
                "{:?}",
                String::from_utf8_lossy(malo)
            );
        }
        assert!(analizar(b" \t\r\n{ \"a\" : [ true , false ] }\n").is_ok());
    }
}
