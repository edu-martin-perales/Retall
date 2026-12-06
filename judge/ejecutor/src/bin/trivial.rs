//! Solver trivial con el contrato del ejecutor (`judge/ejecutor/NOTAS.md`):
//!
//! ```text
//! trivial --pedido <pedido.json> --solucion <solucion.json> --semilla <u64> (--limite-ms <ms> | --iteraciones <n>)
//! ```
//!
//! Ignora la semilla y el límite. Cada pieza va sola en su propia plancha.

use std::process::ExitCode;

fn ejecutar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut pedido = None;
    let mut solucion = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let valor = it.next().ok_or_else(|| format!("falta el valor de {a}"))?;
        match a.as_str() {
            "--pedido" => pedido = Some(valor),
            "--solucion" => solucion = Some(valor),
            "--semilla" | "--limite-ms" | "--iteraciones" => {}
            _ => return Err(format!("argumento desconocido: {a}")),
        }
    }
    let (pedido, solucion) = pedido.zip(solucion).ok_or("faltan --pedido o --solucion")?;
    let texto = std::fs::read_to_string(pedido).map_err(|e| format!("{pedido}: {e}"))?;
    let valor = serde_json::from_str(&texto).map_err(|e| format!("{pedido}: {e}"))?;
    let s = ejecutor::trivial::resolver(&valor)?;
    let texto = serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?;
    std::fs::write(solucion, texto + "\n").map_err(|e| format!("{solucion}: {e}"))
}

fn main() -> ExitCode {
    match ejecutar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("trivial: {e}");
            ExitCode::FAILURE
        }
    }
}
