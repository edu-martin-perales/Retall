//! Comprueba que los dos validadores reales dan el veredicto esperado en los
//! casos hechos a mano de `judge/casos/a-mano/` (kerf y márgenes).
//!
//! `casos.txt` lista los casos: veredicto esperado (`VALID` o el código de
//! FORMATO.md §5.3), pedido y solución. El test compila los validadores en
//! release, exige que la lista y los archivos `*.solucion.json` de la carpeta
//! coincidan, y compara el código de cada validador con el esperado, no solo
//! el de uno con el del otro.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ejecutor::proceso;

/// Un caso de `casos.txt`.
struct Caso {
    esperado: String,
    pedido: String,
    solucion: String,
}

/// Compila `judge/<nombre>` en release y devuelve la ruta de su ejecutable.
fn compilar(judge: &Path, nombre: &str) -> PathBuf {
    let carpeta = judge.join(nombre);
    let salida = Command::new(env!("CARGO"))
        .args(["build", "--release", "--locked", "--quiet"])
        .arg("--manifest-path")
        .arg(carpeta.join("Cargo.toml"))
        // Con CARGO_TARGET_DIR el ejecutable no quedaría en su carpeta.
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap();
    assert!(
        salida.status.success(),
        "no compila {nombre}:\n{}",
        String::from_utf8_lossy(&salida.stderr)
    );
    carpeta.join("target/release").join(nombre)
}

/// Lee `casos.txt` y comprueba que lista, una sola vez, cada solución de la
/// carpeta.
fn leer_casos(carpeta: &Path) -> Vec<Caso> {
    let mut casos = Vec::new();
    let mut listadas = BTreeSet::new();
    let texto = fs::read_to_string(carpeta.join("casos.txt")).unwrap();
    for (i, linea) in texto.lines().enumerate() {
        if linea.is_empty() || linea.starts_with('#') {
            continue;
        }
        let n = i + 1;
        let campos: Vec<&str> = linea.split(' ').collect();
        let [esperado, pedido, solucion] = campos[..] else {
            panic!("casos.txt:{n}: no tiene exactamente tres campos: {linea}");
        };
        assert!(
            carpeta.join(pedido).is_file(),
            "casos.txt:{n}: no existe {pedido}"
        );
        assert!(
            listadas.insert(solucion.to_owned()),
            "casos.txt:{n}: {solucion} está repetido"
        );
        casos.push(Caso {
            esperado: esperado.to_owned(),
            pedido: pedido.to_owned(),
            solucion: solucion.to_owned(),
        });
    }
    assert!(!casos.is_empty(), "casos.txt no tiene ningún caso");

    let archivos: BTreeSet<String> = fs::read_dir(carpeta)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".solucion.json"))
        .collect();
    let sin_listar: Vec<_> = archivos.difference(&listadas).collect();
    let sin_archivo: Vec<_> = listadas.difference(&archivos).collect();
    assert!(
        sin_listar.is_empty() && sin_archivo.is_empty(),
        "no están en casos.txt: {sin_listar:?}; no están en la carpeta: {sin_archivo:?}"
    );
    casos
}

#[test]
fn los_dos_validadores_dan_el_veredicto_esperado() {
    let judge = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let carpeta = judge.join("casos/a-mano");
    let casos = leer_casos(&carpeta);

    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let lista = tmp.join("casos-a-mano.lista");
    let lineas: String = casos
        .iter()
        .map(|c| {
            format!(
                "{}\t{}\n",
                carpeta.join(&c.pedido).display(),
                carpeta.join(&c.solucion).display()
            )
        })
        .collect();
    fs::write(&lista, lineas).unwrap();

    let mut diferencias = Vec::new();
    for validador in ["validator-a", "validator-b"] {
        let ejecutable = compilar(judge, validador);
        let salida = tmp.join(format!("casos-a-mano.{validador}.txt"));
        let veredictos = proceso::validar(&ejecutable, &lista, casos.len(), &salida).unwrap();
        for c in &casos {
            // Nombre del caso: el archivo de la solución sin `.json` (FORMATO.md §5.1).
            let nombre = c.solucion.strip_suffix(".json").unwrap();
            let (obtenido, motivo) = veredictos
                .get(nombre)
                .map_or(("ninguno", "sin veredicto"), |v| (&v.codigo, &v.motivo));
            if obtenido != c.esperado {
                diferencias.push(format!(
                    "{nombre} {validador}: esperado {}, obtenido {obtenido}, motivo: {motivo}",
                    c.esperado
                ));
            }
        }
    }
    assert!(
        diferencias.is_empty(),
        "{} diferencias:\n{}",
        diferencias.len(),
        diferencias.join("\n")
    );
}
