//! CLI del validador B: `validator-b <pedido.json> <solucion.json> [...]` o
//! `validator-b --lista <archivo>` (FORMATO.md §5).

use std::io::{BufWriter, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let stdout = std::io::stdout();
    let mut salida = BufWriter::new(stdout.lock());
    let mut errores = std::io::stderr();
    let codigo = validator_b::ejecutar(&args, &mut salida, &mut errores);
    let codigo = if salida.flush().is_err() { 2 } else { codigo };
    ExitCode::from(u8::try_from(codigo).unwrap_or(2))
}
