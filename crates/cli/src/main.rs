//! CLI de `retall`: lee un pedido JSON y escribe la solución en JSON
//! (contrato en `judge/ejecutor/NOTAS.md`) y, si se pide, dibujada en SVG.

mod format;
mod output;
mod paths;
mod svg;

use std::error::Error;
use std::fmt::Display;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{ArgGroup, Parser};
use retall_core::Budget;

/// Calcula el plan de corte de un pedido. Ninguna salida se escribe sobre el
/// pedido ni sobre la otra salida.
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
    /// de `--limite-ms`. No puede ser el archivo de `--pedido` ni el de
    /// `--solucion`: dos rutas iguales se rechazan, también `/dev/null` y
    /// `/dev/stdout`.
    #[arg(long)]
    svg: Option<PathBuf>,
}

/// Parte del límite que se reserva para escribir la solución y salir: un
/// décimo, hasta 50 ms.
fn search_time(limit_ms: u64) -> Duration {
    Duration::from_millis(limit_ms - (limit_ms / 10).min(50))
}

/// Añade a un error la ruta del archivo que lo ha dado.
fn at<E: Display>(path: &Path) -> impl FnOnce(E) -> String {
    move |e| format!("{}: {e}", path.display())
}

/// Aviso previo al cálculo: falla si dos de las rutas dadas parecen el mismo
/// archivo. No es lo que protege los archivos, porque no todo se ve en las
/// rutas: eso lo hace `output::write` al escribir.
fn check_distinct(args: &Args) -> Result<(), String> {
    let (order, solution) = (("--pedido", &args.pedido), ("--solucion", &args.solucion));
    let mut pairs = vec![(order, solution)];
    if let Some(svg) = &args.svg {
        let svg = ("--svg", svg);
        pairs.extend([(order, svg), (solution, svg)]);
    }
    match pairs.iter().find(|(a, b)| paths::same_file(a.1, b.1)) {
        Some((a, b)) => Err(output::same_file_error(a.0, b.0)),
        None => Ok(()),
    }
}

fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let start = Instant::now();
    check_distinct(args)?;
    // El pedido sigue abierto hasta el final, para compararlo con las salidas.
    let mut order = File::open(&args.pedido).map_err(at(&args.pedido))?;
    let mut json = String::new();
    order.read_to_string(&mut json).map_err(at(&args.pedido))?;
    let named = format::read_order(&json).map_err(at(&args.pedido))?;
    let time = args.limite_ms.map(search_time);
    let expired = || time.is_some_and(|time| start.elapsed() >= time);
    let budget = Budget {
        seed: args.semilla,
        iterations: args.iteraciones.unwrap_or(u64::MAX),
        expired: &expired,
    };
    let solution = retall_core::solve(&named.order, &budget)?;
    let json = format::write_solution(&named, &solution)?;
    let order = ("--pedido", &order);
    let written = output::write("--solucion", &args.solucion, &json, &[order])?;
    if let Some(path) = &args.svg {
        let drawing = svg::draw(&named, &solution).ok_or("el dibujo SVG desborda")?;
        let mut keep = vec![order];
        keep.extend(written.as_ref().map(|file| ("--solucion", file)));
        output::write("--svg", path, &drawing, &keep)?;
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
