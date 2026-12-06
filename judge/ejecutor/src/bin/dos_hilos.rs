//! Solver de prueba del código `HILOS`: cumple el contrato del ejecutor como
//! `trivial`, pero antes mantiene ocupados varios hilos en paralelo (uno por
//! núcleo, al menos dos) hasta que, según su propia estimación, el tiempo de
//! CPU del proceso supera al de reloj en [`EXCESO`]. Lo usa
//! `tests/ejecutor.rs` para comprobar que el ejecutor detecta un solver con
//! más de un hilo.
//!
//! Por qué no basta con «dos hilos ocupados durante 500 ms»: con la máquina
//! cargada, el sistema puede no darles dos núcleos a la vez, y entonces el
//! tiempo de CPU no supera al de reloj y el ejecutor, con razón, no da
//! `HILOS` (la regla mide CPU frente a reloj, no hilos). Por eso:
//! - Los hilos siguen hasta haber ejecutado de verdad en paralelo lo
//!   suficiente, en vez de un tiempo fijo.
//! - Hay un hilo por núcleo y no solo dos: con 20 procesos ocupados en 10
//!   núcleos, dos hilos reciben unos 10/22 de núcleo cada uno y su CPU queda
//!   por debajo del reloj (medido); diez hilos reciben unos 10/30 cada uno,
//!   más de 3 veces el reloj.
//!
//! Si no lo consiguen en [`TOPE`], el solver falla con un mensaje que lo
//! dice, en vez de dar una solución válida que el test no sabría distinguir.

use std::hint::black_box;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// Exceso de CPU sobre reloj que buscan los hilos: bastante más que la
/// tolerancia de 50 ms del ejecutor, para cubrir lo que el ejecutor mide y
/// estos hilos no ven (el arranque del proceso, la lectura del pedido y la
/// escritura de la solución) y el error de la estimación.
const EXCESO: Duration = Duration::from_millis(500);

/// Tiempo máximo que lo intentan.
const TOPE: Duration = Duration::from_secs(5);

/// Un intervalo entre dos lecturas del reloj menor que este cuenta como
/// tiempo en CPU; uno mayor, como tiempo sin CPU (el hilo estaba parado).
/// Así cada hilo estima su tiempo de CPU sin llamadas al sistema; si se
/// equivoca, es por defecto.
const UMBRAL: Duration = Duration::from_micros(20);

/// Gira hasta que `fin` se active y va publicando en `cpu_ns` su tiempo de
/// CPU estimado.
fn ocupar(fin: &AtomicBool, cpu_ns: &AtomicU64) {
    let mut ultimo = Instant::now();
    let mut total = Duration::ZERO;
    let mut x = 0u64;
    while !fin.load(Ordering::Relaxed) {
        x = black_box(x.wrapping_add(1));
        let ahora = Instant::now();
        let d = ahora.saturating_duration_since(ultimo);
        ultimo = ahora;
        if d < UMBRAL {
            total = total.saturating_add(d);
            cpu_ns.store(
                u64::try_from(total.as_nanos()).unwrap_or(u64::MAX),
                Ordering::Relaxed,
            );
        }
    }
}

/// Mantiene un hilo ocupado por núcleo (al menos dos) hasta que su CPU
/// estimada supera el reloj en [`EXCESO`].
fn en_paralelo() -> Result<(), String> {
    let hilos = thread::available_parallelism().map_or(2, |n| n.get().max(2));
    let inicio = Instant::now();
    let fin = AtomicBool::new(false);
    let cpu: Vec<AtomicU64> = (0..hilos).map(|_| AtomicU64::new(0)).collect();
    let conseguido = thread::scope(|s| {
        for c in &cpu {
            let fin = &fin;
            s.spawn(move || ocupar(fin, c));
        }
        let mut conseguido = false;
        while inicio.elapsed() < TOPE {
            thread::sleep(Duration::from_millis(5));
            let total = cpu
                .iter()
                .map(|c| c.load(Ordering::Relaxed))
                .fold(0u64, u64::saturating_add);
            let reloj = inicio.elapsed().saturating_add(EXCESO);
            if u128::from(total) > reloj.as_nanos() {
                conseguido = true;
                break;
            }
        }
        fin.store(true, Ordering::Relaxed);
        conseguido
    });
    if conseguido {
        Ok(())
    } else {
        Err(format!(
            "no consigue ejecutar {hilos} hilos en paralelo en {} s",
            TOPE.as_secs()
        ))
    }
}

fn ejecutar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut pedido, mut solucion) = (None, None);
    for par in args.chunks(2) {
        match par {
            [a, v] if a == "--pedido" => pedido = Some(v),
            [a, v] if a == "--solucion" => solucion = Some(v),
            _ => {}
        }
    }
    // Sin argumentos termina enseguida, sin ocupar los hilos: así el test
    // puede ejecutarlo una vez antes para quitar la latencia de la primera
    // ejecución.
    let (pedido, solucion) = pedido.zip(solucion).ok_or("faltan --pedido o --solucion")?;
    en_paralelo()?;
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
