//! Prueba de extremo a extremo del ejecutor con el solver trivial y
//! validadores simulados (los reales los prueba `judge/fast.sh`).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ejecutor::juez::{self, Config, Modo, Seleccion};
use ejecutor::proceso::Limite;
use ejecutor::variante::Variante;
use serde_json::Value;

/// Escribe un script de bash y lo ejecuta una vez con `calentar`, que termina
/// enseguida: en macOS, la primera ejecución de un script recién escrito puede
/// tardar más de 1 s con varios tests a la vez (medido), y superaría el límite
/// del modo rápido por un motivo ajeno al test.
fn guion(ruta: &Path, texto: &str) {
    let cuerpo = texto.strip_prefix("#!/bin/bash\n").unwrap();
    let texto = format!("#!/bin/bash\n[ \"$1\" = calentar ] && exit 0\n{cuerpo}");
    fs::write(ruta, texto).unwrap();
    fs::set_permissions(ruta, fs::Permissions::from_mode(0o755)).unwrap();
    // En Linux, si otro test lanza un proceso mientras el script está abierto
    // para escribir, ese hijo hereda el archivo hasta su `exec` y ejecutar el
    // script da ETXTBSY: se reintenta, como mucho 5 s.
    for _ in 0..500 {
        match std::process::Command::new(ruta).arg("calentar").status() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            r => {
                assert!(r.unwrap().success());
                return;
            }
        }
    }
    panic!("{} sigue ocupado", ruta.display());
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
        semillas: vec![1],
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
    let c = ejecutor::comparar::comparar(&s, &s, ejecutor::comparar::Opciones::default()).unwrap();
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

// --- No regresión con varias semillas (SPEC.md §2.5 y A4a) ---

fn leer(ruta: &Path) -> Value {
    serde_json::from_slice(&fs::read(ruta).unwrap()).unwrap()
}

/// Carpeta de logs de la única ejecución hecha con `cfg.logs` = `dir/logs`.
fn carpeta_log(dir: &Path) -> PathBuf {
    let mut v: Vec<_> = fs::read_dir(dir.join("logs"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(v.len(), 1, "{v:?}");
    v.pop().unwrap()
}

fn fila<'a>(s: &'a Value, instancia: &str, variante: &str) -> &'a Value {
    s["resultados"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["instancia"] == instancia && r["variante"] == variante)
        .unwrap()
}

/// Solver que ejecuta `antes` (bash, con `$caso`, `$sol` y `$sem`) y después
/// el trivial.
fn solver(dir: &Path, antes: &str) -> PathBuf {
    let ruta = dir.join("solver.sh");
    guion(
        &ruta,
        &format!(
            "#!/bin/bash\ncaso=$(basename \"$2\" .json); sol=$4; sem=$6; dir={}\necho \"$caso\" >> \"$dir/lanzados\"\n{antes}\nexec {} \"$@\"\n",
            dir.display(),
            env!("CARGO_BIN_EXE_trivial")
        ),
    );
    ruta
}

/// Cuántas veces se ha lanzado cada caso que contiene `caso`.
fn lanzados(dir: &Path, caso: &str) -> usize {
    fs::read_to_string(dir.join("lanzados"))
        .unwrap()
        .lines()
        .filter(|l| l.contains(caso))
        .count()
}

