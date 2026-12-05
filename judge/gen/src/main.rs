//! Generador de casos pedido/solución para comparar los validadores
//! (docs/METODO.md, bloque 3.5).
//!
//! ```text
//! gen <casos> <semilla> <directorio>
//! ```
//!
//! Escribe `<directorio>/p/<caso>.json` (pedidos), `<directorio>/s/<caso>.json`
//! (soluciones), `<directorio>/lista.tsv` (entrada de `--lista` de los
//! validadores, con rutas relativas a `<directorio>`) y
//! `<directorio>/esperado.tsv` (`<caso><TAB><código esperado>`, solo
//! informativo: lo que el generador pretendía provocar).

mod azar;
mod base;
mod geom;
mod modelo;
mod perturba;
mod texto;

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use azar::Azar;
use modelo::{Clase, Pedido, Solucion, pedido_json, recorrer, solucion_json};

/// Qué intenta provocar un caso.
#[derive(Clone, Copy, Debug)]
enum Objetivo {
    /// Solución válida.
    Valido,
    /// Error de formato en el pedido.
    FPedido,
    /// Error de formato en la solución.
    FSolucion,
    /// Violación de la regla Rn.
    R(u8),
}

/// Un caso generado.
struct Caso {
    pedido: Vec<u8>,
    solucion: Vec<u8>,
    esperado: String,
    modo: String,
}

fn elegir_objetivo(az: &mut Azar) -> Objetivo {
    // Las reglas geométricas tienen más formas de fallar: van dos veces.
    const REGLAS: [u8; 27] = [
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 12, 13, 14, 16,
        19, 20,
    ];
    match az.rango(0, 999) {
        0..=249 => Objetivo::Valido,
        250..=309 => Objetivo::FPedido,
        310..=399 => Objetivo::FSolucion,
        _ => Objetivo::R(az.elegir(&REGLAS)),
    }
}

/// ¿Hay algún nodo interno con la orientación de R17 equivocada?
fn orientacion_mala(p: &Pedido, s: &Solucion) -> bool {
    s.planchas.iter().filter_map(|k| k.arbol.as_ref()).any(|a| {
        recorrer(a, p.util()).iter().any(|i| {
            matches!(
                (i.prof, i.clase),
                (1, Clase::Interno(false)) | (2, Clase::Interno(true))
            )
        })
    })
}

/// ¿Hay algún nodo interno a profundidad mayor que 2?
fn demasiado_profundo(p: &Pedido, s: &Solucion) -> bool {
    s.planchas.iter().filter_map(|k| k.arbol.as_ref()).any(|a| {
        recorrer(a, p.util())
            .iter()
            .any(|i| i.prof >= 3 && matches!(i.clase, Clase::Interno(_)))
    })
}

fn intento(az: &mut Azar, obj: Objetivo) -> Option<Caso> {
    let g2 = match obj {
        Objetivo::R(15..=20) => true,
        _ => az.pm(500),
    };
    let kerf_min = i64::from(matches!(obj, Objetivo::R(14)));
    let orient: Vec<bool> = match obj {
        Objetivo::R(17) => az.elegir(&[
            vec![false, true],
            vec![false, false],
            vec![true, true],
            vec![false],
        ]),
        Objetivo::R(18) => vec![true, false, az.pm(500), az.pm(500)],
        _ if g2 => vec![true, false],
        _ => (0..az.rango(0, 3)).map(|_| az.pm(500)).collect(),
    };
    let (mut p, mut s) = base::generar(
        az,
        &base::Params {
            g2,
            kerf_min,
            orient: &orient,
        },
    );
    let (esperado, modo) = match obj {
        Objetivo::Valido => {
            let modo = if !g2 && az.pm(300) {
                perturba::mover_junto(az, &p, &mut s, 0)?
            } else {
                "base"
            };
            modelo::recalcular(&p, &mut s);
            ("VALID".to_owned(), modo)
        }
        Objetivo::FPedido | Objetivo::FSolucion => ("F".to_owned(), ""),
        Objetivo::R(n) => {
            if n == 17 && !orientacion_mala(&p, &s) || n == 18 && !demasiado_profundo(&p, &s) {
                return None;
            }
            (format!("R{n}"), perturba::aplicar(az, n, &mut p, &mut s)?)
        }
    };
    let pv = pedido_json(&p);
    let sv = solucion_json(&s);
    let (pedido, solucion, modo) = match obj {
        Objetivo::FPedido => {
            let (t, m) = texto::error_formato(az, &pv, false, g2);
            (t, texto::equivalente(az, &sv).0, format!("pedido-{m}"))
        }
        Objetivo::FSolucion => {
            let (t, m) = texto::error_formato(az, &sv, true, g2);
            (texto::equivalente(az, &pv).0, t, format!("solucion-{m}"))
        }
        _ => {
            let (tp, mp) = texto::equivalente(az, &pv);
            let (ts, ms) = texto::equivalente(az, &sv);
            let extra = [mp, ms]
                .iter()
                .filter(|m| **m != "normal")
                .copied()
                .collect::<Vec<_>>()
                .join("-");
            let modo = if extra.is_empty() {
                modo.to_owned()
            } else {
                format!("{modo}-{extra}")
            };
            (tp, ts, modo)
        }
    };
    Some(Caso {
        pedido,
        solucion,
        esperado,
        modo,
    })
}

