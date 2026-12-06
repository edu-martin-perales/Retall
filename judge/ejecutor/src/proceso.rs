//! Procesos externos: el solver (con límite de tiempo de reloj y tiempo de
//! CPU) y los validadores (FORMATO.md §5).

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Cómo se limita una ejecución del solver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limite {
    /// Límite de tiempo de reloj en milisegundos (modos oficial y rápido).
    Tiempo(u64),
    /// Presupuesto de iteraciones (modo de no regresión).
    Iteraciones(u64),
}

impl Limite {
    /// Etiqueta corta para informes y carpetas: `10s`, `1500ms` o `it1000`.
    #[must_use]
    pub fn etiqueta(self) -> String {
        match self {
            Self::Tiempo(ms) if ms % 1000 == 0 => format!("{}s", ms / 1000),
            Self::Tiempo(ms) => format!("{ms}ms"),
            Self::Iteraciones(n) => format!("it{n}"),
        }
    }
}

/// Margen del ejecutor sobre el límite de tiempo (SPEC.md §2.4 y O13): el
/// mayor de 200 ms y el 10 % del límite. Si el solver no ha terminado en
/// límite + margen, se mata y la instancia cuenta como inválida.
#[must_use]
pub fn margen_ms(limite_ms: u64) -> u64 {
    (limite_ms / 10).max(200)
}

/// Tope de seguridad por instancia en el modo de no regresión, que no tiene
/// límite de tiempo: un solver colgado no puede bloquear el juez. Superarlo
/// cuenta como solución inválida.
pub const SALVAGUARDA_ITERACIONES_MS: u64 = 300_000;

/// Tope por invocación de un validador (FORMATO.md §5.5: superarlo es un
/// fallo del juez).
pub const LIMITE_VALIDADOR_MS: u64 = 600_000;

/// Resultado de lanzar el solver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Estado {
    /// Terminó con código 0.
    Ok,
    /// Terminó con otro código o por una señal.
    Fallo(String),
    /// Superó el límite más el margen y se mató.
    Excedido,
    /// No se pudo lanzar.
    NoArranca(String),
}

/// Una ejecución del solver.
#[derive(Debug, Clone)]
pub struct Ejecucion {
    /// Cómo terminó.
    pub estado: Estado,
    /// Tiempo de reloj medido por el ejecutor.
    pub reloj_ms: u64,
    /// Tiempo de CPU (usuario + sistema) del solver, si se pudo medir.
    pub cpu_ms: Option<u64>,
    /// Al terminar el solver quedaba vivo algún proceso de su grupo (el
    /// ejecutor lo mata siempre). `false` si no arranca o se excede.
    pub vivos: bool,
}

/// Tolerancia del tiempo de CPU sobre el de reloj: si el solver la supera,
/// ha usado más de un hilo (código `HILOS`, `judge/ejecutor/NOTAS.md`).
pub const TOLERANCIA_HILOS_MS: u64 = 50;

impl Ejecucion {
    /// Motivo por el que la ejecución incumple «un solo hilo y un solo
    /// proceso», si lo incumple: tiempo de CPU mayor que el de reloj más
    /// [`TOLERANCIA_HILOS_MS`], dejar procesos vivos en su grupo al terminar,
    /// o terminar con código 0 sin que se pueda medir el tiempo de CPU.
    ///
    /// # Examples
    ///
    /// ```
    /// use ejecutor::proceso::{Ejecucion, Estado};
    /// let e = |estado, reloj_ms, cpu_ms| Ejecucion { estado, reloj_ms, cpu_ms, vivos: false };
    /// assert!(e(Estado::Ok, 1000, Some(1050)).hilos().is_none());
    /// assert!(e(Estado::Ok, 1000, Some(1051)).hilos().is_some());
    /// assert!(e(Estado::Ok, 1000, None).hilos().is_some());
    /// assert!(e(Estado::Excedido, 1200, None).hilos().is_none());
    /// let vivos = Ejecucion { vivos: true, ..e(Estado::Ok, 1000, Some(10)) };
    /// assert_eq!(vivos.hilos().as_deref(), Some("deja procesos vivos al terminar"));
    /// ```
    #[must_use]
    pub fn hilos(&self) -> Option<String> {
        match self.cpu_ms {
            Some(c) if c > self.reloj_ms.saturating_add(TOLERANCIA_HILOS_MS) => Some(format!(
                "usa más de un hilo: {c} ms de CPU en {} ms de reloj",
                self.reloj_ms
            )),
            _ if self.vivos => Some("deja procesos vivos al terminar".to_owned()),
            None if self.estado == Estado::Ok => {
                Some("termina con 0 y no se puede medir su tiempo de CPU".to_owned())
            }
            _ => None,
        }
    }
}

