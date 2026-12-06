//! Una ejecución del juez en cualquiera de sus modos (SPEC.md §2.5): lanza
//! el solver, valida con los dos validadores, calcula las métricas y escribe
//! el resumen, las líneas `ERROR` y el detalle en `judge/logs/`.

use std::fmt::Write as _;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::conjunto::{self, Instancia};
use crate::metricas::{self, Metricas, MetricasVariante, Resultado};
use crate::proceso::{self, Estado, Limite, Veredicto};
use crate::variante::Variante;

/// Valor del campo `formato` de `resultados.json` y de la salida de
/// `regression.sh`.
pub const FORMATO_RESULTADOS: &str = "retall-resultados/1";

/// Semilla fija de los modos rápido y de no regresión.
pub const SEMILLA_FIJA: u64 = 1;

/// Límite por instancia del modo rápido (SPEC.md §2.5).
pub const LIMITE_RAPIDO_MS: u64 = 1000;

/// Límites del juez oficial: 10 s, y también se informa a 1 s (SPEC.md §2.5).
pub const LIMITES_OFICIAL_MS: [u64; 2] = [10_000, 1000];

/// Presupuesto de iteraciones por defecto de la no regresión.
///
/// PROVISIONAL: la cuestión A4a de SPEC.md sigue abierta. Cambiarlo hace
/// incomparables los resultados anteriores (`compare.sh` lo detecta).
pub const PRESUPUESTO_ITERACIONES: u64 = 1000;

/// Máximo de líneas del resumen (sin contar las líneas `ERROR`).
pub const MAX_LINEAS_RESUMEN: usize = 15;

/// Modo de ejecución.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    /// Juez oficial.
    Oficial,
    /// Juez rápido (`--fast`).
    Rapido,
    /// No regresión.
    Regresion,
}

impl Modo {
    /// Nombre en los informes.
    #[must_use]
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Oficial => "oficial",
            Self::Rapido => "rapido",
            Self::Regresion => "regresion",
        }
    }
}

/// Qué instancias de CLASS se ejecutan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seleccion {
    /// Las 500, en cada variante.
    Todas,
    /// La unión de las muestras `--fast` de estos agentes.
    Muestra(Vec<u64>),
}

impl Seleccion {
    fn texto(&self) -> String {
        match self {
            Self::Todas => "todas".into(),
            Self::Muestra(a) => format!(
                "muestra {}",
                a.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
            ),
        }
    }
}

/// Configuración de una ejecución.
#[derive(Debug, Clone)]
pub struct Config {
    /// Modo.
    pub modo: Modo,
    /// Ejecutable del solver.
    pub solver: PathBuf,
    /// Ejecutable del validador A.
    pub validador_a: PathBuf,
    /// Ejecutable del validador B.
    pub validador_b: PathBuf,
    /// Carpeta de las instancias CLASS.
    pub instancias: PathBuf,
    /// Manifiesto de checksums (`judge/datos/CLASS.sha256`).
    pub manifiesto: PathBuf,
    /// Carpeta de logs (`judge/logs`).
    pub logs: PathBuf,
    /// Semilla que recibe el solver.
    pub semilla: u64,
    /// Límites (en el oficial, 10 s y 1 s).
    pub limites: Vec<Limite>,
    /// Variantes.
    pub variantes: Vec<Variante>,
    /// Instancias de CLASS.
    pub seleccion: Seleccion,
    /// Conjunto de control: semilla secreta e instancias por grupo.
    pub control: Option<(u64, u8)>,
    /// Copia de `resultados.json` del primer límite (modo de no regresión).
    pub salida: Option<PathBuf>,
}

/// Lo que escribe el ejecutor por la salida estándar y su código de salida.
#[derive(Debug, Clone, Default)]
pub struct Informe {
    /// Una línea `ERROR ...` por fallo.
    pub errores: Vec<String>,
    /// Resumen (como máximo [`MAX_LINEAS_RESUMEN`] líneas).
    pub resumen: Vec<String>,
    /// 0: todo válido; 1: alguna solución inválida; 2: fallo del juez.
    pub codigo: u8,
}

impl Informe {
    fn fallo(modo: Modo, e: &str) -> Self {
        Self {
            errores: vec![format!("ERROR JUEZ {}", una_linea(e))],
            resumen: vec![format!(
                "JUEZ {} RESULTADO FALLO DEL JUEZ: no se pudo ejecutar",
                modo.nombre()
            )],
            codigo: 2,
        }
    }
}

