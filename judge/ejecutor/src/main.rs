//! `ejecutor`: el ejecutor del juez de retall. Ver `judge/ejecutor/NOTAS.md`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ejecutor::comparar::Opciones;
use ejecutor::juez::{self, Config, Modo, Seleccion};
use ejecutor::proceso::Limite;
use ejecutor::variante::Variante;
use ejecutor::{comparar, svg};
use serde_json::Value;

const USO: &str = "uso:
  ejecutor rapido     [comunes]
  ejecutor regresion  --salida <json> [--muestra] [--iteraciones <n>] [--semillas <a,b,c>] [comunes]
  ejecutor oficial    [--semilla <n>] [--control-semilla <archivo> --control-por-grupo <n>] [comunes]
  ejecutor comparar   [--sin-tope-cpu] [--a-igual-cpu] <antes.json> <despues.json>
  ejecutor svg        <pedido.json> <solucion.json> [<salida.svg>]
comunes: --solver <ruta> --validador-a <ruta> --validador-b <ruta> --instancias <carpeta>
         --manifiesto <archivo> --logs <carpeta> --variantes <v1,v2,...>
AGENT_ID (rapido, y regresion con --muestra): número de agente o lista separada por comas
(unión de muestras); sin AGENT_ID, la muestra 0.";

fn judge() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("judge"), Path::to_path_buf)
}

fn agentes() -> Result<Vec<u64>, String> {
    match std::env::var("AGENT_ID") {
        Ok(s) if !s.trim().is_empty() => s
            .split(',')
            .map(|x| {
                x.trim()
                    .parse::<u64>()
                    .map_err(|_| format!("AGENT_ID no válido: {s}"))
            })
            .collect(),
        _ => Ok(vec![0]),
    }
}

/// Valor de `--semillas`: lista de u64 no vacía y sin repetidos.
fn semillas(v: &str) -> Result<Vec<u64>, String> {
    let mut lista = Vec::new();
    for x in v.split(',') {
        let n = x
            .parse::<u64>()
            .map_err(|_| format!("--semillas: lista no válida: «{v}»"))?;
        if lista.contains(&n) {
            return Err(format!("--semillas: semilla repetida: {n}"));
        }
        lista.push(n);
    }
    Ok(lista)
}

fn config(modo: Modo, args: &[String]) -> Result<Config, String> {
    let j = judge();
    let mut c = Config {
        modo,
        solver: j
            .parent()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
            .join("target/release/retall"),
        validador_a: j.join("validator-a/target/release/validator-a"),
        validador_b: j.join("validator-b/target/release/validator-b"),
        instancias: datos::lector::carpeta_class(),
        manifiesto: j.join("datos/CLASS.sha256"),
        logs: j.join("logs"),
        semillas: match modo {
            Modo::Regresion => juez::SEMILLAS_REGRESION.to_vec(),
            Modo::Rapido | Modo::Oficial => vec![juez::SEMILLA_FIJA],
        },
        limites: vec![Limite::Tiempo(juez::LIMITE_RAPIDO_MS)],
        variantes: Variante::TODAS.to_vec(),
        seleccion: Seleccion::Todas,
        control: None,
        salida: None,
    };
    let mut muestra = modo == Modo::Rapido;
    let mut semilla = None;
    let mut iteraciones = juez::PRESUPUESTO_ITERACIONES;
    let (mut ctl_semilla, mut ctl_por_grupo) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--muestra" && modo == Modo::Regresion {
            muestra = true;
            continue;
        }
        let v = it.next().ok_or_else(|| format!("falta el valor de {a}"))?;
        let num = || {
            v.parse::<u64>()
                .map_err(|_| format!("{a}: número no válido: {v}"))
        };
        match a.as_str() {
            "--solver" => c.solver = v.into(),
            "--validador-a" => c.validador_a = v.into(),
            "--validador-b" => c.validador_b = v.into(),
            "--instancias" => c.instancias = v.into(),
            "--manifiesto" => c.manifiesto = v.into(),
            "--logs" => c.logs = v.into(),
            "--variantes" => {
                c.variantes = v
                    .split(',')
                    .map(|x| Variante::leer(x).ok_or_else(|| format!("variante desconocida: {x}")))
                    .collect::<Result<_, _>>()?;
                c.variantes.sort();
                c.variantes.dedup();
            }
            "--salida" if modo == Modo::Regresion => c.salida = Some(v.into()),
            "--semillas" if modo == Modo::Regresion => c.semillas = semillas(v)?,
            "--iteraciones" if modo == Modo::Regresion => iteraciones = num()?,
            "--semilla" if modo == Modo::Oficial => semilla = Some(num()?),
            "--control-semilla" if modo == Modo::Oficial => {
                let t = std::fs::read_to_string(v).map_err(|e| format!("{v}: {e}"))?;
                ctl_semilla = Some(
                    t.trim()
                        .parse::<u64>()
                        .map_err(|_| format!("{v}: la semilla de control no es un u64"))?,
                );
            }
            "--control-por-grupo" if modo == Modo::Oficial => {
                ctl_por_grupo = Some(u8::try_from(num()?).map_err(|e| e.to_string())?);
            }
            _ => return Err(format!("argumento desconocido para {}: {a}", modo.nombre())),
        }
    }
    if muestra {
        c.seleccion = Seleccion::Muestra(agentes()?);
    }
    match modo {
        Modo::Rapido => {}
        Modo::Regresion => {
            if c.salida.is_none() {
                return Err("falta --salida".into());
            }
            c.limites = vec![Limite::Iteraciones(iteraciones)];
        }
        Modo::Oficial => {
            c.semillas = vec![semilla.unwrap_or_else(juez::semilla_aleatoria)];
            c.limites = juez::LIMITES_OFICIAL_MS
                .iter()
                .map(|&ms| Limite::Tiempo(ms))
                .collect();
            c.control = match (ctl_semilla, ctl_por_grupo) {
                (Some(s), Some(n)) => Some((s, n)),
                (None, None) => None,
                _ => return Err("--control-semilla y --control-por-grupo van juntos".into()),
            };
        }
    }
    Ok(c)
}

