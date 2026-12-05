//! CLI del validador A (contrato de FORMATO.md §5).
//!
//! ```text
//! validator-a <pedido.json> <solucion.json> [<pedido.json> <solucion.json> ...]
//! validator-a --lista <archivo>
//! ```

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use validator_a::{Codigo, linea, nombre_caso, validar};

const USO: &str = "uso: validator-a <pedido.json> <solucion.json> [<pedido.json> <solucion.json> ...]\n     validator-a --lista <archivo>   (una línea por caso: <pedido><TAB><solución>)";

fn casos(args: &[OsString]) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    if args.first().is_some_and(|a| a == "--lista") {
        let [_, archivo] = args else {
            return Err("--lista necesita exactamente un archivo".into());
        };
        let bytes = fs::read(archivo)
            .map_err(|e| format!("no se puede leer {}: {e}", Path::new(archivo).display()))?;
        let texto = String::from_utf8(bytes).map_err(|_| "la lista no es UTF-8".to_owned())?;
        if texto.contains('\r') {
            return Err("la lista contiene CR; las líneas se separan solo con LF".into());
        }
        let mut v = Vec::new();
        for (n, l) in texto.split('\n').enumerate() {
            if l.is_empty() {
                continue;
            }
            match l.split('\t').collect::<Vec<_>>().as_slice() {
                [p, s] if !p.is_empty() && !s.is_empty() => {
                    v.push((PathBuf::from(p), PathBuf::from(s)));
                }
                _ => {
                    return Err(format!(
                        "línea {} de la lista: se esperaba <pedido><TAB><solución>",
                        n + 1
                    ));
                }
            }
        }
        Ok(v)
    } else {
        if args.is_empty() || !args.len().is_multiple_of(2) {
            return Err("se esperan pares <pedido.json> <solucion.json>".into());
        }
        Ok(args
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[p, s]| (PathBuf::from(p), PathBuf::from(s)))
            .collect())
    }
}

fn leer(ruta: &Path) -> Result<Vec<u8>, String> {
    fs::read(ruta).map_err(|e| format!("no se puede leer {}: {e}", ruta.display()))
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let casos = match casos(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error de uso: {e}\n{USO}");
            return ExitCode::from(2);
        }
    };

    let mut out = std::io::stdout().lock();
    let (mut validas, mut invalidas, mut fallo_juez) = (0usize, 0usize, false);
    for (pedido, solucion) in &casos {
        let r = validar(leer(pedido), || leer(solucion));
        match &r {
            Ok(()) => validas += 1,
            Err(f) => {
                invalidas += 1;
                fallo_juez |= f.codigo == Codigo::R(22);
            }
        }
        let _ = writeln!(out, "{}", linea(&nombre_caso(solucion), &r));
    }
    let _ = writeln!(out, "RESUMEN validas={validas} invalidas={invalidas}");
    let _ = out.flush();

    if fallo_juez {
        ExitCode::from(2)
    } else if invalidas > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