fn una_linea(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
}

/// Semilla aleatoria del juez oficial (SPEC.md §2.4): de `/dev/urandom` y,
/// si no se puede leer, del reloj y el número de proceso.
#[must_use]
pub fn semilla_aleatoria() -> u64 {
    let mut b = [0u8; 8];
    if fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .is_ok()
    {
        return u64::from_le_bytes(b);
    }
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    // SplitMix64 sobre reloj ⊕ pid.
    let mut z = (t as u64) ^ u64::from(std::process::id()).rotate_left(32);
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn salida_orden(programa: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(programa).args(args).output().ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).trim().to_owned())
}

/// Commit evaluado (`-sucio` si hay cambios sin confirmar).
fn commit() -> String {
    match salida_orden("git", &["rev-parse", "HEAD"]) {
        Some(h) => {
            let sucio = salida_orden("git", &["status", "--porcelain", "--untracked-files=no"])
                .is_some_and(|s| !s.is_empty());
            if sucio { format!("{h}-sucio") } else { h }
        }
        None => "desconocido".into(),
    }
}

/// Datos de la máquina para el informe (SPEC.md §4.4).
fn maquina() -> String {
    let mut s = String::new();
    for (p, a) in [
        ("uname", &["-a"][..]),
        ("sw_vers", &["-productVersion"][..]),
        (
            "sysctl",
            &[
                "-n",
                "hw.model",
                "machdep.cpu.brand_string",
                "hw.ncpu",
                "hw.memsize",
            ][..],
        ),
        ("rustc", &["-V"][..]),
    ] {
        if let Some(o) = salida_orden(p, a) {
            let _ = writeln!(s, "{p}: {}", o.replace('\n', " | "));
        }
    }
    s
}

/// Hash corto (12 caracteres) conservando el sufijo `-sucio`.
fn corto(commit: &str) -> String {
    match commit.split_once('-') {
        Some((h, resto)) => format!("{}-{resto}", h.get(..12).unwrap_or(h)),
        None => commit.get(..12).unwrap_or(commit).to_owned(),
    }
}

fn linea(etiqueta: &str, m: &Metricas, v: Variante) -> String {
    let mut s = format!(
        "{etiqueta} validas={}/{} gap_area={} ({} inst)",
        m.validas,
        m.instancias,
        m.area.gap(),
        m.area.elementos
    );
    if m.grupos_completos == 0 {
        return s;
    }
    let _ = write!(s, " grupos={}", m.grupos_completos);
    if v.referencia().is_some() {
        if m.secundaria_optimo.total > 0 {
            let _ = write!(
                s,
                " | optimo: gap={} ({} g) <=U {}",
                m.optimo.gap(),
                m.optimo.elementos,
                m.secundaria_optimo.texto()
            );
        }
        if m.secundaria_mejor.total > 0 {
            let _ = write!(
                s,
                " | mejor conocida: gap={} ({} g) <=U {}",
                m.mejor_conocida.gap(),
                m.mejor_conocida.elementos,
                m.secundaria_mejor.texto()
            );
        }
        if m.frente_l.elementos > 0 {
            let _ = write!(
                s,
                " | gap_L={} ({} g)",
                m.frente_l.gap(),
                m.frente_l.elementos
            );
        }
    }
    if v.libre_misma_rotacion().is_some() {
        let _ = write!(s, " | relajada:");
        if m.relajada_l.elementos > 0 {
            let _ = write!(
                s,
                " L={} ({} g)",
                m.relajada_l.gap(),
                m.relajada_l.elementos
            );
        }
        if m.relajada_area.elementos > 0 {
            let _ = write!(
                s,
                " area={} ({} g)",
                m.relajada_area.gap(),
                m.relajada_area.elementos
            );
        }
    }
    s
}

fn resultado_json(r: &Resultado) -> Value {
    json!({
        "instancia": r.instancia,
        "variante": r.variante.nombre(),
        "codigo": r.codigo,
        "motivo": r.motivo,
        "planchas": r.planchas,
        "cota_area": r.cota_area,
        "cpu_ms": r.cpu_ms,
        "reloj_ms": r.reloj_ms,
    })
}

fn limite_json(l: Limite) -> Value {
    match l {
        Limite::Tiempo(ms) => json!({ "ms": ms }),
        Limite::Iteraciones(n) => json!({ "iteraciones": n }),
    }
}

