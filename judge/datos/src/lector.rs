//! Lector y escritor del formato `.ins2D` de 2DPackLib.
//!
//! Formato (según `format_description.txt` de 2DPackLib):
//!
//! ```text
//! m
//! W H
//! i w_i h_i d_i b_i p_i   (una línea por cada i = 1, ..., m)
//! ```
//!
//! `m` es el número de tipos de pieza, `W` y `H` el ancho y el alto de la
//! plancha (`H = -1` en instancias de strip packing), `w_i` y `h_i` el ancho y
//! el alto de la pieza, `d_i` y `b_i` el mínimo y el máximo de copias y `p_i`
//! el beneficio. Este lector solo admite instancias de bin packing: rechaza
//! `H = -1`.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// Variable de entorno que, si existe, sustituye a la carpeta por defecto de
/// las instancias CLASS.
pub const VARIABLE_CARPETA: &str = "RETALL_CLASS";

/// Número de instancias del conjunto CLASS (10 clases × 5 tamaños × 10).
pub const INSTANCIAS_CLASS: usize = 500;

/// Un tipo de pieza de una instancia `.ins2D`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pieza {
    /// Identificador `i` (en 2DPackLib, `1..=m` en orden).
    pub id: u64,
    /// Ancho `w_i`.
    pub ancho: u64,
    /// Alto `h_i`.
    pub alto: u64,
    /// Mínimo de copias `d_i`.
    pub demanda_min: u64,
    /// Máximo de copias `b_i`.
    pub demanda_max: u64,
    /// Beneficio `p_i`.
    pub beneficio: u64,
}

/// Una instancia de bin packing 2D en formato `.ins2D`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instancia2D {
    /// Ancho `W` de la plancha.
    pub ancho: u64,
    /// Alto `H` de la plancha.
    pub alto: u64,
    /// Tipos de pieza, en el orden del archivo.
    pub piezas: Vec<Pieza>,
}

impl Instancia2D {
    /// Número total de piezas a colocar: Σ `d_i`.
    ///
    /// Devuelve `None` si la suma desborda `u64`.
    #[must_use]
    pub fn total_piezas(&self) -> Option<u64> {
        self.piezas
            .iter()
            .try_fold(0u64, |s, p| s.checked_add(p.demanda_min))
    }

    /// Área total de las piezas: Σ `d_i` × `w_i` × `h_i`.
    ///
    /// Devuelve `None` si algún producto o la suma desborda `u128`.
    #[must_use]
    pub fn area_piezas(&self) -> Option<u128> {
        self.piezas.iter().try_fold(0u128, |s, p| {
            let a = u128::from(p.ancho)
                .checked_mul(u128::from(p.alto))?
                .checked_mul(u128::from(p.demanda_min))?;
            s.checked_add(a)
        })
    }
}

/// Nombre de una instancia CLASS: `cl_CC_NNN_KK.ins2D`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NombreClass {
    /// Clase `CC` (1–10).
    pub clase: u8,
    /// Número de piezas `NNN` del grupo.
    pub n: u32,
    /// Índice `KK` de la instancia dentro del grupo (1–10).
    pub indice: u8,
}

impl NombreClass {
    /// Lee un nombre de archivo `cl_CC_NNN_KK.ins2D`.
    ///
    /// # Errors
    ///
    /// [`ErrorLectura::Nombre`] si el nombre no sigue el patrón.
    pub fn leer(nombre: &str) -> Result<Self, ErrorLectura> {
        let mal = || ErrorLectura::Nombre(nombre.to_owned());
        let base = nombre.strip_suffix(".ins2D").ok_or_else(mal)?;
        let resto = base.strip_prefix("cl_").ok_or_else(mal)?;
        let partes: Vec<&str> = resto.split('_').collect();
        let [c, n, k] = partes.as_slice() else {
            return Err(mal());
        };
        let digitos =
            |s: &str, largo: usize| s.len() == largo && s.bytes().all(|b| b.is_ascii_digit());
        if !digitos(c, 2) || !digitos(n, 3) || !digitos(k, 2) {
            return Err(mal());
        }
        Ok(Self {
            clase: c.parse().map_err(|_| mal())?,
            n: n.parse().map_err(|_| mal())?,
            indice: k.parse().map_err(|_| mal())?,
        })
    }

    /// Nombre de archivo `cl_CC_NNN_KK.ins2D`.
    #[must_use]
    pub fn archivo(&self) -> String {
        format!(
            "cl_{:02}_{:03}_{:02}.ins2D",
            self.clase, self.n, self.indice
        )
    }
}

