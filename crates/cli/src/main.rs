//! CLI de `retall`: lee un pedido JSON y escribe la solución en JSON
//! (contrato en `judge/ejecutor/NOTAS.md`) y, si se pide, dibujada en SVG.

mod format;
mod svg;

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{ArgGroup, Parser};
use retall_core::Budget;

/// Calcula el plan de corte de un pedido.
#[derive(Parser)]
#[command(group(ArgGroup::new("budget").required(true)))]
struct Args {
    /// Pedido en JSON.
    #[arg(long)]
    pedido: PathBuf,
    /// Archivo donde se escribe la solución.
    #[arg(long)]
    solucion: PathBuf,
    /// Semilla del generador aleatorio.
    #[arg(long)]
    semilla: u64,
    /// Límite de tiempo de reloj, en milisegundos.
    #[arg(long, group = "budget")]
    limite_ms: Option<u64>,
    /// Presupuesto de iteraciones de la búsqueda.
    #[arg(long, group = "budget")]
    iteraciones: Option<u64>,
    /// Archivo donde se dibuja la solución en SVG. El dibujo se hace después
    /// de `--limite-ms`.
    #[arg(long)]
    svg: Option<PathBuf>,
}

/// Parte del límite que se reserva para escribir la solución y salir: un
/// décimo, hasta 50 ms.
fn search_time(limit_ms: u64) -> Duration {
    Duration::from_millis(limit_ms - (limit_ms / 10).min(50))
}

fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let start = Instant::now();
    let named = format::read_order(&fs::read_to_string(&args.pedido)?)?;
    let time = args.limite_ms.map(search_time);
    let expired = || time.is_some_and(|time| start.elapsed() >= time);
    let budget = Budget {
        seed: args.semilla,
        iterations: args.iteraciones.unwrap_or(u64::MAX),
        expired: &expired,
    };
    let solution = retall_core::solve(&named.order, &budget)?;
    fs::write(&args.solucion, format::write_solution(&named, &solution)?)?;
    if let Some(path) = &args.svg {
        let drawing = svg::draw(&named, &solution).ok_or("el dibujo SVG desborda")?;
        fs::write(path, drawing).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(&Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("retall: {e}");
            ExitCode::FAILURE
        }
    }
}