fn leer_json(ruta: &str) -> Result<Value, String> {
    let b = std::fs::read(ruta).map_err(|e| format!("{ruta}: {e}"))?;
    serde_json::from_slice(&b).map_err(|e| format!("{ruta}: {e}"))
}

fn ejecutar(args: &[String]) -> Result<u8, String> {
    let (orden, resto) = args.split_first().ok_or("falta la orden")?;
    let modo = match orden.as_str() {
        "rapido" => Modo::Rapido,
        "regresion" => Modo::Regresion,
        "oficial" => Modo::Oficial,
        "comparar" => {
            let mut opciones = Opciones::default();
            let mut rutas = Vec::new();
            for x in resto {
                match x.as_str() {
                    "--sin-tope-cpu" => opciones.sin_tope_cpu = true,
                    "--a-igual-cpu" => opciones.a_igual_cpu = true,
                    o if o.starts_with("--") => {
                        return Err(format!("opción desconocida para comparar: {o}"));
                    }
                    ruta => rutas.push(ruta),
                }
            }
            let [a, d] = rutas[..] else {
                return Err("comparar necesita <antes.json> <despues.json>".into());
            };
            let c = match comparar::comparar(&leer_json(a)?, &leer_json(d)?, opciones) {
                Ok(c) => c,
                Err(e) => {
                    println!("ERROR JUEZ {e}");
                    return Ok(2);
                }
            };
            for l in c.lineas() {
                println!("{l}");
            }
            return Ok(c.codigo());
        }
        "svg" => {
            let (p, s, salida) = match resto {
                [p, s] => (p, s, None),
                [p, s, o] => (p, s, Some(o)),
                _ => return Err("svg necesita <pedido.json> <solucion.json> [<salida.svg>]".into()),
            };
            let dibujo = svg::dibujar(&leer_json(p)?, &leer_json(s)?);
            match salida {
                Some(o) => std::fs::write(o, dibujo).map_err(|e| format!("{o}: {e}"))?,
                None => print!("{dibujo}"),
            }
            return Ok(0);
        }
        _ => return Err(format!("orden desconocida: {orden}")),
    };
    let cfg = config(modo, resto)?;
    let informe = juez::ejecutar(&cfg);
    for l in informe
        .errores
        .iter()
        .chain(&informe.avisos)
        .chain(&informe.resumen)
    {
        println!("{l}");
    }
    Ok(informe.codigo)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match ejecutar(&args) {
        Ok(c) => ExitCode::from(c),
        Err(e) => {
            eprintln!("ejecutor: {e}\n{USO}");
            ExitCode::from(2)
        }
    }
}