/// Error al leer instancias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorLectura {
    /// No existe la carpeta de instancias.
    FaltaCarpeta(PathBuf),
    /// Fallo de entrada/salida al leer una ruta.
    Io(PathBuf, String),
    /// Nombre de archivo que no sigue `cl_CC_NNN_KK.ins2D`.
    Nombre(String),
    /// Contenido que no sigue el formato `.ins2D`.
    Formato(String),
    /// Error de formato en un archivo concreto.
    EnArchivo(PathBuf, Box<ErrorLectura>),
}

impl fmt::Display for ErrorLectura {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FaltaCarpeta(r) => write!(
                f,
                "falta la carpeta de instancias {}: descárgalas con judge/datos/descargar-class.sh \
                 (o indica otra carpeta con la variable {VARIABLE_CARPETA})",
                r.display()
            ),
            Self::Io(r, e) => write!(f, "no se puede leer {}: {e}", r.display()),
            Self::Nombre(n) => write!(f, "nombre de instancia no válido: {n:?}"),
            Self::Formato(m) => write!(f, "formato .ins2D no válido: {m}"),
            Self::EnArchivo(r, e) => write!(f, "{}: {e}", r.display()),
        }
    }
}

impl std::error::Error for ErrorLectura {}

fn formato(m: impl Into<String>) -> ErrorLectura {
    ErrorLectura::Formato(m.into())
}

/// Lee el texto de una instancia `.ins2D` de bin packing.
///
/// Exige exactamente `3 + 6m` enteros, `m ≥ 1`, `W ≥ 1`, `H ≥ 1`, `w_i ≥ 1`,
/// `h_i ≥ 1`, `1 ≤ d_i ≤ b_i` e identificadores `1..=m` en orden.
///
/// # Errors
///
/// [`ErrorLectura::Formato`] si el texto no cumple lo anterior.
///
/// # Examples
///
/// ```
/// let i = datos::lector::leer("2\n10 10\n1 3 4 1 1 0\n2 10 1 1 1 0\n")?;
/// assert_eq!((i.ancho, i.alto, i.piezas.len()), (10, 10, 2));
/// assert_eq!(i.area_piezas(), Some(22));
/// # Ok::<(), datos::lector::ErrorLectura>(())
/// ```
pub fn leer(texto: &str) -> Result<Instancia2D, ErrorLectura> {
    let mut fichas = texto.split_ascii_whitespace();
    let mut siguiente = |que: &str| -> Result<i64, ErrorLectura> {
        let t = fichas
            .next()
            .ok_or_else(|| formato(format!("falta {que}")))?;
        t.parse::<i64>()
            .map_err(|_| formato(format!("{que} no es un entero: {t:?}")))
    };
    let positivo = |v: i64, que: &str| -> Result<u64, ErrorLectura> {
        u64::try_from(v)
            .ok()
            .filter(|&x| x >= 1)
            .ok_or_else(|| formato(format!("{que} debe ser ≥ 1 y es {v}")))
    };
    let m = positivo(siguiente("m")?, "m")?;
    let ancho = positivo(siguiente("W")?, "W")?;
    let alto_leido = siguiente("H")?;
    if alto_leido == -1 {
        return Err(formato(
            "H = -1 (strip packing): solo se admite bin packing",
        ));
    }
    let alto = positivo(alto_leido, "H")?;
    let mut piezas = Vec::new();
    for esperado in 1..=m {
        let id = positivo(siguiente("i")?, "i")?;
        if id != esperado {
            return Err(formato(format!(
                "se esperaba la pieza {esperado} y hay {id}"
            )));
        }
        let w = positivo(siguiente("w_i")?, "w_i")?;
        let h = positivo(siguiente("h_i")?, "h_i")?;
        let d = positivo(siguiente("d_i")?, "d_i")?;
        let b = positivo(siguiente("b_i")?, "b_i")?;
        let p = siguiente("p_i")?;
        let p = u64::try_from(p).map_err(|_| formato(format!("p_i negativo: {p}")))?;
        if b < d {
            return Err(formato(format!("pieza {id}: b_i = {b} < d_i = {d}")));
        }
        piezas.push(Pieza {
            id,
            ancho: w,
            alto: h,
            demanda_min: d,
            demanda_max: b,
            beneficio: p,
        });
    }
    if let Ok(extra) = siguiente("") {
        return Err(formato(format!(
            "sobra texto tras la última pieza: {extra}"
        )));
    }
    Ok(Instancia2D {
        ancho,
        alto,
        piezas,
    })
}

/// Escribe una instancia en formato `.ins2D`, legible por [`leer`].
///
/// # Examples
///
/// ```
/// use datos::lector::{escribir, leer};
/// let i = leer("1\n10 10\n1 3 4 1 1 0\n")?;
/// assert_eq!(leer(&escribir(&i))?, i);
/// # Ok::<(), datos::lector::ErrorLectura>(())
/// ```
#[must_use]
pub fn escribir(instancia: &Instancia2D) -> String {
    let mut s = format!(
        "{}\n{} {}\n",
        instancia.piezas.len(),
        instancia.ancho,
        instancia.alto
    );
    for p in &instancia.piezas {
        s.push_str(&format!(
            "{} {} {} {} {} {}\n",
            p.id, p.ancho, p.alto, p.demanda_min, p.demanda_max, p.beneficio
        ));
    }
    s
}

