//! Prueba de extremo a extremo del ejecutor con el solver trivial y
//! validadores simulados (los reales los prueba `judge/fast.sh`).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ejecutor::juez::{self, Config, Modo, Seleccion};
use ejecutor::proceso::Limite;
use ejecutor::variante::Variante;
use serde_json::Value;

fn guion(ruta: &Path, texto: &str) {
    fs::write(ruta, texto).unwrap();
    fs::set_permissions(ruta, fs::Permissions::from_mode(0o755)).unwrap();
}

/// Validador simulado: VALID para cada caso, salvo los que contienen `$1`.
const VALIDADOR: &str = r#"#!/bin/bash
marca=${MARCA:-NINGUNA}
v=0; i=0
while IFS=$'\t' read -r p s; do
  [ -z "$p" ] && continue
  c=$(basename "$s" .json)
  if [[ "$c" == *"$marca"* ]]; then echo "ERROR $c R13 simulado"; i=$((i+1)); else echo "VALID $c"; v=$((v+1)); fi
done < "$2"
echo "RESUMEN validas=$v invalidas=$i"
[ $i -eq 0 ]
"#;

fn preparar(nombre: &str, marca_b: &str) -> (PathBuf, Config) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/tmp")
        .join(nombre);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("class")).unwrap();
    let mut manifiesto = String::new();
    for (archivo, texto) in [
        (
            "cl_01_020_01.ins2D",
            "2\n10 10\n1 5 5 1 1 0\n2 10 3 1 1 0\n",
        ),
        ("cl_02_040_03.ins2D", "1\n20 10\n1 4 9 1 1 0\n"),
    ] {
        fs::write(dir.join("class").join(archivo), texto).unwrap();
        manifiesto.push_str(&format!(
            "{}  CLASS/{archivo}\n",
            ejecutor::sha256::hex(texto.as_bytes())
        ));
    }
    fs::write(dir.join("m.sha256"), manifiesto).unwrap();
    guion(&dir.join("va.sh"), VALIDADOR);
    guion(
        &dir.join("vb.sh"),
        &VALIDADOR.replace("${MARCA:-NINGUNA}", marca_b),
    );
    let cfg = Config {
        modo: Modo::Regresion,
        solver: PathBuf::from(env!("CARGO_BIN_EXE_trivial")),
        validador_a: dir.join("va.sh"),
        validador_b: dir.join("vb.sh"),
        instancias: dir.join("class"),
        manifiesto: dir.join("m.sha256"),
        logs: dir.join("logs"),
        semilla: 1,
        limites: vec![Limite::Iteraciones(10)],
        variantes: Variante::TODAS.to_vec(),
        seleccion: Seleccion::Todas,
        control: None,
        salida: Some(dir.join("salida.json")),
    };
    (dir, cfg)
}

#[test]
fn solucion_trivial_de_extremo_a_extremo() {
    let (dir, cfg) = preparar("e2e", "NINGUNA");
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 0, "{inf:?}");
    assert!(inf.errores.is_empty());
    assert!(inf.resumen.len() <= juez::MAX_LINEAS_RESUMEN);
    assert!(
        inf.resumen
            .last()
            .unwrap()
            .starts_with("RESULTADO OK validas=8/8")
    );
    let s: Value = serde_json::from_slice(&fs::read(dir.join("salida.json")).unwrap()).unwrap();
    assert_eq!(s["modo"], "regresion");
    assert_eq!(s["limite"]["iteraciones"], 10);
    let rs = s["resultados"].as_array().unwrap();
    assert_eq!(rs.len(), 8);
    // Una pieza por plancha: 2 y 1 planchas; cotas de área 1 (55/100) y 1 (36/200).
    for r in rs {
        let esperado = if r["instancia"] == "cl_01_020_01" {
            2
        } else {
            1
        };
        assert_eq!(r["planchas"], esperado, "{r}");
        assert_eq!(r["cota_area"], 1);
        assert_eq!(r["codigo"], "VALID");
    }
    // Comparar consigo mismo: nada empeora.
    let c = ejecutor::comparar::comparar(&s, &s).unwrap();
    assert!(c.errores.is_empty());
    assert_eq!(c.iguales, 8);
}

