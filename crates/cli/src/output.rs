//! Escritura de las salidas sin destruir el pedido ni la otra salida.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::Path;

/// Mensaje de dos opciones que llevan al mismo archivo.
pub(crate) fn same_file_error(a: &str, b: &str) -> String {
    format!("{a} y {b} son el mismo archivo")
}

/// Dispositivo e inodo de un archivo abierto, pedidos en este momento. Solo los
/// archivos normales se pueden destruir: los demás no tienen identidad.
#[cfg(unix)]
fn identity(file: &File) -> io::Result<Option<(u64, u64)>> {
    use std::os::unix::fs::MetadataExt;

    let metadata = file.metadata()?;
    Ok(metadata.is_file().then(|| (metadata.dev(), metadata.ino())))
}

#[cfg(not(unix))]
fn identity(_: &File) -> io::Result<Option<(u64, u64)>> {
    Ok(None)
}

/// Escribe `contents` en `path`, la salida de `option`. `keep` son los archivos
/// ya usados, todavía abiertos, con sus opciones.
///
/// Garantía: ninguna salida se escribe sobre el pedido ni sobre la otra salida.
/// Se comparan los archivos abiertos, no sus rutas: primero se abre la salida
/// sin truncarla y, si es uno de `keep`, se falla sin haber escrito ni truncado
/// nada.
///
/// Límites: no la cumple si otro proceso cambia los archivos a la vez, si la
/// salida es una tubería cuyo otro extremo escribe en uno de ellos ni en un
/// disco montado dos veces con identidades distintas.
///
/// Devuelve la salida abierta si es un archivo normal, para darla en el `keep`
/// de la siguiente. Lo demás se cierra, ya escrito: quien lee una tubería no
/// llega a su final mientras siga abierta.
pub(crate) fn write(
    option: &str,
    path: &Path,
    contents: &str,
    keep: &[(&str, &File)],
) -> Result<Option<File>, String> {
    let at = |e: io::Error| format!("{}: {e}", path.display());
    let output = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(at)?;
    let id = identity(&output).map_err(at)?;
    if id.is_some() {
        for (other, file) in keep {
            if identity(file).map_err(at)? == id {
                return Err(same_file_error(other, option));
            }
        }
    }
    // Con `output` aún abierto: cerrar una tubería daría su final al lector.
    fs::write(path, contents).map_err(at)?;
    Ok(id.map(|_| output))
}
