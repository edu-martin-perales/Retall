//! CLI del validador A (contrato de FORMATO.md §5).
//!
//! ```text
//! validator-a <pedido.json> <solucion.json> [<pedido.json> <solucion.json> ...]
//! validator-a --lista <archivo>
//! ```

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use validator_a::{Codigo, linea, nombre_caso, validar};

const USO: &str = "uso: validator-a <pedido.json> <solucion.json> [<pedido.json> <solucion.json> ...]\n     validator-a --lista <archivo>   (una línea por caso: <pedido><TAB><solución>)";

/// Casos de la invocación, o el motivo del error de uso (FORMATO.md §5.5).
fn casos(args: &[OsString]) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    let v = rutas(args)?;
    if v.is_empty() {
        return Err("ningún caso".into());
    }
    for (_, solucion) in &v {
        let nombre = nombre_caso(solucion);
        if !es_identificador(&nombre) || nombre == "." || nombre == ".." {
            return Err(format!(
                "el nombre del caso {nombre:?} ({}) no cumple ^[A-Za-z0-9._-]{{1,64}}$ o es . o ..",
                solucion.display()
            ));
        }
    }
    Ok(v)
}

/// Patrón de identificadores de FORMATO.md §1.
fn es_identificador(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn rutas(args: &[OsString]) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    for (i, a) in args.iter().enumerate() {
        if a.as_encoded_bytes().starts_with(b"--") && !(i == 0 && a == "--lista") {
            return Err(format!(
                "argumento no admitido: {} (solo --lista, como primer argumento)",
                a.to_string_lossy()
            ));
        }
    }
    if args.first().is_some_and(|a| a == "--lista") {
        let [_, archivo] = args else {
            return Err("--lista necesita exactamente un archivo".into());
        };
        let bytes = fs::read(archivo)
            .map_err(|e| format!("no se puede leer {}: {e}", Path::new(archivo).display()))?;
        let texto = String::from_utf8(bytes).map_err(|_| "la lista no es UTF-8".to_owned())?;
        if texto.contains('\r') {
            return Err("la lista contiene CR; las líneas se separan solo con LF".into());
        }
        let mut v = Vec::new();
        for (n, l) in texto.split('\n').enumerate() {
            if l.is_empty() {
                continue;
            }
            match l.split('\t').collect::<Vec<_>>().as_slice() {
                [p, s] if !p.is_empty() && !s.is_empty() => {
                    v.push((PathBuf::from(p), PathBuf::from(s)));
                }
                _ => {
                    return Err(format!(
                        "línea {} de la lista: se esperaba <pedido><TAB><solución>",
                        n + 1
                    ));
                }
            }
        }
        Ok(v)
    } else {
        if !args.len().is_multiple_of(2) {
            return Err("se esperan pares <pedido.json> <solucion.json>".into());
        }
        Ok(args
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[p, s]| (PathBuf::from(p), PathBuf::from(s)))
            .collect())
    }
}

fn leer(ruta: &Path) -> Result<Vec<u8>, String> {
    fs::read(ruta).map_err(|e| format!("no se puede leer {}: {e}", ruta.display()))
}

/// Salida estándar como archivo propio, o `None` si no se puede escribir (FORMATO.md §5.5:
/// código 2).
///
/// - `std::io::Stdout` descarta en silencio los EBADF (descriptor 1 abierto solo para
///   lectura); escribir en una copia del descriptor sí los informa.
/// - Si el descriptor 1 llega cerrado, el runtime de Rust lo abre sobre `/dev/null` en modo
///   lectura y escritura antes de `main`, y las escrituras «funcionan». Una redirección
///   `>/dev/null` de la shell lo abre solo para escritura, así que un descriptor 1 que es
///   `/dev/null` y además se puede leer se trata como cerrado.
#[cfg(unix)]
fn salida_estandar() -> Option<Box<dyn Write>> {
    use std::io::Read;
    use std::os::fd::AsFd;
    use std::os::unix::fs::MetadataExt;
    let mut f = fs::File::from(std::io::stdout().as_fd().try_clone_to_owned().ok()?);
    let m = f.metadata().ok()?;
    let nulo = fs::metadata("/dev/null").ok()?;
    if m.dev() == nulo.dev() && m.ino() == nulo.ino() && f.read(&mut [0u8; 1]).is_ok() {
        return None;
    }
    Some(Box::new(std::io::BufWriter::new(f)))
}

#[cfg(not(unix))]
fn salida_estandar() -> Option<Box<dyn Write>> {
    Some(Box::new(std::io::BufWriter::new(std::io::stdout())))
}

fn main() -> ExitCode {
    let Some(mut out) = salida_estandar() else {
        return ExitCode::from(2);
    };
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let casos = match casos(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error de uso: {e}\n{USO}");
            return ExitCode::from(2);
        }
    };

    let (mut validas, mut invalidas, mut fallo_juez) = (0usize, 0usize, false);
    for (pedido, solucion) in &casos {
        let r = validar(leer(pedido), || leer(solucion));
        match &r {
            Ok(()) => validas += 1,
            Err(f) => {
                invalidas += 1;
                fallo_juez |= f.codigo == Codigo::R(22);
            }
        }
        // FORMATO.md §5.5: si no se puede escribir la salida, código 2.
        if writeln!(out, "{}", linea(&nombre_caso(solucion), &r)).is_err() {
            return ExitCode::from(2);
        }
    }
    if writeln!(out, "RESUMEN validas={validas} invalidas={invalidas}").is_err()
        || out.flush().is_err()
    {
        return ExitCode::from(2);
    }

    if fallo_juez {
        ExitCode::from(2)
    } else if invalidas > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
