//! Valores de referencia publicados, por grupo (clase, n) y variante.
//!
//! Los valores están en `judge/datos/referencias/*.tsv`, una fila por valor,
//! con su tipo, su publicación (versión, archivo y SHA-256 de la fuente) y la
//! tabla, fila y columna de donde salen. Ver `judge/datos/FUENTES.md`.
//!
//! El importador aplica SPEC.md §2.4: si la fuente publica medias,
//! U_g = media × 10, y falla si el resultado no es entero; el tipo de grupo es
//! «óptimo demostrado» si Opt = 10 o U_g = L_g, y si no «mejor conocida».

use std::collections::BTreeMap;
use std::fmt;

/// Texto de `referencias/libre-fija.tsv`.
pub const TSV_LIBRE_FIJA: &str = include_str!("../referencias/libre-fija.tsv");
/// Texto de `referencias/g2-fija.tsv`.
pub const TSV_G2_FIJA: &str = include_str!("../referencias/g2-fija.tsv");

/// Cabecera obligatoria de los TSV de referencias.
pub const CABECERA: &str = "variante\tclase\tn\tmagnitud\tforma\tpublicado\ttipo\topt\tpublicacion\tversion\tarchivo\tsha256\ttabla\tfila\tcolumna";

/// Variantes con valores de referencia publicados (SPEC.md §2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Variante {
    /// Corte libre, rotación fija.
    LibreFija,
    /// Guillotina de 2 etapas con recorte, rotación fija.
    G2Fija,
}

impl Variante {
    /// Nombre de la variante tal como aparece en los TSV.
    #[must_use]
    pub fn nombre(self) -> &'static str {
        match self {
            Self::LibreFija => "libre/fija",
            Self::G2Fija => "g2/fija",
        }
    }

    fn leer(s: &str) -> Option<Self> {
        [Self::LibreFija, Self::G2Fija]
            .into_iter()
            .find(|v| v.nombre() == s)
    }
}

/// Tipo de grupo (SPEC.md §2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoGrupo {
    /// Las 10 instancias del grupo tienen el óptimo demostrado.
    OptimoDemostrado,
    /// Al menos una instancia no está demostrada.
    MejorConocida,
}

/// Dónde está publicado un valor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fuente {
    /// Identificador de la publicación (ver `FUENTES.md`).
    pub publicacion: String,
    /// Versión usada (p. ej. «preprint arXiv 1909.06835v1»).
    pub version: String,
    /// Archivo de la fuente (fuera del repositorio).
    pub archivo: String,
    /// SHA-256 de ese archivo.
    pub sha256: String,
    /// Tabla.
    pub tabla: String,
    /// Fila de datos dentro de la tabla.
    pub fila: String,
    /// Columna.
    pub columna: String,
    /// Valor tal como está impreso.
    pub publicado: String,
}

/// Referencia de un grupo (clase, n) en una variante.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenciaGrupo {
    /// Variante.
    pub variante: Variante,
    /// Clase (1–10, numeración de SPEC.md §2.3).
    pub clase: u8,
    /// Número de piezas de cada instancia del grupo.
    pub n: u32,
    /// U_g: suma de las mejores soluciones del grupo (planchas).
    pub u_g: u64,
    /// L_g: suma de cotas inferiores, si se publica.
    pub l_g: Option<u64>,
    /// Instancias del grupo con el óptimo demostrado (0–10).
    pub opt: u8,
    /// Tipo de grupo.
    pub tipo: TipoGrupo,
    /// Fuente de U_g.
    pub fuente_u: Fuente,
    /// Fuente de L_g.
    pub fuente_l: Option<Fuente>,
}

/// Error al importar referencias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorReferencias(pub String);

impl fmt::Display for ErrorReferencias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "referencias no válidas: {}", self.0)
    }
}

impl std::error::Error for ErrorReferencias {}

fn error<T>(m: impl Into<String>) -> Result<T, ErrorReferencias> {
    Err(ErrorReferencias(m.into()))
}

