//! CLI del validador B: `validator-b <pedido.json> <solucion.json> [...]` o
//! `validator-b --lista <archivo>` (FORMATO.md §5).

use std::io::{BufWriter, Write};
use std::process::ExitCode;

/// Destino de la salida; error si no se puede obtener (FORMATO.md §5.5:
/// código 2).
///
/// `Stdout` de la biblioteca estándar da por buenas las escrituras que fallan
/// con EBADF (descriptor 1 de solo lectura), así que el validador escribe en un
/// duplicado del descriptor, que sí devuelve el error. Una salida que se
/// descarta sin error (`/dev/null`, también el que abre el runtime de Rust si
/// el descriptor 1 llega cerrado) no es un fallo.
#[cfg(unix)]
fn destino() -> std::io::Result<std::fs::File> {
    let copia = std::os::fd::AsFd::as_fd(&std::io::stdout()).try_clone_to_owned()?;
    Ok(std::fs::File::from(copia))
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
