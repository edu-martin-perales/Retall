//! CLI del validador B: `validator-b <pedido.json> <solucion.json> [...]` o
//! `validator-b --lista <archivo>` (FORMATO.md §5).

use std::io::{BufWriter, Write};
use std::process::ExitCode;

/// Destino de la salida; error si no se puede escribir en ella (FORMATO.md
/// §5.5: código 2).
///
/// `Stdout` de la biblioteca estándar da por buenas las escrituras que fallan
/// con EBADF (descriptor 1 de solo lectura), así que el validador escribe en un
/// duplicado del descriptor, que sí devuelve el error.
///
/// Un descriptor 1 cerrado no llega como tal: antes de `main`, el runtime de
/// Rust lo reabre sobre `/dev/null` para lectura y escritura. La shell abre
/// `>/dev/null` solo para escritura, de modo que se distinguen porque en el
/// primero una lectura funciona (devuelve fin de archivo).
#[cfg(unix)]
fn destino() -> std::io::Result<std::fs::File> {
    use std::io::{Error, ErrorKind, Read};
    use std::os::unix::fs::MetadataExt;
    let copia = std::os::fd::AsFd::as_fd(&std::io::stdout()).try_clone_to_owned()?;
    let mut archivo = std::fs::File::from(copia);
    let propio = archivo.metadata()?;
    let null = std::fs::metadata("/dev/null")?;
    let es_null = (propio.dev(), propio.ino()) == (null.dev(), null.ino());
    if es_null && archivo.read(&mut [0u8; 1]).is_ok() {
        return Err(Error::new(ErrorKind::BrokenPipe, "salida estándar cerrada"));
    }
    Ok(archivo)
}

#[cfg(not(unix))]
fn destino() -> std::io::Result<std::io::Stdout> {
    Ok(std::io::stdout())
}

fn main() -> ExitCode {
    let destino = match destino() {
        Ok(d) => d,
        Err(_) => return ExitCode::from(2),
    };
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mut salida = BufWriter::new(destino);
    let mut errores = std::io::stderr();
    let codigo = validator_b::ejecutar(&args, &mut salida, &mut errores);
    let codigo = if salida.flush().is_err() { 2 } else { codigo };
    ExitCode::from(u8::try_from(codigo).unwrap_or(2))
}