/// Carpeta de las instancias CLASS: la de [`VARIABLE_CARPETA`] si está
/// definida y, si no, `judge/datos/instancias/CLASS`, donde las deja
/// `descargar-class.sh`.
#[must_use]
pub fn carpeta_class() -> PathBuf {
    std::env::var_os(VARIABLE_CARPETA).map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("instancias/CLASS"),
        PathBuf::from,
    )
}

/// Lee todas las instancias `cl_*.ins2D` de una carpeta, ordenadas por nombre.
///
/// Los demás archivos de la carpeta se ignoran.
///
/// # Errors
///
/// [`ErrorLectura::FaltaCarpeta`] si la carpeta no existe;
/// [`ErrorLectura::Io`] si no se puede leer; [`ErrorLectura::EnArchivo`] si
/// algún archivo tiene un nombre o un contenido no válidos.
pub fn leer_carpeta(carpeta: &Path) -> Result<Vec<(NombreClass, Instancia2D)>, ErrorLectura> {
    if !carpeta.is_dir() {
        return Err(ErrorLectura::FaltaCarpeta(carpeta.to_path_buf()));
    }
    let io = |r: &Path, e: std::io::Error| ErrorLectura::Io(r.to_path_buf(), e.to_string());
    let mut rutas = Vec::new();
    for entrada in fs::read_dir(carpeta).map_err(|e| io(carpeta, e))? {
        let ruta = entrada.map_err(|e| io(carpeta, e))?.path();
        let es_instancia = ruta
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("cl_") && n.ends_with(".ins2D"));
        if es_instancia {
            rutas.push(ruta);
        }
    }
    rutas.sort();
    let mut salida = Vec::with_capacity(rutas.len());
    for ruta in rutas {
        let en = |e: ErrorLectura| ErrorLectura::EnArchivo(ruta.clone(), Box::new(e));
        let nombre = ruta
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| en(ErrorLectura::Nombre(ruta.display().to_string())))?;
        let nombre = NombreClass::leer(nombre).map_err(en)?;
        let texto = fs::read_to_string(&ruta).map_err(|e| io(&ruta, e))?;
        let instancia = leer(&texto).map_err(en)?;
        salida.push((nombre, instancia));
    }
    Ok(salida)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_una_instancia_class() {
        let t = "3\n100 100\n1 73 20 1 1 0\n2 84 31 1 1 0\n3 2 98 1 1 0\n";
        let i = leer(t).unwrap();
        assert_eq!(i.ancho, 100);
        assert_eq!(i.alto, 100);
        assert_eq!(i.piezas[2].ancho, 2);
        assert_eq!(i.piezas[2].alto, 98);
        assert_eq!(i.total_piezas(), Some(3));
        assert_eq!(i.area_piezas(), Some(73 * 20 + 84 * 31 + 2 * 98));
    }

    #[test]
    fn rechaza_formatos_rotos() {
        for t in [
            "",
            "0\n10 10\n",
            "1\n10 -1\n1 1 1 1 1 0\n",
            "1\n10 10\n1 1 1 1 1\n",
            "1\n10 10\n1 1 1 1 1 0 7\n",
            "1\n10 10\n2 1 1 1 1 0\n",
            "1\n10 10\n1 0 1 1 1 0\n",
            "1\n10 10\n1 1 1 2 1 0\n",
            "1\n10 10\n1 1 1 1 1 -3\n",
            "1\n10 x\n1 1 1 1 1 0\n",
        ] {
            assert!(leer(t).is_err(), "debería rechazar {t:?}");
        }
    }

    #[test]
    fn nombres() {
        let n = NombreClass::leer("cl_07_100_03.ins2D").unwrap();
        assert_eq!(
            n,
            NombreClass {
                clase: 7,
                n: 100,
                indice: 3
            }
        );
        assert_eq!(n.archivo(), "cl_07_100_03.ins2D");
        for m in [
            "cl_7_100_03.ins2D",
            "cl_07_100_03.txt",
            "x_07_100_03.ins2D",
            "cl_07_100.ins2D",
        ] {
            assert!(NombreClass::leer(m).is_err(), "{m}");
        }
    }

    #[test]
    fn carpeta_que_falta_da_un_error_claro() {
        let e = leer_carpeta(Path::new("/no/existe/retall")).unwrap_err();
        assert!(matches!(e, ErrorLectura::FaltaCarpeta(_)));
        assert!(e.to_string().contains("descargar-class.sh"));
    }
}
