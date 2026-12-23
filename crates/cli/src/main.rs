//! CLI de `retall`: lee un pedido JSON y escribe la solución en JSON
//! (contrato en `judge/ejecutor/NOTAS.md`).

mod format;

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{ArgGroup, Parser};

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
    /// Semilla; la heurística constructiva no usa azar.
    #[arg(long)]
    semilla: u64,
    /// Límite de tiempo; la heurística constructiva termina sola.
    #[arg(long, group = "budget")]
    limite_ms: Option<u64>,
    /// Presupuesto de iteraciones; la heurística constructiva no itera.
    #[arg(long, group = "budget")]
    iteraciones: Option<u64>,
}

fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let named = format::read_order(&fs::read_to_string(&args.pedido)?)?;
    let solution = retall_core::solve(&named.order)?;
    fs::write(&args.solucion, format::write_solution(&named, &solution)?)?;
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