/// Resultado de ejecutar todas las tareas con un límite.
struct Ronda {
    limite: Limite,
    resultados: Vec<Resultado>,
    metricas: Vec<MetricasVariante>,
}

fn escribir(ruta: &Path, texto: &str) -> Result<(), String> {
    fs::write(ruta, texto).map_err(|e| format!("no se puede escribir {}: {e}", ruta.display()))
}

fn crear(ruta: &Path) -> Result<(), String> {
    fs::create_dir_all(ruta).map_err(|e| format!("no se puede crear {}: {e}", ruta.display()))
}

/// Lo común a todas las rondas de una ejecución.
struct Contexto<'a> {
    cfg: &'a Config,
    instancias: &'a [Instancia],
    tareas: &'a [(usize, Variante)],
    pedidos: &'a Path,
    refs: &'a [datos::referencias::ReferenciaGrupo],
}

fn ronda(
    cx: &Contexto<'_>,
    dir: &Path,
    limite: Limite,
    errores_juez: &mut Vec<String>,
) -> Result<Ronda, String> {
    let (cfg, instancias, tareas, pedidos, refs) =
        (cx.cfg, cx.instancias, cx.tareas, cx.pedidos, cx.refs);
    let soluciones = dir.join("soluciones");
    let registros = dir.join("solver");
    crear(&soluciones)?;
    crear(&registros)?;
    let mut progreso = String::new();
    let mut resultados = Vec::with_capacity(tareas.len());
    let mut lista = String::new();
    let mut en_lista = Vec::new();
    for (k, &(pos, v)) in tareas.iter().enumerate() {
        let ins = instancias.get(pos).ok_or("tarea fuera de rango")?;
        let caso = conjunto::caso(&ins.nombre, v);
        let pedido = pedidos.join(format!("{caso}.json"));
        let solucion = soluciones.join(format!("{caso}.json"));
        let e = proceso::lanzar_solver(
            &cfg.solver,
            &pedido,
            &solucion,
            cfg.semilla,
            limite,
            &registros.join(format!("{caso}.log")),
        )?;
        let (codigo, motivo) = match &e.estado {
            _ if let Some(m) = e.hilos() => ("HILOS".into(), m),
            Estado::Ok if solucion.is_file() => (String::new(), String::new()),
            Estado::Ok => ("SOLVER".into(), "no escribe la solución".into()),
            Estado::Fallo(m) | Estado::NoArranca(m) => ("SOLVER".into(), m.clone()),
            Estado::Excedido => (
                "SOLVER".into(),
                format!("supera el límite más el margen ({} ms)", e.reloj_ms),
            ),
        };
        let _ = writeln!(
            progreso,
            "{k}\t{caso}\t{}\t{} ms\tcpu {:?} ms",
            if codigo.is_empty() { "ok" } else { &motivo },
            e.reloj_ms,
            e.cpu_ms
        );
        if codigo.is_empty() {
            let _ = writeln!(lista, "{}\t{}", pedido.display(), solucion.display());
            en_lista.push(resultados.len());
        }
        resultados.push(Resultado {
            instancia: ins.nombre.clone(),
            clase: ins.clase,
            n: ins.n,
            indice: ins.indice,
            control: ins.control,
            variante: v,
            cota_area: ins.cota_area,
            planchas: None,
            codigo,
            motivo,
            reloj_ms: e.reloj_ms,
            cpu_ms: e.cpu_ms,
        });
    }
    escribir(&dir.join("progreso.tsv"), &progreso)?;
    if !en_lista.is_empty() {
        let ruta_lista = dir.join("lista.tsv");
        escribir(&ruta_lista, &lista)?;
        let a = proceso::validar(
            &cfg.validador_a,
            &ruta_lista,
            en_lista.len(),
            &dir.join("validador-a.txt"),
        )?;
        let b = proceso::validar(
            &cfg.validador_b,
            &ruta_lista,
            en_lista.len(),
            &dir.join("validador-b.txt"),
        )?;
        for &i in &en_lista {
            let r = resultados.get_mut(i).ok_or("índice fuera de rango")?;
            let caso = conjunto::caso(&r.instancia, r.variante);
            let falta = || Veredicto {
                codigo: "SIN-LINEA".into(),
                motivo: String::new(),
            };
            let va = a.get(&caso).cloned().unwrap_or_else(falta);
            let vb = b.get(&caso).cloned().unwrap_or_else(falta);
            if va.codigo != vb.codigo || va.codigo == "R22" || va.codigo == "SIN-LINEA" {
                errores_juez.push(format!(
                    "validadores en desacuerdo o fallo del validador en {caso} [{}]: A={} B={}",
                    limite.etiqueta(),
                    va.codigo,
                    vb.codigo
                ));
                r.codigo = "JUEZ".into();
                r.motivo = format!("A={} B={}", va.codigo, vb.codigo);
                continue;
            }
            if va.codigo != "VALID" {
                r.codigo = va.codigo;
                r.motivo = va.motivo;
                continue;
            }
            let ruta = soluciones.join(format!("{caso}.json"));
            let n = fs::read(&ruta)
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                .and_then(|s| s.get("planchas").and_then(Value::as_array).map(Vec::len))
                .and_then(|n| u64::try_from(n).ok());
            match n {
                Some(n) => {
                    r.codigo = "VALID".into();
                    r.planchas = Some(n);
                }
                None => {
                    errores_juez.push(format!(
                        "{caso}: los validadores la aceptan pero el ejecutor no lee sus planchas"
                    ));
                    r.codigo = "JUEZ".into();
                }
            }
        }
    }
    let (metricas, errores) = metricas::calcular(&resultados, refs, &cfg.variantes);
    errores_juez.extend(
        errores
            .into_iter()
            .map(|e| format!("{e} [{}]", limite.etiqueta())),
    );
    Ok(Ronda {
        limite,
        resultados,
        metricas,
    })
}

