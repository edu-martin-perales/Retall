//! Solver de prueba del código `HILOS`: cumple el contrato del ejecutor como
//! `trivial`, pero antes mantiene dos hilos ocupados durante 500 ms. Lo usa
//! `tests/ejecutor.rs` para comprobar que el ejecutor detecta un solver con
//! más de un hilo.

use std::hint::black_box;
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};

fn ocupar(d: Duration) -> u64 {
    let inicio = Instant::now();
    let mut x = 0u64;
    while inicio.elapsed() < d {
        x = black_box(x.wrapping_add(1));
    }
    x
}

fn ejecutar() -> Result<(), String> {
    let d = Duration::from_millis(500);
    let otro = thread::spawn(move || ocupar(d));
    black_box(ocupar(d));
    otro.join().map_err(|_| "el segundo hilo falla")?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut pedido, mut solucion) = (None, None);
    for par in args.chunks(2) {
        match par {
            [a, v] if a == "--pedido" => pedido = Some(v),
            [a, v] if a == "--solucion" => solucion = Some(v),
            _ => {}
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
            eprintln!("dos_hilos: {e}");
            ExitCode::FAILURE
        }
    }
}