/// Convierte una media publicada en decimal a la suma de 10 instancias.
///
/// # Errors
///
/// Si el texto no es un decimal no negativo o si media × 10 no es entero.
///
/// # Examples
///
/// ```
/// use datos::referencias::media_por_10;
/// assert_eq!(media_por_10("7.3")?, 73);
/// assert_eq!(media_por_10("14")?, 140);
/// assert!(media_por_10("14.75").is_err());
/// # Ok::<(), datos::referencias::ErrorReferencias>(())
/// ```
pub fn media_por_10(texto: &str) -> Result<u64, ErrorReferencias> {
    let (entera, frac) = texto.split_once('.').unwrap_or((texto, ""));
    let digitos = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if entera.is_empty()
        || !digitos(entera)
        || !digitos(frac)
        || (texto.contains('.') && frac.is_empty())
    {
        return error(format!("media no válida: {texto:?}"));
    }
    let frac = frac.trim_end_matches('0');
    if frac.len() > 1 {
        return error(format!("media × 10 no es entero: {texto}"));
    }
    let e: u64 = entera
        .parse()
        .or_else(|_| error(format!("media fuera de rango: {texto}")))?;
    let d: u64 = if frac.is_empty() {
        0
    } else {
        frac.parse()
            .or_else(|_| error(format!("media no válida: {texto}")))?
    };
    e.checked_mul(10)
        .and_then(|x| x.checked_add(d))
        .map_or_else(|| error(format!("media fuera de rango: {texto}")), Ok)
}

struct Fila<'a> {
    variante: Variante,
    clase: u8,
    n: u32,
    magnitud: &'a str,
    valor: u64,
    tipo: &'a str,
    opt: u8,
    fuente: Fuente,
}

fn leer_fila(linea: &str, num: usize) -> Result<Fila<'_>, ErrorReferencias> {
    let c: Vec<&str> = linea.split('\t').collect();
    let [
        variante,
        clase,
        n,
        magnitud,
        forma,
        publicado,
        tipo,
        opt,
        publicacion,
        version,
        archivo,
        sha256,
        tabla,
        fila,
        columna,
    ] = c.as_slice()
    else {
        return error(format!(
            "línea {num}: se esperaban 15 columnas y hay {}",
            c.len()
        ));
    };
    let en = |m: &str| ErrorReferencias(format!("línea {num}: {m}"));
    let variante = Variante::leer(variante).ok_or_else(|| en("variante desconocida"))?;
    let clase: u8 = clase.parse().map_err(|_| en("clase no válida"))?;
    let n: u32 = n.parse().map_err(|_| en("n no válido"))?;
    let opt: u8 = opt.parse().map_err(|_| en("opt no válido"))?;
    if !(1..=10).contains(&clase) || ![20, 40, 60, 80, 100].contains(&n) || opt > 10 {
        return Err(en("clase, n u opt fuera de rango"));
    }
    let valor = match *forma {
        "suma" => publicado.parse().map_err(|_| en("suma no entera"))?,
        "media" => media_por_10(publicado).map_err(|e| en(&e.0))?,
        _ => return Err(en("forma desconocida")),
    };
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(en("sha256 no válido"));
    }
    Ok(Fila {
        variante,
        clase,
        n,
        magnitud,
        valor,
        tipo,
        opt,
        fuente: Fuente {
            publicacion: (*publicacion).to_owned(),
            version: (*version).to_owned(),
            archivo: (*archivo).to_owned(),
            sha256: (*sha256).to_owned(),
            tabla: (*tabla).to_owned(),
            fila: (*fila).to_owned(),
            columna: (*columna).to_owned(),
            publicado: (*publicado).to_owned(),
        },
    })
}

/// Importa un TSV de referencias.
///
/// Cada grupo tiene exactamente un valor `U` y como mucho un valor `L`, con
/// el mismo `opt`. Comprueba L_g ≤ U_g, que si Opt = 10 entonces U_g = L_g
/// (cuando se publica L_g), y que el tipo anotado coincide con el que da
/// SPEC.md §2.4.
///
/// # Errors
///
/// [`ErrorReferencias`] si el texto no cumple el formato o las condiciones.
pub fn importar(texto: &str) -> Result<Vec<ReferenciaGrupo>, ErrorReferencias> {
    let mut lineas = texto.lines();
    if lineas.next() != Some(CABECERA) {
        return error("cabecera distinta de la esperada");
    }
    type Clave = (Variante, u8, u32);
    let mut us: BTreeMap<Clave, Fila<'_>> = BTreeMap::new();
    let mut ls: BTreeMap<Clave, Fila<'_>> = BTreeMap::new();
    for (i, linea) in lineas.enumerate() {
        let num = i + 2;
        if linea.is_empty() {
            return error(format!("línea {num} vacía"));
        }
        let f = leer_fila(linea, num)?;
        let clave = (f.variante, f.clase, f.n);
        let destino = match f.magnitud {
            "U" => &mut us,
            "L" => {
                if f.tipo != "cota inferior" {
                    return error(format!("línea {num}: L debe ser «cota inferior»"));
                }
                &mut ls
            }
            m => return error(format!("línea {num}: magnitud desconocida {m:?}")),
        };
        if destino.insert(clave, f).is_some() {
            return error(format!("línea {num}: valor repetido en el grupo"));
        }
    }
    if ls.keys().any(|k| !us.contains_key(k)) {
        return error("hay un L sin U en el mismo grupo");
    }
    let mut salida = Vec::with_capacity(us.len());
    for (clave, u) in us {
        let l = ls.remove(&clave);
        let (v, clase, n) = clave;
        let donde = format!("{} clase {clase} n {n}", v.nombre());
        if let Some(l) = &l {
            if l.opt != u.opt {
                return error(format!("{donde}: opt distinto en U y L"));
            }
            if l.valor > u.valor {
                return error(format!("{donde}: L_g > U_g"));
            }
            if u.opt == 10 && l.valor != u.valor {
                return error(format!("{donde}: Opt = 10 pero U_g ≠ L_g"));
            }
        }
        let l_g = l.as_ref().map(|l| l.valor);
        let tipo = if u.opt == 10 || l_g == Some(u.valor) {
            TipoGrupo::OptimoDemostrado
        } else {
            TipoGrupo::MejorConocida
        };
        let anotado = match tipo {
            TipoGrupo::OptimoDemostrado => "óptimo demostrado",
            TipoGrupo::MejorConocida => "mejor conocida",
        };
        if u.tipo != anotado {
            return error(format!(
                "{donde}: tipo anotado {:?}, debería ser {anotado:?}",
                u.tipo
            ));
        }
        salida.push(ReferenciaGrupo {
            variante: v,
            clase,
            n,
            u_g: u.valor,
            l_g,
            opt: u.opt,
            tipo,
            fuente_u: u.fuente,
            fuente_l: l.map(|l| l.fuente),
        });
    }
    Ok(salida)
}