#[test]
fn validadores_en_desacuerdo_es_fallo_del_juez() {
    let (_, cfg) = preparar("desacuerdo", "cl_02_040_03.g2-90");
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 2, "{inf:?}");
    assert_eq!(inf.errores.len(), 1);
    assert!(inf.errores[0].starts_with("ERROR JUEZ validadores en desacuerdo"));
}

#[test]
fn solucion_invalida_da_una_linea_error() {
    let (dir, mut cfg) = preparar("invalida", "NINGUNA");
    guion(
        &dir.join("malo.sh"),
        &format!(
            "#!/bin/bash\ncase \"$2\" in *cl_01*libre-fija*) exit 3;; esac\nexec {} \"$@\"\n",
            env!("CARGO_BIN_EXE_trivial")
        ),
    );
    cfg.solver = dir.join("malo.sh");
    cfg.modo = Modo::Rapido;
    cfg.limites = vec![Limite::Tiempo(1000)];
    cfg.salida = None;
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 1, "{inf:?}");
    assert_eq!(
        inf.errores,
        vec!["ERROR cl_01_020_01.libre-fija SOLVER código de salida 3".to_owned()]
    );
}

/// Código `HILOS`: un solver con varios hilos en paralelo es inválido; el
/// trivial, con uno solo, no.
///
/// Robusto frente a la carga de la máquina sin tocar la tolerancia de 50 ms.
/// La regla compara CPU con reloj, así que el test necesita un solver que de
/// verdad gaste más CPU que reloj aunque la máquina esté ocupada; con dos
/// hilos ocupados 500 ms no siempre pasaba (con 20 procesos ocupados en 10
/// núcleos, dos hilos gastan menos CPU que reloj, y no dar `HILOS` es lo
/// correcto). Por eso `dos_hilos` usa un hilo por núcleo (al menos dos) y no
/// se ocupa un tiempo fijo, sino hasta que su CPU supera al reloj en 500 ms
/// (`src/bin/dos_hilos.rs`). Si no lo consigue en 5 s, falla con un motivo
/// `SOLVER` que lo dice. El límite de 10 s deja sitio a esos 5 s.
///
/// El exceso cuenta desde que arrancan los hilos, pero el ejecutor mide el
/// reloj desde que lanza el proceso. En macOS, la primera ejecución de
/// `dos_hilos` en cada proceso de tests tarda de 100 a 400 ms más en
/// arrancar (medido), lo que se comía el exceso. Por eso se ejecuta una vez
/// antes, sin argumentos (termina enseguida).
#[test]
fn varios_hilos_da_hilos() {
    if std::thread::available_parallelism().map_or(1, usize::from) < 2 {
        eprintln!("se salta: la máquina tiene menos de 2 CPU");
        return;
    }
    let (_, mut cfg) = preparar("hilos", "NINGUNA");
    cfg.modo = Modo::Rapido;
    cfg.limites = vec![Limite::Tiempo(10_000)];
    cfg.variantes = vec![Variante::LibreFija];
    cfg.salida = None;
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 0, "trivial: {inf:?}");
    cfg.solver = PathBuf::from(env!("CARGO_BIN_EXE_dos_hilos"));
    let calentar = std::process::Command::new(&cfg.solver)
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(!calentar.success(), "sin argumentos tiene que fallar");
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 1, "{inf:?}");
    assert_eq!(inf.errores.len(), 2, "{inf:?}");
    for e in &inf.errores {
        assert!(e.contains(".libre-fija HILOS usa más de un hilo"), "{e}");
    }
}

/// Un solo proceso (NOTAS.md, «Contrato con el solver»): el trivial no deja
/// procesos vivos al terminar y es válido, sin un falso `HILOS`.
#[test]
fn trivial_no_deja_procesos_vivos() {
    let (_, mut cfg) = preparar("sin-vivos", "NINGUNA");
    cfg.modo = Modo::Rapido;
    cfg.limites = vec![Limite::Tiempo(1000)];
    cfg.salida = None;
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 0, "{inf:?}");
    assert!(inf.errores.is_empty(), "{inf:?}");
}