fn ms(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}

/// Mata con `SIGKILL` el grupo de procesos `grupo` (el hijo es líder de su
/// grupo, `process_group(0)`). Devuelve si quedaba algún proceso en él
/// (`kill` termina con 0).
///
/// # Errors
///
/// Fallo del juez: no se puede ejecutar `kill`.
fn matar_grupo(grupo: u32) -> Result<bool, String> {
    Command::new("kill")
        .args(["-s", "KILL", "--", &format!("-{grupo}")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .map_err(|e| format!("no se puede ejecutar kill: {e}"))
}

/// Espera a `hijo` hasta `tope`. Si no termina, mata su grupo de procesos y
/// devuelve `None`; si termina, devuelve su estado y si quedaba algún proceso
/// vivo en su grupo, que se mata siempre.
///
/// # Errors
///
/// Fallo del juez: no se puede ejecutar `kill`.
fn esperar(
    hijo: &mut Child,
    tope: Duration,
) -> Result<(Option<(ExitStatus, bool)>, Duration), String> {
    let inicio = Instant::now();
    loop {
        match hijo.try_wait() {
            Ok(Some(s)) => {
                let t = inicio.elapsed();
                // El líder ya está recogido: se mata lo que quede del grupo.
                let vivos = matar_grupo(hijo.id())?;
                return Ok((Some((s, vivos)), t));
            }
            Ok(None) => {}
            Err(_) => break,
        }
        if inicio.elapsed() > tope {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    let t = inicio.elapsed();
    // Se mata el grupo entero para no dejar nietos vivos.
    let matado = matar_grupo(hijo.id());
    let _ = hijo.kill();
    let _ = hijo.wait();
    matado?;
    Ok((None, t))
}

/// Lee la salida de `times` de bash: la segunda línea son los tiempos de
/// usuario y de sistema de los hijos (`0m1.234s 0m0.010s`).
fn leer_times(texto: &str) -> Option<u64> {
    let linea = texto.lines().nth(1)?;
    let mut total = 0u64;
    for campo in linea.split_whitespace() {
        let (m, s) = campo.strip_suffix('s')?.split_once('m')?;
        let (ent, dec) = s.split_once('.').unwrap_or((s, "0"));
        let dec = format!("{dec:0<3}");
        let v = m
            .parse::<u64>()
            .ok()?
            .checked_mul(60_000)?
            .checked_add(ent.parse::<u64>().ok()?.checked_mul(1000)?)?
            .checked_add(dec.get(..3)?.parse::<u64>().ok()?)?;
        total = total.checked_add(v)?;
    }
    Some(total)
}

/// Lanza el solver según el contrato del ejecutor (`judge/ejecutor/NOTAS.md`):
///
/// ```text
/// <solver> --pedido <pedido.json> --solucion <solucion.json> --semilla <u64> --limite-ms <ms>
/// <solver> --pedido <pedido.json> --solucion <solucion.json> --semilla <u64> --iteraciones <n>
/// ```
///
/// La salida estándar y la de errores del solver van a `registro`. El tiempo
/// de CPU se mide con `times` de bash, que envuelve al solver. Al terminar
/// el solver se mata siempre su grupo de procesos ([`Ejecucion::vivos`]).
///
/// # Errors
///
/// Fallo del juez: no se puede ejecutar `kill` para matar el grupo.
pub fn lanzar_solver(
    solver: &Path,
    pedido: &Path,
    solucion: &Path,
    semilla: u64,
    limite: Limite,
    registro: &Path,
) -> Result<Ejecucion, String> {
    let tiempos = registro.with_extension("times");
    let (opcion, valor, tope) = match limite {
        Limite::Tiempo(t) => ("--limite-ms", t, t.saturating_add(margen_ms(t))),
        Limite::Iteraciones(n) => ("--iteraciones", n, SALVAGUARDA_ITERACIONES_MS),
    };
    let salida = match File::create(registro).and_then(|f| Ok((f.try_clone()?, f))) {
        Ok(s) => s,
        Err(e) => {
            return Ok(Ejecucion {
                estado: Estado::NoArranca(format!("registro {}: {e}", registro.display())),
                reloj_ms: 0,
                cpu_ms: None,
                vivos: false,
            });
        }
    };
    let mut orden = Command::new("bash");
    orden
        .arg("-c")
        .arg(r#"t=$1; shift; "$@"; s=$?; times > "$t"; exit $s"#)
        .arg("ejecutor")
        .arg(&tiempos)
        .arg(solver)
        .arg("--pedido")
        .arg(pedido)
        .arg("--solucion")
        .arg(solucion)
        .arg("--semilla")
        .arg(semilla.to_string())
        .arg(opcion)
        .arg(valor.to_string())
        .stdin(Stdio::null())
        .stdout(salida.0)
        .stderr(salida.1)
        .process_group(0);
    let mut hijo = match orden.spawn() {
        Ok(h) => h,
        Err(e) => {
            return Ok(Ejecucion {
                estado: Estado::NoArranca(e.to_string()),
                reloj_ms: 0,
                cpu_ms: None,
                vivos: false,
            });
        }
    };
    let (fin, t) = esperar(&mut hijo, Duration::from_millis(tope))?;
    let vivos = fin.is_some_and(|(_, v)| v);
    let cpu_ms = fs::read_to_string(&tiempos)
        .ok()
        .and_then(|s| leer_times(&s));
    let _ = fs::remove_file(&tiempos);
    let estado = match fin {
        None => Estado::Excedido,
        Some((s, _)) if s.success() => Estado::Ok,
        Some((s, _)) => Estado::Fallo(match s.code() {
            Some(127) => format!("no se encuentra el solver {}", solver.display()),
            Some(c) => format!("código de salida {c}"),
            None => "terminado por una señal".to_owned(),
        }),
    };
    let estado = match (estado, limite) {
        // El tope incluye el margen; además, el reloj medido no puede pasar
        // del límite más el margen.
        (Estado::Ok, Limite::Tiempo(l)) if ms(t) > l.saturating_add(margen_ms(l)) => {
            Estado::Excedido
        }
        (e, _) => e,
    };
    Ok(Ejecucion {
        estado,
        reloj_ms: ms(t),
        cpu_ms,
        vivos,
    })
}

/// Veredicto de un validador para un caso: `VALID` o el código (`F`, `R1`…).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Veredicto {
    /// `VALID`, `F` o `R1`…`R22`.
    pub codigo: String,
    /// Motivo (vacío si es válido).
    pub motivo: String,
}

/// Ejecuta un validador con `--lista` y devuelve el veredicto de cada caso.
///
/// # Errors
///
/// Fallo del juez (FORMATO.md §5.5): no arranca, supera
/// [`LIMITE_VALIDADOR_MS`], termina con un código distinto de 0, 1 y 2, o con
/// 2 sin `RESUMEN` (error de uso), o su salida no tiene una línea por caso
/// con un `RESUMEN` coherente.
pub fn validar(
    validador: &Path,
    lista: &Path,
    casos: usize,
    salida: &Path,
) -> Result<BTreeMap<String, Veredicto>, String> {
    let nombre = validador.display().to_string();
    let f = File::create(salida).map_err(|e| format!("{}: {e}", salida.display()))?;
    let err = File::create(salida.with_extension("err"))
        .map_err(|e| format!("{}: {e}", salida.display()))?;
    let mut hijo = Command::new(validador)
        .arg("--lista")
        .arg(lista)
        .stdin(Stdio::null())
        .stdout(f)
        .stderr(err)
        .process_group(0)
        .spawn()
        .map_err(|e| format!("no se puede lanzar el validador {nombre}: {e}"))?;
    let (fin, _) = esperar(&mut hijo, Duration::from_millis(LIMITE_VALIDADOR_MS))?;
    let (fin, _) = fin.ok_or_else(|| format!("el validador {nombre} supera su límite"))?;
    let codigo = fin.code();
    if !matches!(codigo, Some(0..=2)) {
        return Err(format!("el validador {nombre} termina con {fin}"));
    }
    let bytes = fs::read(salida).map_err(|e| format!("{}: {e}", salida.display()))?;
    let texto = String::from_utf8(bytes)
        .map_err(|_| format!("la salida del validador {nombre} no es UTF-8"))?;
    let mut lineas: Vec<&str> = texto.split('\n').collect();
    if lineas.last() == Some(&"") {
        lineas.pop();
    }
    let resumen = lineas
        .pop()
        .filter(|l| l.starts_with("RESUMEN "))
        .ok_or_else(|| format!("el validador {nombre} no escribe RESUMEN (código {fin})"))?;
    let mut mapa = BTreeMap::new();
    let (mut validas, mut invalidas) = (0usize, 0usize);
    for l in &lineas {
        let mut partes = l.splitn(4, ' ');
        let (tipo, caso) = (partes.next(), partes.next());
        let (v, caso) = match (tipo, caso) {
            (Some("VALID"), Some(c)) if partes.next().is_none() => {
                validas += 1;
                (
                    Veredicto {
                        codigo: "VALID".into(),
                        motivo: String::new(),
                    },
                    c,
                )
            }
            (Some("ERROR"), Some(c)) => {
                invalidas += 1;
                let cod = partes
                    .next()
                    .ok_or_else(|| format!("línea sin código del validador {nombre}: {l}"))?;
                (
                    Veredicto {
                        codigo: cod.to_owned(),
                        motivo: partes.next().unwrap_or("").to_owned(),
                    },
                    c,
                )
            }
            _ => return Err(format!("línea no válida del validador {nombre}: {l}")),
        };
        if mapa.insert(caso.to_owned(), v).is_some() {
            return Err(format!("el validador {nombre} repite el caso {caso}"));
        }
    }
    if resumen != format!("RESUMEN validas={validas} invalidas={invalidas}") || mapa.len() != casos
    {
        return Err(format!(
            "salida incoherente del validador {nombre}: {resumen} con {} casos de {casos}",
            mapa.len()
        ));
    }
    let r22 = mapa.values().any(|v| v.codigo == "R22");
    if (codigo == Some(2)) != r22 {
        return Err(format!(
            "código de salida {fin} del validador {nombre} incoherente con R22"
        ));
    }
    Ok(mapa)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_times_de_bash() {
        assert_eq!(
            leer_times("0m0.001s 0m0.002s\n1m2.345s 0m0.010s\n"),
            Some(62_355)
        );
        assert_eq!(leer_times("0m0.001s 0m0.002s\n"), None);
    }

    #[test]
    fn margen() {
        assert_eq!(margen_ms(1000), 200);
        assert_eq!(margen_ms(10_000), 1000);
    }

    #[test]
    fn etiquetas() {
        assert_eq!(Limite::Tiempo(10_000).etiqueta(), "10s");
        assert_eq!(Limite::Tiempo(1500).etiqueta(), "1500ms");
        assert_eq!(Limite::Iteraciones(7).etiqueta(), "it7");
    }
}