#[test]
fn tres_semillas_suman_por_par() {
    let (dir, mut cfg) = preparar("s3", "NINGUNA");
    cfg.semillas = vec![1, 2, 3];
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 0, "{inf:?}");
    let s = leer(&dir.join("salida.json"));
    assert_eq!(s["formato"], "retall-resultados/1");
    assert_eq!(s["semilla"], serde_json::json!([1, 2, 3]));
    let rs = s["resultados"].as_array().unwrap();
    assert_eq!(rs.len(), 8);
    for r in rs {
        let una = if r["instancia"] == "cl_01_020_01" {
            2
        } else {
            1
        };
        assert_eq!(r["planchas"], 3 * una, "{r}");
        assert_eq!(r["cota_area"], 1);
        assert_eq!(r["codigo"], "VALID");
        assert_eq!(r["motivo"], "");
        let ps = r["por_semilla"].as_array().unwrap();
        assert_eq!(ps.len(), 3);
        let mut cpu = 0;
        for (p, semilla) in ps.iter().zip(1..) {
            assert_eq!(p["semilla"], semilla);
            assert_eq!(p["codigo"], "VALID");
            assert_eq!(p["planchas"], una);
            cpu += p["cpu_ms"].as_u64().unwrap();
        }
        assert_eq!(r["cpu_ms"], cpu);
    }
    assert!(inf.resumen.len() <= juez::MAX_LINEAS_RESUMEN);
    assert!(inf.resumen[0].contains(" semilla=1,2,3 "), "{inf:?}");
    assert!(inf.resumen[0].contains(" casos=24"), "{inf:?}");
    assert!(
        inf.resumen.iter().any(|l| l.contains("primera semilla")),
        "{inf:?}"
    );
    assert_eq!(inf.resumen.last().unwrap(), "RESULTADO OK validas=24/24");
    // Logs: s<semilla>/it<N>/ con lo de siempre, salvo resultados.json.
    let log = carpeta_log(&dir);
    assert_eq!(leer(&log.join("resultados.json")), s);
    for k in 1..=3 {
        let sub = log.join(format!("s{k}/it10"));
        for f in [
            "soluciones/cl_01_020_01.g2-90.json",
            "solver/cl_01_020_01.g2-90.log",
            "lista.tsv",
            "progreso.tsv",
            "validador-a.txt",
            "validador-b.txt",
        ] {
            assert!(sub.join(f).is_file(), "falta {f} en s{k}");
        }
        assert!(!sub.join("resultados.json").exists());
    }
}

#[test]
fn falla_solo_una_semilla() {
    let (dir, mut cfg) = preparar("s2-falla", "NINGUNA");
    cfg.semillas = vec![1, 2, 3];
    cfg.solver = solver(
        &dir,
        "[[ $sem == 2 && $caso == cl_01_020_01.g2-90 ]] && exit 3",
    );
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 1, "{inf:?}");
    assert_eq!(
        inf.errores,
        ["ERROR cl_01_020_01.g2-90 SOLVER código de salida 3 [s2]"]
    );
    assert_eq!(
        inf.resumen.last().unwrap(),
        "RESULTADO INVALIDAS=1 validas=23/24"
    );
    let s = leer(&dir.join("salida.json"));
    let r = fila(&s, "cl_01_020_01", "g2-90");
    assert!(r["planchas"].is_null());
    assert_eq!(r["codigo"], "SOLVER");
    assert_eq!(r["motivo"], "código de salida 3");
    assert_eq!(r["por_semilla"][0]["planchas"], 2);
    assert!(r["por_semilla"][1]["planchas"].is_null());
    assert_eq!(r["por_semilla"][1]["codigo"], "SOLVER");
    assert_eq!(r["por_semilla"][2]["planchas"], 2);
    assert_eq!(fila(&s, "cl_01_020_01", "g2-fija")["planchas"], 6);
}

/// Una semilla con código `JUEZ` marca la fila aunque otra anterior falle
/// por el solver, y su línea lleva la semilla.
#[test]
fn juez_en_una_semilla_marca_la_fila() {
    let (dir, mut cfg) = preparar("s2-juez", "NINGUNA");
    cfg.semillas = vec![1, 2];
    cfg.solver = solver(
        &dir,
        "[[ $sem == 1 && $caso == cl_01_020_01.g2-90 ]] && exit 3",
    );
    guion(
        &dir.join("vb.sh"),
        &VALIDADOR.replace(
            r#"[[ "$c" == *"$marca"* ]]"#,
            r#"[[ "$s" == */s2/*cl_01_020_01.g2-90* ]]"#,
        ),
    );
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 2, "{inf:?}");
    assert_eq!(inf.errores.len(), 2, "{inf:?}");
    assert!(inf.errores[0].starts_with("ERROR JUEZ validadores en desacuerdo"));
    assert!(inf.errores[0].ends_with(" [s2]"), "{inf:?}");
    assert!(inf.errores[1].ends_with(" [s1]"), "{inf:?}");
    let s = leer(&dir.join("salida.json"));
    let r = fila(&s, "cl_01_020_01", "g2-90");
    assert_eq!(r["codigo"], "JUEZ");
    assert_eq!(r["motivo"], "A=VALID B=R13");
    assert!(r["planchas"].is_null());
}