/// Nombre de caso que cumple `^[A-Za-z0-9._-]{1,64}$`.
fn nombre(i: usize, esperado: &str, modo: &str) -> String {
    let crudo = format!("c{i:05}-{}-{modo}", esperado.to_ascii_lowercase());
    crudo
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .take(64)
        .collect()
}

fn ejecutar(casos: usize, semilla: u64, dir: &Path) -> std::io::Result<()> {
    let mut az = Azar::new(semilla);
    fs::create_dir_all(dir.join("p"))?;
    fs::create_dir_all(dir.join("s"))?;
    let mut lista = String::new();
    let mut esperados = String::new();
    for i in 0..casos {
        let obj = elegir_objetivo(&mut az);
        let caso = loop {
            if let Some(c) = intento(&mut az, obj) {
                break c;
            }
        };
        let n = nombre(i, &caso.esperado, &caso.modo);
        fs::write(dir.join("p").join(format!("{n}.json")), &caso.pedido)?;
        fs::write(dir.join("s").join(format!("{n}.json")), &caso.solucion)?;
        lista.push_str(&format!("p/{n}.json\ts/{n}.json\n"));
        esperados.push_str(&format!("{n}\t{}\n", caso.esperado));
    }
    fs::write(dir.join("lista.tsv"), lista)?;
    fs::write(dir.join("esperado.tsv"), esperados)?;
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [casos, semilla, dir] = args.as_slice() else {
        eprintln!("uso: gen <casos> <semilla> <directorio>");
        return ExitCode::from(2);
    };
    let (Ok(casos), Ok(semilla)) = (casos.parse::<usize>(), semilla.parse::<u64>()) else {
        eprintln!("uso: gen <casos> <semilla> <directorio>  (casos y semilla, enteros)");
        return ExitCode::from(2);
    };
    match ejecutar(casos, semilla, Path::new(dir)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("gen: {e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lote(semilla: u64) -> Vec<(Vec<u8>, Vec<u8>, String)> {
        let mut az = Azar::new(semilla);
        (0..300)
            .map(|_| {
                let obj = elegir_objetivo(&mut az);
                loop {
                    if let Some(c) = intento(&mut az, obj) {
                        break (c.pedido, c.solucion, c.modo);
                    }
                }
            })
            .collect()
    }

    #[test]
    fn misma_semilla_mismos_casos() {
        assert!(lote(9) == lote(9));
        assert!(lote(9) != lote(10));
    }

    #[test]
    fn nombres_cumplen_el_patron() {
        let n = nombre(12, "R13", "solape+raro/ñ");
        assert!(n.len() <= 64);
        assert!(
            n.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        );
        assert_eq!(nombre(1, "VALID", &"x".repeat(100)).len(), 64);
    }
}
