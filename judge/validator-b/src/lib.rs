//! Validador B de retall v1.
//!
//! Implementa judge/REGLAS.md y el contrato del validador de judge/FORMATO.md §5,
//! sin compartir código con el validador A ni con el solver.

mod formato;
mod json;
mod reglas;

use std::ffi::OsString;
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Código de un fallo: `F` (formato) o `Rn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codigo {
    /// Error de formato.
    F,
    /// Regla n de REGLAS.md.
    R(u8),
}

impl fmt::Display for Codigo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::F => write!(f, "F"),
            Self::R(n) => write!(f, "R{n}"),
        }
    }
}

/// Primer fallo de un caso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fallo {
    /// Código informado.
    pub codigo: Codigo,
    /// Motivo, texto libre.
    pub motivo: String,
}

fn formato(motivo: String) -> Fallo {
    Fallo {
        codigo: Codigo::F,
        motivo,
    }
}

/// Valida un caso a partir del contenido del pedido y de una función que lee la
/// solución (solo se llama si el pedido cumple su formato y R1–R6).
///
/// # Errors
///
/// Devuelve el primer fallo en el orden de FORMATO.md §5.3.
pub fn validar(
    pedido: &[u8],
    leer_solucion: impl FnOnce() -> Result<Vec<u8>, String>,
) -> Result<(), Fallo> {
    let pedido = json::analizar(pedido)
        .and_then(formato::leer_pedido)
        .map_err(|m| formato(format!("pedido: {m}")))?;
    reglas::reglas_pedido(&pedido)?;
    let bytes = leer_solucion().map_err(|m| formato(format!("solución: {m}")))?;
    let solucion = json::analizar(&bytes)
        .and_then(|v| formato::leer_solucion(v, &pedido))
        .map_err(|m| formato(format!("solución: {m}")))?;
    reglas::reglas_solucion(&pedido, &solucion)
}

fn leer(ruta: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(ruta).map_err(|e| format!("no se puede leer {}: {e}", ruta.display()))
}

/// Valida un caso a partir de las rutas del pedido y de la solución.
///
/// # Errors
///
/// Devuelve el primer fallo en el orden de FORMATO.md §5.3; un archivo que no
/// se puede leer es un error de formato.
pub fn validar_rutas(pedido: &Path, solucion: &Path) -> Result<(), Fallo> {
    let bytes = leer(pedido).map_err(|m| formato(format!("pedido: {m}")))?;
    validar(&bytes, || leer(solucion))
}

/// Nombre del caso: último segmento de la ruta de la solución tal como se
/// escribe (lo que sigue a la última `/`, sin normalizar la ruta) y sin un
/// sufijo final `.json` exacto (FORMATO.md §5.1).
#[must_use]
pub fn nombre_caso(solucion: &Path) -> String {
    let bytes = solucion.as_os_str().as_encoded_bytes();
    let segmento = bytes.rsplit(|&b| b == b'/').next().unwrap_or(bytes);
    let base = String::from_utf8_lossy(segmento);
    let base = base.strip_suffix(".json").unwrap_or(&base);
    una_linea(base)
}

/// Sustituye los caracteres de control para que la salida sea de una línea.
fn una_linea(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { '?' } else { c })
        .collect()
}

/// Línea de salida de un caso: `VALID <caso>` o `ERROR <caso> <código> <motivo>`.
#[must_use]
pub fn linea(caso: &str, resultado: &Result<(), Fallo>) -> String {
    match resultado {
        Ok(()) => format!("VALID {caso}"),
        Err(f) => format!("ERROR {caso} {} {}", f.codigo, una_linea(&f.motivo)),
    }
}

/// Patrón de identificadores de FORMATO.md §1.
fn es_identificador(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Casos de la invocación, o el motivo del error de uso (FORMATO.md §5.5).
fn casos_de_argumentos(args: &[OsString]) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    let casos = rutas_de_argumentos(args)?;
    if casos.is_empty() {
        return Err("ningún caso".into());
    }
    let mut vistos = std::collections::BTreeSet::new();
    for (_, solucion) in &casos {
        let nombre = nombre_caso(solucion);
        if !es_identificador(&nombre) || nombre == "." || nombre == ".." {
            return Err(format!(
                "el nombre de caso {nombre:?} de {} no cumple el patrón de identificadores o es . o ..",
                solucion.to_string_lossy()
            ));
        }
        if !vistos.insert(nombre.into_bytes()) {
            return Err(format!(
                "el nombre de caso de {} repite el de otro caso de la invocación",
                solucion.to_string_lossy()
            ));
        }
    }
    Ok(casos)
}

fn rutas_de_argumentos(args: &[OsString]) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    for (i, a) in args.iter().enumerate() {
        if a.as_encoded_bytes().starts_with(b"--") && !(i == 0 && a == "--lista") {
            return Err(format!(
                "argumento no admitido: {} (solo --lista como primer argumento)",
                a.to_string_lossy()
            ));
        }
    }
    if args.first().is_some_and(|a| a == "--lista") {
        let [_, archivo] = args else {
            return Err("--lista necesita exactamente un archivo".into());
        };
        let bytes = std::fs::read(archivo).map_err(|e| {
            format!(
                "no se puede leer la lista {}: {e}",
                archivo.to_string_lossy()
            )
        })?;
        let texto = String::from_utf8(bytes).map_err(|_| "la lista no es UTF-8".to_string())?;
        if texto.contains('\r') {
            return Err("la lista contiene CR".into());
        }
        let mut casos = Vec::new();
        for (n, l) in texto.split('\n').enumerate() {
            if l.is_empty() {
                continue;
            }
            match l.split('\t').collect::<Vec<_>>().as_slice() {
                [p, s] if !p.is_empty() && !s.is_empty() => {
                    casos.push((PathBuf::from(p), PathBuf::from(s)));
                }
                _ => {
                    return Err(format!(
                        "línea {} de la lista: se esperaba <pedido><TAB><solución>",
                        n.saturating_add(1)
                    ));
                }
            }
        }
        return Ok(casos);
    }
    if !args.len().is_multiple_of(2) {
        return Err("número impar de rutas".into());
    }
    Ok(args
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[p, s]| (PathBuf::from(p), PathBuf::from(s)))
        .collect())
}

/// Ejecuta el validador con los argumentos dados (sin el nombre del programa) y
/// devuelve el código de salida de FORMATO.md §5.5.
pub fn ejecutar(args: &[OsString], salida: &mut dyn Write, errores: &mut dyn Write) -> i32 {
    let casos = match casos_de_argumentos(args) {
        Ok(c) => c,
        Err(m) => {
            // Si stderr falla no hay nada más que hacer: el código ya lo dice.
            let _ = writeln!(errores, "error de uso: {m}");
            let _ = writeln!(
                errores,
                "uso: validator-b <pedido.json> <solucion.json> [...] | --lista <archivo>"
            );
            return 2;
        }
    };
    let (mut validas, mut invalidas, mut r22) = (0u64, 0u64, false);
    for (pedido, solucion) in &casos {
        let res = validar_rutas(pedido, solucion);
        match &res {
            Ok(()) => validas = validas.saturating_add(1),
            Err(f) => {
                invalidas = invalidas.saturating_add(1);
                r22 |= f.codigo == Codigo::R(22);
            }
        }
        if writeln!(salida, "{}", linea(&nombre_caso(solucion), &res)).is_err() {
            return 2;
        }
    }
    if writeln!(salida, "RESUMEN validas={validas} invalidas={invalidas}").is_err()
        || salida.flush().is_err()
    {
        return 2;
    }
    if r22 {
        2
    } else if invalidas > 0 {
        1
    } else {
        0
    }
}