/// Un fallo que impide seguir (aquí, un validador que se rompe) también dice
/// en qué semilla ocurre.
#[test]
fn fallo_del_juez_dice_la_semilla() {
    let (dir, mut cfg) = preparar("s2-roto", "NINGUNA");
    cfg.semillas = vec![1, 2];
    guion(
        &dir.join("vb.sh"),
        &VALIDADOR.replace("v=0; i=0", "[[ $2 == */s2/* ]] && exit 9; v=0; i=0"),
    );
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 2, "{inf:?}");
    assert_eq!(inf.errores.len(), 1, "{inf:?}");
    assert!(inf.errores[0].ends_with(" [s2]"), "{inf:?}");
}

/// Las cotas se comprueban en todas las semillas; las métricas son las de la
/// primera.
#[test]
fn cotas_en_todas_y_metricas_de_la_primera() {
    let (dir, mut cfg) = preparar("s3-cota", "NINGUNA");
    cfg.semillas = vec![7, 2, 3];
    cfg.variantes = vec![Variante::LibreFija];
    cfg.solver = solver(
        &dir,
        r#"[[ $caso == cl_01* && $sem == 2 ]] && { echo '{"planchas":[1,2,3,4]}' > "$sol"; exit 0; }
[[ $caso == cl_01* && $sem == 3 ]] && { echo '{"planchas":[]}' > "$sol"; exit 0; }"#,
    );
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 2, "{inf:?}");
    assert_eq!(
        inf.errores,
        [
            "ERROR JUEZ cl_01_020_01.libre-fija usa 0 planchas, menos que su cota de área 1 [it10] [s3]"
        ]
    );
    let s = leer(&dir.join("salida.json"));
    assert_eq!(fila(&s, "cl_01_020_01", "libre-fija")["planchas"], 6);
    // 2 + 1 planchas con la semilla 7, la primera.
    assert_eq!(s["metricas"][0]["total"]["gap_area"]["planchas"], 3);
    assert!(
        inf.resumen
            .iter()
            .any(|l| l.contains("primera semilla (7)")),
        "{inf:?}"
    );
}

