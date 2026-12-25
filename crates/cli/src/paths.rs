//! Rutas de la línea de órdenes que llevan al mismo archivo.

use std::fs;
use std::path::{Path, PathBuf};

/// Carpeta de una ruta; la actual si es un nombre solo.
fn parent(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// Ruta canónica del archivo al que lleva `path`, exista o no: sigue los
/// enlaces simbólicos, también los que apuntan a un archivo que aún no existe.
fn target(path: &Path) -> PathBuf {
    let mut path = path.to_path_buf();
    // Tantos saltos como sigue Linux antes de rendirse.
    for _ in 0..40 {
        if let Ok(real) = fs::canonicalize(&path) {
            return real;
        }
        let Ok(link) = fs::read_link(&path) else {
            break;
        };
        // Un destino relativo parte de la carpeta del enlace.
        path = parent(&path).join(link);
    }
    match (fs::canonicalize(parent(&path)), path.file_name()) {
        (Ok(directory), Some(name)) => directory.join(name),
        _ => path,
    }
}

/// Si las dos rutas son enlaces duros de un archivo que existe.
#[cfg(unix)]
fn hard_linked(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;

    matches!(
        (fs::metadata(a), fs::metadata(b)),
        (Ok(a), Ok(b)) if (a.dev(), a.ino()) == (b.dev(), b.ino())
    )
}

#[cfg(not(unix))]
fn hard_linked(_: &Path, _: &Path) -> bool {
    false
}

/// Si escribir en una de las rutas cambiaría lo que hay en la otra.
pub(crate) fn same_file(a: &Path, b: &Path) -> bool {
    target(a) == target(b) || hard_linked(a, b)
}