fn tareas(cfg: &Config, instancias: &[Instancia]) -> Result<Vec<(usize, Variante)>, String> {
    let mut t = match &cfg.seleccion {
        Seleccion::Todas => instancias
            .iter()
            .enumerate()
            .filter(|(_, i)| !i.control)
            .flat_map(|(p, _)| cfg.variantes.iter().map(move |&v| (p, v)))
            .collect(),
        Seleccion::Muestra(agentes) => {
            let mut t = Vec::new();
            for &a in agentes {
                t.extend(conjunto::muestra(instancias, a, &cfg.variantes)?);
            }
            t
        }
    };
    t.extend(
        instancias
            .iter()
            .enumerate()
            .filter(|(_, i)| i.control)
            .flat_map(|(p, _)| cfg.variantes.iter().map(move |&v| (p, v))),
    );
    t.sort();
    t.dedup();
    Ok(t)
}

/// Ejecuta el juez con `cfg`.
#[must_use]
pub fn ejecutar(cfg: &Config) -> Informe {
    match ejecutar_o_fallar(cfg) {
        Ok(i) => i,
        Err(e) => Informe::fallo(cfg.modo, &e),
    }
}

fn ejecutar_o_fallar(cfg: &Config) -> Result<Informe, String> {
    let refs = datos::referencias::todas().map_err(|e| e.to_string())?;
    let mut instancias = conjunto::cargar_class(&cfg.instancias, &cfg.manifiesto)?;
    if let Some((semilla, por_grupo)) = cfg.control {
        instancias.extend(conjunto::control(semilla, por_grupo)?);
    }
    let tareas = tareas(cfg, &instancias)?;
    let segundos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let dir = cfg.logs.join(format!(
        "{}-{segundos}-{}",
        cfg.modo.nombre(),
        std::process::id()
    ));
    let pedidos = dir.join("pedidos");
    crear(&pedidos)?;
    let dir = fs::canonicalize(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let pedidos = dir.join("pedidos");
    for &(pos, v) in &tareas {
        let ins = instancias.get(pos).ok_or("tarea fuera de rango")?;
        let p = conjunto::pedido(ins, v)?;
        let texto = serde_json::to_string_pretty(&p).map_err(|e| e.to_string())?;
        escribir(
            &pedidos.join(format!("{}.json", conjunto::caso(&ins.nombre, v))),
            &texto,
        )?;
    }
    let commit = commit();
    let mut errores_juez = Vec::new();
    let mut rondas = Vec::new();
    let cx = Contexto {
        cfg,
        instancias: &instancias,
        tareas: &tareas,
        pedidos: &pedidos,
        refs: &refs,
    };
    for &limite in &cfg.limites {
        let sub = dir.join(limite.etiqueta());
        rondas.push(ronda(&cx, &sub, limite, &mut errores_juez)?);
    }
    // Resultados por instancia en JSON, uno por límite.
    for (k, r) in rondas.iter().enumerate() {
        let doc = json!({
            "formato": FORMATO_RESULTADOS,
            "modo": cfg.modo.nombre(),
            "commit": commit,
            "semilla": cfg.semilla,
            "limite": limite_json(r.limite),
            "conjunto": cfg.seleccion.texto(),
            "control": cfg.control.map(|c| c.1),
            "resultados": r.resultados.iter().map(resultado_json).collect::<Vec<_>>(),
            "metricas": r.metricas.iter().map(MetricasVariante::json).collect::<Vec<_>>(),
        });
        let texto = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())? + "\n";
        escribir(
            &dir.join(r.limite.etiqueta()).join("resultados.json"),
            &texto,
        )?;
        if k == 0
            && let Some(s) = &cfg.salida
        {
            escribir(s, &texto)?;
        }
    }
    // Líneas ERROR: primero las del juez, luego una por solución inválida.
    let mut errores: Vec<String> = errores_juez
        .iter()
        .map(|e| format!("ERROR JUEZ {}", una_linea(e)))
        .collect();
    let varios = rondas.len() > 1;
    let mut invalidas = 0usize;
    let mut total = 0usize;
    let mut validas = 0usize;
    for r in &rondas {
        for x in &r.resultados {
            total += 1;
            if x.planchas.is_some() {
                validas += 1;
            }
            if x.planchas.is_none() && x.codigo != "JUEZ" {
                invalidas += 1;
                errores.push(format!(
                    "ERROR {} {} {}{}",
                    conjunto::caso(&x.instancia, x.variante),
                    x.codigo,
                    una_linea(&x.motivo),
                    if varios {
                        format!(" [{}]", r.limite.etiqueta())
                    } else {
                        String::new()
                    }
                ));
            }
        }
    }
    let limites: Vec<String> = cfg.limites.iter().map(|l| l.etiqueta()).collect();
    let mut resumen = vec![format!(
        "JUEZ {} commit={} semilla={} limite={} conjunto={}{} casos={}{}",
        cfg.modo.nombre(),
        corto(&commit),
        cfg.semilla,
        limites.join(","),
        cfg.seleccion.texto(),
        cfg.control
            .map_or(String::new(), |c| format!(" control={}/grupo", c.1)),
        tareas.len(),
        if cfg.modo == Modo::Rapido {
            " (gap orientativo)"
        } else {
            ""
        }
    )];
    let mut detalle = String::new();
    for r in &rondas {
        let et = r.limite.etiqueta();
        let mut control = format!("CONTROL [{et}]");
        let mut hay_control = false;
        for m in &r.metricas {
            let v = m.variante;
            resumen.push(linea(&format!("{} [{et}]", v.nombre()), &m.total, v));
            for (c, mc) in &m.por_clase {
                let _ = writeln!(
                    detalle,
                    "{}",
                    linea(&format!("{} [{et}] clase {c:02}", v.nombre()), mc, v)
                );
            }
            if m.control.instancias > 0 {
                hay_control = true;
                let _ = write!(
                    control,
                    " {}: validas={}/{} gap_area={}",
                    v.nombre(),
                    m.control.validas,
                    m.control.instancias,
                    m.control.area.gap()
                );
            }
        }
        if hay_control {
            resumen.push(control);
        }
    }
    resumen.push(format!("LOG {}", dir.display()));
    let codigo = if !errores_juez.is_empty() {
        resumen.push(format!(
            "RESULTADO FALLO DEL JUEZ ({} errores) validas={validas}/{total}",
            errores_juez.len()
        ));
        2
    } else if invalidas > 0 {
        resumen.push(format!(
            "RESULTADO INVALIDAS={invalidas} validas={validas}/{total}"
        ));
        1
    } else {
        resumen.push(format!("RESULTADO OK validas={total}/{total}"));
        0
    };
    resumen.truncate(MAX_LINEAS_RESUMEN);
    let mut informe = String::new();
    for l in &resumen {
        let _ = writeln!(informe, "{l}");
    }
    let _ = writeln!(
        informe,
        "\n# Por clase\n{detalle}\n# Máquina\n{}",
        maquina()
    );
    let _ = writeln!(informe, "solver: {}", cfg.solver.display());
    let _ = writeln!(informe, "\n# Errores ({})", errores.len());
    for e in &errores {
        let _ = writeln!(informe, "{e}");
    }
    escribir(&dir.join("informe.txt"), &informe)?;
    Ok(Informe {
        errores,
        resumen,
        codigo,
    })
}
