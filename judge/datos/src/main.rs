//! `generar-control <semilla> <por_grupo> <carpeta>`: escribe un conjunto de
//! control en formato `.ins2D` (`por_grupo` instancias por clase y tamaño).
//!
//! La carpeta no debe existir: se crea. Así nunca se mezclan conjuntos.

use std::path::PathBuf;
use std::process::ExitCode;

use datos::{generador, lector};

fn ejecutar() -> Result<usize, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [semilla, por_grupo, carpeta] = args.as_slice() else {
        return Err("uso: generar-control <semilla> <por_grupo> <carpeta>".into());
    };
    let semilla: u64 = semilla
        .parse()
        .map_err(|_| format!("semilla no válida: {semilla}"))?;
    let por_grupo: u8 = por_grupo
        .parse()
        .map_err(|_| format!("por_grupo no válido: {por_grupo}"))?;
    let carpeta = PathBuf::from(carpeta);
    let conjunto = generador::conjunto(semilla, por_grupo).map_err(|e| e.to_string())?;
    std::fs::create_dir(&carpeta)
        .map_err(|e| format!("no se puede crear {}: {e}", carpeta.display()))?;
    for (nombre, instancia) in &conjunto {
        let ruta = carpeta.join(nombre.archivo());
        std::fs::write(&ruta, lector::escribir(instancia))
            .map_err(|e| format!("no se puede escribir {}: {e}", ruta.display()))?;
    }
    Ok(conjunto.len())
}

fn main() -> ExitCode {
    match ejecutar() {
        Ok(n) => {
            println!("OK {n} instancias");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("ERROR {e}");
            ExitCode::FAILURE
        }
    }
}
