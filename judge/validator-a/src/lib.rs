//! Validador A de retall v1. Implementa judge/REGLAS.md (R1–R22) con el formato y el
//! contrato de judge/FORMATO.md (§5). Escrito solo a partir de esos dos documentos.
//!
//! Decisiones donde FORMATO.md no entra en detalle: ver NOTAS.md.

mod json;
mod modelo;
pub mod reglas;

use std::fmt;
use std::path::Path;

/// Código de una línea `ERROR`: `F` o `R1`…`R22`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codigo {
    F,
    R(u8),
}

impl fmt::Display for Codigo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Codigo::F => f.write_str("F"),
            Codigo::R(n) => write!(f, "R{n}"),
        }
    }
}

/// Primer fallo de un caso según el orden de FORMATO.md §5.3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fallo {
    pub codigo: Codigo,
    pub motivo: String,
}

impl Fallo {
    pub(crate) fn f(motivo: impl Into<String>) -> Self {
        Fallo {
            codigo: Codigo::F,
            motivo: motivo.into(),
        }
    }

    pub(crate) fn r(n: u8, motivo: impl Into<String>) -> Self {
        Fallo {
            codigo: Codigo::R(n),
            motivo: motivo.into(),
        }
    }
}

/// Valida un caso. `pedido` es el contenido del pedido (o el motivo por el que no se pudo
/// leer); `solucion` se llama solo si el pedido cumple su formato y R1–R6.
pub fn validar(
    pedido: Result<Vec<u8>, String>,
    solucion: impl FnOnce() -> Result<Vec<u8>, String>,
) -> Result<(), Fallo> {
    // 1. Formato del pedido.
    let bytes = pedido.map_err(|e| Fallo::f(format!("pedido: {e}")))?;
    let j = json::analizar(&bytes).map_err(|e| Fallo::f(format!("pedido: {e}")))?;
    let ped = modelo::leer_pedido(&j).map_err(Fallo::f)?;
    // 2. R1–R6.
    reglas::pedido(&ped)?;
    // 3. Formato de la solución.
    let bytes = solucion().map_err(|e| Fallo::f(format!("solución: {e}")))?;
    let j = json::analizar(&bytes).map_err(|e| Fallo::f(format!("solución: {e}")))?;
    let sol = modelo::leer_solucion(&j, &ped.id, ped.corte == "g2").map_err(Fallo::f)?;
    // 4 y 5. R7–R21 y R22.
    reglas::solucion(&ped, &sol)
}

/// Atajo para validar contenidos en memoria.
pub fn validar_bytes(pedido: &[u8], solucion: &[u8]) -> Result<(), Fallo> {
    validar(Ok(pedido.to_vec()), || Ok(solucion.to_vec()))
}

/// Nombre del caso: último segmento de la ruta de la solución tal como se escribe (lo que
/// sigue a la última `/`, sin normalizar la ruta), sin un sufijo final `.json` exacto.
pub fn nombre_caso(ruta_solucion: &Path) -> String {
    let bytes = ruta_solucion.as_os_str().as_encoded_bytes();
    let segmento = bytes.rsplit(|&b| b == b'/').next().unwrap_or(bytes);
    let nombre = String::from_utf8_lossy(segmento).into_owned();
    match nombre.strip_suffix(".json") {
        Some(base) => base.to_owned(),
        None => nombre,
    }
}

/// Línea de salida de un caso: `VALID <caso>` o `ERROR <caso> <código> <motivo>`.
pub fn linea(caso: &str, resultado: &Result<(), Fallo>) -> String {
    match resultado {
        Ok(()) => format!("VALID {caso}"),
        Err(f) => {
            let motivo: String = f
                .motivo
                .chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .collect();
            format!("ERROR {caso} {} {motivo}", f.codigo)
        }
    }
}