/// Ejecuta `ejecutor <orden>` con las instancias y validadores de `preparar`.
fn ejecutor(dir: &Path, orden: &str, extra: &[&str]) -> (i32, String, String) {
    let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_ejecutor"));
    c.arg(orden);
    for (o, f) in [
        ("--validador-a", "va.sh"),
        ("--validador-b", "vb.sh"),
        ("--instancias", "class"),
        ("--manifiesto", "m.sha256"),
        ("--logs", "logs"),
    ] {
        c.arg(o).arg(dir.join(f));
    }
    let o = c
        .args(["--solver", env!("CARGO_BIN_EXE_trivial")])
        .args(extra)
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

#[test]
fn regresion_por_defecto() {
    let (dir, _) = preparar("defecto", "NINGUNA");
    let salida = dir.join("salida.json");
    let (c, o, e) = ejecutor(&dir, "regresion", &["--salida", salida.to_str().unwrap()]);
    assert_eq!(c, 0, "{o}{e}");
    let s = leer(&salida);
    assert_eq!(s["limite"]["iteraciones"], 2000);
    assert_eq!(s["semilla"], serde_json::json!([1, 2, 3]));
}

#[test]
fn opcion_semillas() {
    let (dir, _) = preparar("semillas", "NINGUNA");
    let salida = dir.join("salida.json");
    let salida_txt = salida.to_str().unwrap();
    for mala in ["1,1", "", "1,,2", "1,x", "-1"] {
        let (c, o, e) = ejecutor(
            &dir,
            "regresion",
            &["--salida", salida_txt, "--semillas", mala],
        );
        assert_eq!(c, 2, "{mala:?}: {o}{e}");
        assert!(e.contains("ejecutor: --semillas"), "{mala:?}: {e}");
        assert!(!salida.exists());
    }
    let (c, o, e) = ejecutor(
        &dir,
        "regresion",
        &["--salida", salida_txt, "--semillas", "9,4"],
    );
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(leer(&salida)["semilla"], serde_json::json!([9, 4]));
    for modo in ["rapido", "oficial"] {
        let (c, _, e) = ejecutor(&dir, modo, &["--semillas", "1,2"]);
        assert_eq!(c, 2);
        assert!(e.contains("argumento desconocido"), "{e}");
    }
}

// --- Repetición de casos lentos, solo en el modo rápido (SPEC.md §2.5) ---

const LENTO: &str = "cl_01_020_01.libre-fija";

fn rapido(nombre: &str, antes: &str) -> (PathBuf, juez::Informe) {
    let (dir, mut cfg) = preparar(nombre, "NINGUNA");
    cfg.modo = Modo::Rapido;
    cfg.limites = vec![Limite::Tiempo(1000)];
    cfg.salida = None;
    cfg.solver = solver(&dir, antes);
    let inf = juez::ejecutar(&cfg);
    (dir, inf)
}

#[test]
fn rapido_repite_el_caso_lento() {
    let (dir, inf) = rapido(
        "rep-una",
        &format!(
            "[[ $caso == {LENTO} && ! -e $dir/ya ]] && {{ touch $dir/ya; echo primera; sleep 20; }}"
        ),
    );
    assert_eq!(inf.codigo, 0, "{inf:?}");
    assert!(inf.errores.is_empty(), "{inf:?}");
    assert_eq!(inf.avisos.len(), 1, "{inf:?}");
    let aviso = &inf.avisos[0];
    let resto = aviso
        .strip_prefix(&format!("AVISO {LENTO} repetido: "))
        .unwrap();
    let (x, y) = resto
        .strip_suffix(" ms la segunda")
        .unwrap()
        .split_once(" ms la primera vez, ")
        .unwrap();
    assert!(x.parse::<u64>().unwrap() >= 1200, "{aviso}");
    assert_eq!(lanzados(&dir, LENTO), 2);
    assert_eq!(lanzados(&dir, ""), 9);
    let log = carpeta_log(&dir);
    let s = leer(&log.join("1s/resultados.json"));
    assert_eq!(s["semilla"], 1);
    for r in s["resultados"].as_array().unwrap() {
        if r["instancia"] == "cl_01_020_01" && r["variante"] == "libre-fija" {
            assert_eq!(r["repetido"], true);
            assert_eq!(r["reloj_ms"], y.parse::<u64>().unwrap());
            assert!(r["cpu_ms"].is_u64());
            assert_eq!(r["codigo"], "VALID");
        } else {
            assert!(r.get("repetido").is_none(), "{r}");
        }
    }
    assert!(
        fs::read_to_string(log.join("informe.txt"))
            .unwrap()
            .lines()
            .any(|l| l == aviso)
    );
    let progreso = fs::read_to_string(log.join("1s/progreso.tsv")).unwrap();
    assert_eq!(progreso.lines().count(), 8, "{progreso}");
    assert!(
        progreso.contains(&format!("{LENTO}\tok\t{y} ms")),
        "{progreso}"
    );
    // El log del solver es el del segundo intento.
    let registro = fs::read_to_string(log.join(format!("1s/solver/{LENTO}.log"))).unwrap();
    assert!(!registro.contains("primera"), "{registro}");
}

#[test]
fn rapido_se_pasa_siempre() {
    let (dir, inf) = rapido(
        "rep-siempre",
        &format!("[[ $caso == {LENTO} ]] && sleep 20"),
    );
    assert_eq!(inf.codigo, 1, "{inf:?}");
    assert_eq!(inf.errores.len(), 1, "{inf:?}");
    assert!(inf.errores[0].starts_with(&format!(
        "ERROR {LENTO} SOLVER supera el límite más el margen ("
    )));
    assert!(
        inf.errores[0].ends_with(" ms), también al repetirlo"),
        "{inf:?}"
    );
    assert_eq!(inf.avisos.len(), 1, "{inf:?}");
    assert_eq!(lanzados(&dir, LENTO), 2);
}

#[test]
fn rapido_no_repite_si_se_pasan_mas_del_maximo() {
    let (dir, inf) = rapido("rep-dos", "[[ $caso == *.libre-fija ]] && sleep 20");
    assert_eq!(inf.codigo, 1, "{inf:?}");
    assert_eq!(inf.errores.len(), 2, "{inf:?}");
    for e in &inf.errores {
        assert!(e.contains("supera el límite más el margen"), "{e}");
        assert!(!e.contains("repetirlo"), "{e}");
    }
    assert!(inf.avisos.is_empty());
    assert_eq!(lanzados(&dir, ""), 8);
}

/// Un solo fallo por ejecución: con dos, el máximo ya impediría repetirlos.
#[test]
fn rapido_no_repite_otros_fallos() {
    for (nombre, fallo, texto) in [
        ("rep-codigo", "exit 3", " SOLVER código de salida 3"),
        (
            "rep-hilos",
            "{ sleep 20 & exit 0; }",
            " HILOS deja procesos vivos al terminar",
        ),
        ("rep-nada", "exit 0", " SOLVER no escribe la solución"),
    ] {
        let (dir, inf) = rapido(nombre, &format!("[[ $caso == {LENTO} ]] && {fallo}"));
        assert_eq!(inf.codigo, 1, "{inf:?}");
        assert_eq!(inf.errores, [format!("ERROR {LENTO}{texto}")]);
        assert!(inf.avisos.is_empty());
        assert_eq!(lanzados(&dir, ""), 8);
    }
}

/// Una solución que los validadores rechazan tampoco se repite.
#[test]
fn rapido_no_repite_una_solucion_invalida() {
    let (dir, mut cfg) = preparar("rep-invalida", LENTO);
    guion(
        &dir.join("va.sh"),
        &VALIDADOR.replace("${MARCA:-NINGUNA}", LENTO),
    );
    cfg.modo = Modo::Rapido;
    cfg.limites = vec![Limite::Tiempo(1000)];
    cfg.salida = None;
    cfg.solver = solver(&dir, "");
    let inf = juez::ejecutar(&cfg);
    assert_eq!(inf.codigo, 1, "{inf:?}");
    assert_eq!(inf.errores, [format!("ERROR {LENTO} R13 simulado")]);
    assert!(inf.avisos.is_empty());
    assert_eq!(lanzados(&dir, ""), 8);
}

/// La solución del primer intento se borra: si el segundo no escribe nada,
/// no cuenta la del primero.
#[test]
fn rapido_borra_la_solucion_del_primer_intento() {
    let (dir, inf) = rapido(
        "rep-borra",
        &format!(
            "if [[ $caso == {LENTO} ]]; then [[ -e $dir/ya ]] && exit 0; touch $dir/ya; echo '{{\"planchas\":[1,2]}}' > \"$sol\"; sleep 20; fi"
        ),
    );
    assert_eq!(inf.codigo, 1, "{inf:?}");
    assert_eq!(
        inf.errores,
        [format!("ERROR {LENTO} SOLVER no escribe la solución")]
    );
    assert_eq!(inf.avisos.len(), 1);
    assert_eq!(lanzados(&dir, LENTO), 2);
}

/// Los otros modos no repiten. En la no regresión se usa aquí un límite de
/// tiempo para no esperar los 300 s de la salvaguarda: lo que decide es el
/// modo.
#[test]
fn oficial_y_regresion_no_repiten() {
    for modo in [Modo::Oficial, Modo::Regresion] {
        let (dir, mut cfg) = preparar(&format!("norep-{}", modo.nombre()), "NINGUNA");
        cfg.modo = modo;
        cfg.limites = vec![Limite::Tiempo(1000)];
        cfg.salida = None;
        cfg.solver = solver(&dir, &format!("[[ $caso == {LENTO} ]] && sleep 20"));
        let inf = juez::ejecutar(&cfg);
        assert_eq!(inf.codigo, 1, "{inf:?}");
        assert_eq!(inf.errores.len(), 1, "{inf:?}");
        assert!(inf.errores[0].contains("supera el límite más el margen"));
        assert!(!inf.errores[0].contains("repetirlo"));
        assert!(inf.avisos.is_empty());
        assert_eq!(lanzados(&dir, ""), 8);
    }
}

// --- compare.sh (SPEC.md §2.4, nivel 4, y A4a) ---

/// Una salida de `regression.sh` con estas filas (instancia, variante,
/// planchas, `cpu_ms`).
fn doc(filas: &[(&str, &str, Option<u64>, Option<u64>)]) -> Value {
    let filas: Vec<Value> = filas
        .iter()
        .map(|(i, v, p, c)| {
            serde_json::json!({
                "instancia": i, "variante": v, "planchas": p, "cpu_ms": c,
                "codigo": if p.is_some() { "VALID" } else { "SOLVER" },
            })
        })
        .collect();
    serde_json::json!({
        "formato": juez::FORMATO_RESULTADOS, "modo": "regresion", "semilla": [1, 2, 3],
        "limite": {"iteraciones": 2000}, "conjunto": "todas", "resultados": filas,
    })
}

fn comparar_docs(nombre: &str, opciones: &[&str], a: &Value, d: &Value) -> (i32, String) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/tmp")
        .join(nombre);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.json"), a.to_string()).unwrap();
    fs::write(dir.join("d.json"), d.to_string()).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_ejecutor"))
        .arg("comparar")
        .args(opciones)
        .arg(dir.join("a.json"))
        .arg(dir.join("d.json"))
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

#[test]
fn comparar_un_par_peor_y_otro_mejor_da_0() {
    let a = doc(&[
        ("i1", "g2-90", Some(10), Some(5)),
        ("i2", "g2-90", Some(10), Some(6)),
    ]);
    let d = doc(&[
        ("i1", "g2-90", Some(11), Some(7)),
        ("i2", "g2-90", Some(9), Some(8)),
    ]);
    let (c, s) = comparar_docs("cmp-mm", &[], &a, &d);
    assert_eq!(c, 0, "{s}");
    assert_eq!(
        s,
        "COMPARAR pares=2 mejoran=1 empeoran=1 iguales=0 invalidas=0 regresiones=0\n\
         CPU antes=11 ms despues=15 ms\n\
         SUMA g2-90 antes=20 despues=20 dif=+0 cpu_antes=11 ms cpu_despues=15 ms mejora=no\n\
         RESULTADO OK\n"
    );
}

#[test]
fn comparar_variante_que_empeora_da_1() {
    let a = doc(&[
        ("i1", "libre-fija", Some(100), Some(1)),
        ("i1", "g2-90", Some(100), Some(1)),
    ]);
    let d = doc(&[
        ("i1", "libre-fija", Some(101), Some(1)),
        ("i1", "g2-90", Some(70), Some(1)),
    ]);
    let (c, s) = comparar_docs("cmp-v", &[], &a, &d);
    assert_eq!(c, 1, "{s}");
    assert_eq!(
        s,
        "ERROR libre-fija empeora: 100 -> 101 planchas en total\n\
         COMPARAR pares=2 mejoran=1 empeoran=1 iguales=0 invalidas=0 regresiones=1\n\
         CPU antes=2 ms despues=2 ms\n\
         SUMA libre-fija antes=100 despues=101 dif=+1 cpu_antes=1 ms cpu_despues=1 ms mejora=no\n\
         SUMA g2-90 antes=100 despues=70 dif=-30 cpu_antes=1 ms cpu_despues=1 ms mejora=si\n\
         RESULTADO REGRESION\n"
    );
}

#[test]
fn comparar_umbral_de_mejora() {
    let a = doc(&[("i1", "g2-90", Some(100), Some(1))]);
    for (despues, dif, mejora) in [
        (78, " dif=-22 ", " mejora=si\n"),
        (79, " dif=-21 ", " mejora=no\n"),
    ] {
        let d = doc(&[("i1", "g2-90", Some(despues), Some(1))]);
        let (c, s) = comparar_docs(&format!("cmp-m{despues}"), &[], &a, &d);
        assert_eq!(c, 0, "{s}");
        assert!(s.contains(dif) && s.contains(mejora), "{s}");
    }
}

#[test]
fn comparar_muestra_sin_mejora_ni_tope() {
    let mut a = doc(&[("i1", "g2-90", Some(100), Some(1))]);
    let mut d = doc(&[("i1", "g2-90", Some(50), Some(500_000))]);
    a["conjunto"] = "muestra 0".into();
    d["conjunto"] = "muestra 0".into();
    let (c, s) = comparar_docs("cmp-muestra", &[], &a, &d);
    assert_eq!(c, 0, "{s}");
    assert!(!s.contains("mejora="), "{s}");
    assert!(!s.contains("ERROR"), "{s}");
    assert!(
        s.contains(
            "SUMA g2-90 antes=100 despues=50 dif=-50 cpu_antes=1 ms cpu_despues=500000 ms\n"
        ),
        "{s}"
    );
}

#[test]
fn comparar_tope_de_cpu() {
    // «Antes» pasa del tope y no se comprueba; los nulos no suman.
    let a = doc(&[
        ("i1", "g2-90", Some(9), Some(900_000)),
        ("i2", "g2-90", Some(9), None),
    ]);
    let con = |ms| {
        doc(&[
            ("i1", "g2-90", Some(9), Some(ms)),
            ("i2", "g2-90", Some(9), None),
        ])
    };
    let (c, s) = comparar_docs("cmp-t0", &[], &a, &con(120_000));
    assert_eq!(c, 0, "{s}");
    assert!(s.ends_with("RESULTADO OK\n"), "{s}");
    let (c, s) = comparar_docs("cmp-t1", &[], &a, &con(120_001));
    assert_eq!(c, 1, "{s}");
    assert!(
        s.starts_with(
            "ERROR CPU g2-90: 120001 ms de CPU, más que el tope de 120000 ms (SPEC.md A4a)\nCOMPARAR "
        ),
        "{s}"
    );
    assert!(s.contains(" regresiones=0\n"), "{s}");
    assert!(s.ends_with("RESULTADO TOPE DE CPU\n"), "{s}");
    let (c, s) = comparar_docs("cmp-t2", &["--sin-tope-cpu"], &a, &con(120_001));
    assert_eq!(c, 0, "{s}");
    assert!(!s.contains("ERROR"), "{s}");
}

/// El tope es por variante y suma todas las filas de después, también las de
/// pares inválidos o nuevos.
#[test]
fn comparar_tope_por_variante() {
    let a = doc(&[("i1", "g2-90", Some(9), Some(1))]);
    let d = doc(&[
        ("i1", "g2-90", Some(9), Some(120_000)),
        ("i1", "g2-fija", Some(9), Some(120_000)),
    ]);
    let (c, s) = comparar_docs("cmp-t3", &[], &a, &d);
    assert_eq!(c, 0, "{s}");
    let d = doc(&[
        ("i1", "g2-90", Some(9), Some(120_000)),
        ("i2", "g2-90", None, Some(1)),
    ]);
    let (c, s) = comparar_docs("cmp-t4", &[], &a, &d);
    assert_eq!(c, 1, "{s}");
    assert!(s.contains("ERROR CPU g2-90: 120001 ms"), "{s}");
    assert!(s.contains("CPU antes=1 ms despues=120000 ms\n"), "{s}");
}

#[test]
fn comparar_regresion_y_tope() {
    let a = doc(&[
        ("i1", "g2-90", Some(9), Some(1)),
        ("i2", "g2-90", Some(9), Some(1)),
    ]);
    // i2 pasa a inválido: no entra en las sumas de planchas.
    let d = doc(&[
        ("i1", "g2-90", Some(10), Some(120_001)),
        ("i2", "g2-90", None, None),
    ]);
    let (c, s) = comparar_docs("cmp-rt", &[], &a, &d);
    assert_eq!(c, 1, "{s}");
    assert!(
        s.starts_with(
            "ERROR i2.g2-90 inválida después (SOLVER)\n\
             ERROR g2-90 empeora: 9 -> 10 planchas en total\n\
             ERROR CPU g2-90: 120001 ms de CPU, más que el tope de 120000 ms (SPEC.md A4a)\n\
             COMPARAR pares=2 mejoran=0 empeoran=1 iguales=0 invalidas=0 regresiones=2\n"
        ),
        "{s}"
    );
    assert!(s.ends_with("RESULTADO REGRESION\n"), "{s}");
}

#[test]
fn comparar_a_igual_cpu() {
    let a = doc(&[("i1", "g2-90", Some(9), Some(1))]);
    let mut d = a.clone();
    d["limite"]["iteraciones"] = 5000.into();
    let (c, s) = comparar_docs("cmp-l0", &[], &a, &d);
    assert_eq!(c, 2, "{s}");
    assert!(
        s.starts_with("ERROR JUEZ no comparables: limite distinto"),
        "{s}"
    );
    let (c, s) = comparar_docs("cmp-l1", &["--a-igual-cpu"], &a, &d);
    assert_eq!(c, 0, "{s}");
    assert!(s.ends_with("RESULTADO OK\n"), "{s}");
    for (campo, valor) in [
        ("semilla", serde_json::json!([1, 2, 4])),
        ("conjunto", "muestra 0".into()),
    ] {
        let mut d = a.clone();
        d[campo] = valor;
        let (c, s) = comparar_docs(&format!("cmp-l-{campo}"), &["--a-igual-cpu"], &a, &d);
        assert_eq!(c, 2, "{s}");
        assert!(
            s.contains(&format!("no comparables: {campo} distinto")),
            "{s}"
        );
    }
}

#[test]
fn comparar_opciones() {
    let a = doc(&[("i1", "g2-90", Some(9), Some(1))]);
    let (c, s) = comparar_docs("cmp-o1", &["--sin-tope-cpu", "--a-igual-cpu"], &a, &a);
    assert_eq!(c, 0, "{s}");
    let (c, s) = comparar_docs("cmp-o2", &["--otra"], &a, &a);
    assert_eq!((c, s.as_str()), (2, ""));
}