/// Código `HILOS` (NOTAS.md, «Contrato con el solver»): un solver que deja
/// un proceso vivo en su grupo al terminar es inválido, y el ejecutor mata
/// ese proceso.
#[test]
fn procesos_vivos_da_hilos() {
    let (dir, mut cfg) = preparar("vivos", "NINGUNA");
    let pids = dir.join("pids");
    guion(
        &dir.join("vivos.sh"),
        &format!(
            "#!/bin/bash\nsleep 5 &\necho $! >> {}\n{} \"$@\"\n",
            pids.display(),
            env!("CARGO_BIN_EXE_trivial")
        ),
    );
    cfg.solver = dir.join("vivos.sh");
    cfg.modo = Modo::Rapido;
    cfg.limites = vec![Limite::Tiempo(2000)];
    cfg.variantes = vec![Variante::LibreFija];
    cfg.salida = None;
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 1, "{inf:?}");
    assert_eq!(inf.errores.len(), 2, "{inf:?}");
    for e in &inf.errores {
        assert!(
            e.ends_with(".libre-fija HILOS deja procesos vivos al terminar"),
            "{e}"
        );
    }
    let pids = fs::read_to_string(&pids).unwrap();
    assert_eq!(pids.lines().count(), 2, "{pids}");
    for pid in pids.lines() {
        // El sleep matado puede tardar un poco en ser recogido (zombi).
        let vivo = || {
            std::process::Command::new("kill")
                .args(["-0", pid])
                .stderr(std::process::Stdio::null())
                .status()
                .unwrap()
                .success()
        };
        let inicio = std::time::Instant::now();
        while vivo() && inicio.elapsed() < std::time::Duration::from_secs(2) {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(!vivo(), "el proceso {pid} sigue vivo");
    }
}

fn comparar(nombre: &str, antes: &str, despues: &str) -> (i32, String) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/tmp")
        .join(nombre);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let json = |resultados: &str| {
        format!(
            r#"{{"formato":"{}","modo":"regresion","semilla":1,"limite":{{"iteraciones":10}},"conjunto":"todas","resultados":[{resultados}]}}"#,
            juez::FORMATO_RESULTADOS
        )
    };
    fs::write(dir.join("antes.json"), json(antes)).unwrap();
    fs::write(dir.join("despues.json"), json(despues)).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_ejecutor"))
        .arg("comparar")
        .arg(dir.join("antes.json"))
        .arg(dir.join("despues.json"))
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

const VALIDO: &str =
    r#"{"instancia":"cl_01_020_01","variante":"g2-90","codigo":"VALID","planchas":3,"cpu_ms":5}"#;
const INVALIDO: &str = r#"{"instancia":"cl_01_020_01","variante":"g2-90","codigo":"SOLVER","planchas":null,"cpu_ms":5}"#;

/// Regla de no regresión (SPEC.md §2.4, nivel 4): inválido antes y después
/// no es una regresión.
#[test]
fn comparar_invalido_a_invalido_da_0() {
    let (codigo, salida) = comparar("cmp-ii", INVALIDO, INVALIDO);
    assert_eq!(codigo, 0, "{salida}");
    assert!(salida.contains(" invalidas=1 regresiones=0"), "{salida}");
    assert!(!salida.contains("ERROR"), "{salida}");
}

#[test]
fn comparar_valido_a_invalido_da_1() {
    let (codigo, salida) = comparar("cmp-vi", VALIDO, INVALIDO);
    assert_eq!(codigo, 1, "{salida}");
    assert!(
        salida.contains("ERROR cl_01_020_01.g2-90 inválida después (SOLVER)"),
        "{salida}"
    );
}

#[test]
fn comparar_falta_da_1() {
    for (nombre, antes) in [("cmp-fv", VALIDO), ("cmp-fi", INVALIDO)] {
        let (codigo, salida) = comparar(nombre, antes, "");
        assert_eq!(codigo, 1, "{salida}");
        assert!(
            salida.contains("ERROR cl_01_020_01.g2-90 falta en el resultado de después"),
            "{salida}"
        );
    }
}