/// Importa todas las referencias versionadas (libre/fija y g2/fija).
///
/// # Errors
///
/// [`ErrorReferencias`] si algún TSV no es válido.
///
/// # Examples
///
/// ```
/// let r = datos::referencias::todas()?;
/// assert_eq!(r.len(), 100);
/// # Ok::<(), datos::referencias::ErrorReferencias>(())
/// ```
pub fn todas() -> Result<Vec<ReferenciaGrupo>, ErrorReferencias> {
    let mut r = importar(TSV_LIBRE_FIJA)?;
    r.extend(importar(TSV_G2_FIJA)?);
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: &str = "0000000000000000000000000000000000000000000000000000000000000000";

    fn fila(var: &str, mag: &str, forma: &str, val: &str, tipo: &str, opt: &str) -> String {
        format!("{var}\t1\t20\t{mag}\t{forma}\t{val}\t{tipo}\t{opt}\tX\tv\ta.pdf\t{S}\t3\t1\tU")
    }

    #[test]
    fn media_no_entera_falla() {
        assert_eq!(media_por_10("7.30").unwrap(), 73);
        assert_eq!(media_por_10("0.5").unwrap(), 5);
        for m in ["7.35", "", ".5", "7.", "-1.0", "1e2", "a"] {
            assert!(media_por_10(m).is_err(), "{m}");
        }
        let t = format!(
            "{CABECERA}\n{}\n",
            fila("g2/fija", "U", "media", "7.35", "mejor conocida", "9")
        );
        assert!(importar(&t).is_err());
    }

    #[test]
    fn tipo_se_comprueba() {
        let bien = format!(
            "{CABECERA}\n{}\n{}\n",
            fila("libre/fija", "U", "suma", "71", "óptimo demostrado", "9"),
            fila("libre/fija", "L", "suma", "71", "cota inferior", "9")
        );
        let r = importar(&bien).unwrap();
        assert_eq!(r[0].tipo, TipoGrupo::OptimoDemostrado);
        assert_eq!(r[0].l_g, Some(71));
        let mal = format!(
            "{CABECERA}\n{}\n{}\n",
            fila("libre/fija", "U", "suma", "72", "óptimo demostrado", "9"),
            fila("libre/fija", "L", "suma", "71", "cota inferior", "9")
        );
        assert!(importar(&mal).is_err());
        let l_mayor = format!(
            "{CABECERA}\n{}\n{}\n",
            fila("libre/fija", "U", "suma", "70", "mejor conocida", "9"),
            fila("libre/fija", "L", "suma", "71", "cota inferior", "9")
        );
        assert!(importar(&l_mayor).is_err());
        let repetido = format!(
            "{CABECERA}\n{}\n{}\n",
            fila("g2/fija", "U", "media", "7.3", "óptimo demostrado", "10"),
            fila("g2/fija", "U", "media", "7.3", "óptimo demostrado", "10")
        );
        assert!(importar(&repetido).is_err());
    }

    #[test]
    fn cabecera_obligatoria() {
        assert!(importar("x\n").is_err());
        assert_eq!(importar(&format!("{CABECERA}\n")).unwrap(), vec![]);
    }
}
