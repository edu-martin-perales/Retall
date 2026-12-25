//! Una ejecución del juez en cualquiera de sus modos (SPEC.md §2.5): lanza
//! el solver, valida con los dos validadores, calcula las métricas y escribe
//! el resumen, las líneas `ERROR` y el detalle en `judge/logs/`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::conjunto::{self, Instancia};
use crate::metricas::{self, Metricas, MetricasVariante, Resultado};
use crate::proceso::{self, Ejecucion, Estado, Limite, Veredicto};
use crate::variante::Variante;

/// Valor del campo `formato` de `resultados.json` y de la salida de
/// `regression.sh`.
pub const FORMATO_RESULTADOS: &str = "retall-resultados/1";

/// Semilla fija del modo rápido.
pub const SEMILLA_FIJA: u64 = 1;

/// Semillas por defecto de la no regresión (SPEC.md A4a).
pub const SEMILLAS_REGRESION: [u64; 3] = [1, 2, 3];

/// Límite por instancia del modo rápido (SPEC.md §2.5).
pub const LIMITE_RAPIDO_MS: u64 = 1000;

/// Límites del juez oficial: 10 s, y también se informa a 1 s (SPEC.md §2.5).
pub const LIMITES_OFICIAL_MS: [u64; 2] = [10_000, 1000];

/// Presupuesto de iteraciones por semilla de la no regresión, por defecto
/// (SPEC.md A4a). Cambiarlo hace incomparables los resultados anteriores
/// (`compare.sh` lo detecta).
pub const PRESUPUESTO_ITERACIONES: u64 = 2000;

/// Máximo de líneas del resumen (sin contar las líneas `ERROR` y `AVISO`).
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
    /// Semillas que recibe el solver: una en los modos rápido y oficial; en
    /// la no regresión, cada una ejecuta todas las tareas.
    pub semillas: Vec<u64>,
    /// Límites (en el oficial, 10 s y 1 s).
    pub limites: Vec<Limite>,
    /// Variantes.
    pub variantes: Vec<Variante>,
    /// Instancias de CLASS.
    pub seleccion: Seleccion,
    /// Conjunto de control: semilla secreta e instancias por grupo.
    pub control: Option<(u64, u8)>,
    /// Copia de `resultados.json` (modo de no regresión).
    pub salida: Option<PathBuf>,
}

/// Lo que escribe el ejecutor por la salida estándar y su código de salida.
#[derive(Debug, Clone, Default)]
pub struct Informe {
    /// Una línea `ERROR ...` por fallo.
    pub errores: Vec<String>,
    /// Una línea `AVISO ...` por caso repetido (solo en el modo rápido).
    pub avisos: Vec<String>,
    /// Resumen (como máximo [`MAX_LINEAS_RESUMEN`] líneas).
    pub resumen: Vec<String>,
    /// 0: todo válido; 1: alguna solución inválida; 2: fallo del juez.
    pub codigo: u8,
}

impl Informe {
    fn fallo(modo: Modo, e: &str) -> Self {
        Self {
            errores: vec![format!("ERROR JUEZ {}", una_linea(e))],
            avisos: Vec::new(),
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

/// Fila de `resultados.json`.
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

/// Filas de la no regresión: una por (instancia, variante), con las semillas
/// sumadas y el detalle de cada una en `por_semilla`.
fn filas_por_semilla(rondas: &[Ronda]) -> Result<Vec<Value>, String> {
    let primera = rondas.first().ok_or("no hay ninguna semilla")?;
    let mut filas = Vec::with_capacity(primera.resultados.len());
    for (k, base) in primera.resultados.iter().enumerate() {
        let casos = rondas
            .iter()
            .map(|r| r.resultados.get(k).map(|x| (r.semilla, x)))
            .collect::<Option<Vec<_>>>()
            .ok_or("faltan resultados de una semilla")?;
        // Un fallo del juez pesa más que una solución inválida anterior.
        let manda = casos
            .iter()
            .find(|(_, x)| x.codigo == "JUEZ")
            .or_else(|| casos.iter().find(|(_, x)| x.planchas.is_none()))
            .map_or(base, |&(_, x)| x);
        let suma = |f: fn(&Resultado) -> Option<u64>| {
            casos
                .iter()
                .try_fold(0u64, |a, (_, x)| f(x).map(|n| a.saturating_add(n)))
        };
        let mut fila = resultado_json(&Resultado {
            codigo: manda.codigo.clone(),
            motivo: manda.motivo.clone(),
            planchas: suma(|x| x.planchas),
            cpu_ms: suma(|x| x.cpu_ms),
            reloj_ms: suma(|x| Some(x.reloj_ms)).unwrap_or(0),
            ..base.clone()
        });
        fila["por_semilla"] = casos
            .iter()
            .map(|(semilla, x)| {
                json!({
                    "semilla": semilla,
                    "codigo": x.codigo,
                    "planchas": x.planchas,
                    "cpu_ms": x.cpu_ms,
                })
            })
            .collect();
        filas.push(fila);
    }
    Ok(filas)
}

/// Filas de los modos rápido y oficial: una por caso, con `repetido` en los
/// que se han repetido.
fn filas(r: &Ronda) -> Vec<Value> {
    r.resultados
        .iter()
        .enumerate()
        .map(|(k, x)| {
            let mut fila = resultado_json(x);
            if r.repetidos.contains_key(&k) {
                fila["repetido"] = json!(true);
            }
            fila
        })
        .collect()
}

fn limite_json(l: Limite) -> Value {
    match l {
        Limite::Tiempo(ms) => json!({ "ms": ms }),
        Limite::Iteraciones(n) => json!({ "iteraciones": n }),
    }
}

/// Resultado de ejecutar todas las tareas con una semilla y un límite.
struct Ronda {
    semilla: u64,
    limite: Limite,
    resultados: Vec<Resultado>,
    /// Casos repetidos: posición en `resultados` y `reloj_ms` del primer
    /// intento.
    repetidos: BTreeMap<usize, u64>,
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

/// Un caso ya lanzado, sin validar.
struct Lanzado {
    ejecucion: Ejecucion,
    /// Vacío si hay una solución que validar.
    codigo: String,
    motivo: String,
}

/// Lo que hace falta para lanzar un caso.
struct Caso {
    nombre: String,
    pedido: PathBuf,
    solucion: PathBuf,
    registro: PathBuf,
}

fn lanzar(cfg: &Config, caso: &Caso, semilla: u64, limite: Limite) -> Result<Lanzado, String> {
    let e = proceso::lanzar_solver(
        &cfg.solver,
        &caso.pedido,
        &caso.solucion,
        semilla,
        limite,
        &caso.registro,
    )?;
    let (codigo, motivo) = match &e.estado {
        _ if let Some(m) = e.hilos() => ("HILOS".into(), m),
        Estado::Ok if caso.solucion.is_file() => (String::new(), String::new()),
        Estado::Ok => ("SOLVER".into(), "no escribe la solución".into()),
        Estado::Fallo(m) | Estado::NoArranca(m) => ("SOLVER".into(), m.clone()),
        Estado::Excedido => (
            "SOLVER".into(),
            format!("supera el límite más el margen ({} ms)", e.reloj_ms),
        ),
    };
    Ok(Lanzado {
        ejecucion: e,
        codigo,
        motivo,
    })
}

/// Si el modo rápido puede repetir el caso: superó el límite más el margen y
/// no es `HILOS`.
fn repetible(e: &Ejecucion) -> bool {
    e.estado == Estado::Excedido && e.hilos().is_none()
}

/// Máximo de casos que repite el modo rápido: el 1 %, y uno siempre
/// (SPEC.md §2.5).
fn max_repetidos(casos: usize) -> usize {
    (casos / 100).max(1)
}

/// Repite una vez los casos [`repetible`]s, si no son más que
/// [`max_repetidos`], y deja en `lanzados` el segundo resultado. Devuelve la
/// posición de cada caso repetido y el `reloj_ms` de su primer intento.
fn repetir(
    cfg: &Config,
    casos: &[Caso],
    lanzados: &mut [Lanzado],
    semilla: u64,
    limite: Limite,
) -> Result<BTreeMap<usize, u64>, String> {
    let mut repetidos = BTreeMap::new();
    let total = lanzados.iter().filter(|l| repetible(&l.ejecucion)).count();
    if total > max_repetidos(casos.len()) {
        return Ok(repetidos);
    }
    for (k, (caso, l)) in casos.iter().zip(lanzados).enumerate() {
        if !repetible(&l.ejecucion) {
            continue;
        }
        match fs::remove_file(&caso.solucion) {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                return Err(format!(
                    "no se puede borrar {}: {e}",
                    caso.solucion.display()
                ));
            }
            _ => {}
        }
        repetidos.insert(k, l.ejecucion.reloj_ms);
        *l = lanzar(cfg, caso, semilla, limite)?;
        if repetible(&l.ejecucion) {
            l.motivo.push_str(", también al repetirlo");
        }
    }
    Ok(repetidos)
}

fn ronda(
    cx: &Contexto<'_>,
    dir: &Path,
    semilla: u64,
    limite: Limite,
    errores_juez: &mut Vec<String>,
) -> Result<Ronda, String> {
    let (cfg, instancias, tareas, pedidos, refs) =
        (cx.cfg, cx.instancias, cx.tareas, cx.pedidos, cx.refs);
    let soluciones = dir.join("soluciones");
    let registros = dir.join("solver");
    crear(&soluciones)?;
    crear(&registros)?;
    let mut casos = Vec::with_capacity(tareas.len());
    let mut lanzados = Vec::with_capacity(tareas.len());
    for &(pos, v) in tareas {
        let ins = instancias.get(pos).ok_or("tarea fuera de rango")?;
        let nombre = conjunto::caso(&ins.nombre, v);
        let caso = Caso {
            pedido: pedidos.join(format!("{nombre}.json")),
            solucion: soluciones.join(format!("{nombre}.json")),
            registro: registros.join(format!("{nombre}.log")),
            nombre,
        };
        lanzados.push(lanzar(cfg, &caso, semilla, limite)?);
        casos.push(caso);
    }
    let repetidos = if cfg.modo == Modo::Rapido {
        repetir(cfg, &casos, &mut lanzados, semilla, limite)?
    } else {
        BTreeMap::new()
    };
    let mut progreso = String::new();
    let mut resultados = Vec::with_capacity(tareas.len());
    let mut lista = String::new();
    let mut en_lista = Vec::new();
    for (k, ((&(pos, v), caso), l)) in tareas.iter().zip(&casos).zip(lanzados).enumerate() {
        let ins = instancias.get(pos).ok_or("tarea fuera de rango")?;
        let Lanzado {
            ejecucion: e,
            codigo,
            motivo,
        } = l;
        let _ = writeln!(
            progreso,
            "{k}\t{}\t{}\t{} ms\tcpu {:?} ms",
            caso.nombre,
            if codigo.is_empty() { "ok" } else { &motivo },
            e.reloj_ms,
            e.cpu_ms
        );
        if codigo.is_empty() {
            let _ = writeln!(
                lista,
                "{}\t{}",
                caso.pedido.display(),
                caso.solucion.display()
            );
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
        semilla,
        limite,
        resultados,
        repetidos,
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
    let regresion = cfg.modo == Modo::Regresion;
    // En la no regresión, cada semilla tiene su carpeta y su marca.
    let marca = |semilla: u64| {
        if regresion {
            format!(" [s{semilla}]")
        } else {
            String::new()
        }
    };
    for &semilla in &cfg.semillas {
        let base = if regresion {
            dir.join(format!("s{semilla}"))
        } else {
            dir.clone()
        };
        for &limite in &cfg.limites {
            let sub = base.join(limite.etiqueta());
            let mut propios = Vec::new();
            let r = ronda(&cx, &sub, semilla, limite, &mut propios)
                .map_err(|e| format!("{e}{}", marca(semilla)))?;
            errores_juez.extend(
                propios
                    .into_iter()
                    .map(|e| format!("{e}{}", marca(semilla))),
            );
            rondas.push(r);
        }
    }
    // Resultados por instancia en JSON: uno por límite o, en la no regresión,
    // uno solo con todas las semillas. Las métricas son las de la primera.
    let primera = rondas.first().ok_or("no hay ninguna semilla o límite")?;
    let documento = |r: &Ronda, semilla: Value, filas: Vec<Value>| {
        json!({
            "formato": FORMATO_RESULTADOS,
            "modo": cfg.modo.nombre(),
            "commit": commit,
            "semilla": semilla,
            "limite": limite_json(r.limite),
            "conjunto": cfg.seleccion.texto(),
            "control": cfg.control.map(|c| c.1),
            "resultados": filas,
            "metricas": r.metricas.iter().map(MetricasVariante::json).collect::<Vec<_>>(),
        })
    };
    let documentos = if regresion {
        let filas = filas_por_semilla(&rondas)?;
        vec![(dir.clone(), documento(primera, json!(cfg.semillas), filas))]
    } else {
        rondas
            .iter()
            .map(|r| {
                (
                    dir.join(r.limite.etiqueta()),
                    documento(r, json!(r.semilla), filas(r)),
                )
            })
            .collect()
    };
    for (k, (carpeta, doc)) in documentos.iter().enumerate() {
        let texto = serde_json::to_string_pretty(doc).map_err(|e| e.to_string())? + "\n";
        escribir(&carpeta.join("resultados.json"), &texto)?;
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
    let varios = cfg.limites.len() > 1;
    let mut avisos = Vec::new();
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
                    "ERROR {} {} {}{}{}",
                    conjunto::caso(&x.instancia, x.variante),
                    x.codigo,
                    una_linea(&x.motivo),
                    if varios {
                        format!(" [{}]", r.limite.etiqueta())
                    } else {
                        String::new()
                    },
                    marca(r.semilla)
                ));
            }
        }
        for (&k, primero) in &r.repetidos {
            let x = r.resultados.get(k).ok_or("índice fuera de rango")?;
            avisos.push(format!(
                "AVISO {} repetido: {primero} ms la primera vez, {} ms la segunda",
                conjunto::caso(&x.instancia, x.variante),
                x.reloj_ms
            ));
        }
    }
    let limites: Vec<String> = cfg.limites.iter().map(|l| l.etiqueta()).collect();
    let semillas: Vec<String> = cfg.semillas.iter().map(u64::to_string).collect();
    let mut resumen = vec![format!(
        "JUEZ {} commit={} semilla={} limite={} conjunto={}{} casos={}{}",
        cfg.modo.nombre(),
        corto(&commit),
        semillas.join(","),
        limites.join(","),
        cfg.seleccion.texto(),
        cfg.control
            .map_or(String::new(), |c| format!(" control={}/grupo", c.1)),
        if regresion { total } else { tareas.len() },
        if cfg.modo == Modo::Rapido {
            " (gap orientativo)"
        } else {
            ""
        }
    )];
    if regresion {
        resumen.push(format!(
            "METRICAS de la primera semilla ({}); casos= y RESULTADO cuentan todas",
            primera.semilla
        ));
    }
    let mut detalle = String::new();
    // En la no regresión, el resumen y el desglose son los de la primera semilla.
    let resumidas = if regresion { 1 } else { rondas.len() };
    for r in rondas.iter().take(resumidas) {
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
        "\n# Por clase{}\n{detalle}\n# Máquina\n{}",
        if regresion {
            format!(" (primera semilla: {})", primera.semilla)
        } else {
            String::new()
        },
        maquina()
    );
    let _ = writeln!(informe, "solver: {}", cfg.solver.display());
    let _ = writeln!(informe, "\n# Errores ({})", errores.len());
    for e in &errores {
        let _ = writeln!(informe, "{e}");
    }
    if !avisos.is_empty() {
        let _ = writeln!(informe, "\n# Avisos ({})", avisos.len());
        for a in &avisos {
            let _ = writeln!(informe, "{a}");
        }
    }
    escribir(&dir.join("informe.txt"), &informe)?;
    Ok(Informe {
        errores,
        avisos,
        resumen,
        codigo,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maximo_de_casos_repetidos() {
        for (casos, maximo) in [(1, 1), (8, 1), (199, 1), (200, 2), (299, 2), (2000, 20)] {
            assert_eq!(max_repetidos(casos), maximo, "{casos} casos");
        }
    }

    #[test]
    fn hilos_no_se_repite_aunque_se_exceda() {
        let e = |estado, cpu_ms, vivos| Ejecucion {
            estado,
            reloj_ms: 1300,
            cpu_ms,
            vivos,
        };
        assert!(repetible(&e(Estado::Excedido, None, false)));
        assert!(repetible(&e(Estado::Excedido, Some(1300), false)));
        assert!(!repetible(&e(Estado::Excedido, Some(1351), false)));
        assert!(!repetible(&e(Estado::Excedido, Some(5), true)));
        assert!(!repetible(&e(Estado::Fallo("x".into()), Some(5), false)));
        assert!(!repetible(&e(Estado::Ok, Some(5), false)));
    }
}
