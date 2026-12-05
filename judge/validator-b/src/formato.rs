//! Lectura del pedido y de la solución según FORMATO.md §2 y §3.
//!
//! Todo lo que falla aquí es un error de formato (`F`). Los rangos de los
//! enteros no se comprueban aquí: son reglas (R2, R11, R16…).

use std::collections::BTreeMap;

use crate::json::Valor;

/// Giro permitido de un tipo de pieza (g_i).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Giro {
    /// `"fija"`.
    Fija,
    /// `"giro90"`.
    Giro90,
}

/// Tipo de pieza del pedido.
#[derive(Debug, Clone)]
pub struct TipoPieza {
    /// Identificador.
    pub id: String,
    /// w_i.
    pub ancho: i64,
    /// h_i.
    pub alto: i64,
    /// q_i.
    pub cantidad: i64,
    /// g_i.
    pub giro: Giro,
}

/// Pedido (entrada).
#[derive(Debug, Clone)]
pub struct Pedido {
    /// `id` del pedido.
    pub id: String,
    /// Etiqueta de la unidad.
    pub unidad: String,
    /// W.
    pub ancho: i64,
    /// H.
    pub alto: i64,
    /// mI.
    pub m_izq: i64,
    /// mD.
    pub m_der: i64,
    /// mInf.
    pub m_inf: i64,
    /// mSup.
    pub m_sup: i64,
    /// K.
    pub kerf: i64,
    /// T, tal cual (R5 comprueba el valor).
    pub corte: String,
    /// Tipos de pieza.
    pub piezas: Vec<TipoPieza>,
}

/// Colocación de una pieza.
#[derive(Debug, Clone)]
pub struct Colocacion {
    /// Identificador del tipo.
    pub pieza: String,
    /// x_p.
    pub x: i64,
    /// y_p.
    pub y: i64,
    /// r_p.
    pub girada: bool,
}

/// Contenido de un nodo del árbol de corte.
#[derive(Debug, Clone)]
pub enum ClaseNodo {
    /// Nodo interno.
    Corte {
        /// `true` si `cortes = "horizontales"`.
        horizontales: bool,
        /// Hijos en orden.
        hijos: Vec<Nodo>,
    },
    /// Hoja «pieza» con el índice de su colocación.
    Pieza(i64),
    /// Hoja «desperdicio».
    Desperdicio,
}

/// Nodo del árbol de corte.
#[derive(Debug, Clone)]
pub struct Nodo {
    /// `(desde, hasta)`; `None` solo en la raíz.
    pub intervalo: Option<(i64, i64)>,
    /// Tipo de nodo.
    pub clase: ClaseNodo,
}

/// Plancha de la solución.
#[derive(Debug, Clone)]
pub struct Plancha {
    /// Colocaciones.
    pub colocaciones: Vec<Colocacion>,
    /// Árbol de corte (solo `g2`).
    pub arbol: Option<Nodo>,
}

/// Solución (salida).
#[derive(Debug, Clone)]
pub struct Solucion {
    /// Planchas; n = longitud.
    pub planchas: Vec<Plancha>,
    /// Numerador declarado.
    pub num: i64,
    /// Denominador declarado.
    pub den: i64,
}

struct Campos {
    ctx: String,
    mapa: BTreeMap<String, Valor>,
}

impl Campos {
    fn de(v: Valor, ctx: &str) -> Result<Self, String> {
        match v {
            Valor::Objeto(c) => Ok(Self {
                ctx: ctx.to_string(),
                mapa: c.into_iter().collect(),
            }),
            _ => Err(format!("{ctx}: se esperaba un objeto")),
        }
    }

    fn tiene(&self, k: &str) -> bool {
        self.mapa.contains_key(k)
    }

    fn tomar(&mut self, k: &str) -> Result<Valor, String> {
        self.mapa
            .remove(k)
            .ok_or_else(|| format!("{}: falta el campo obligatorio `{k}`", self.ctx))
    }

    fn opcional(&mut self, k: &str) -> Option<Valor> {
        self.mapa.remove(k)
    }

    fn sub(&self, k: &str) -> String {
        format!("{}.{k}", self.ctx)
    }

    fn entero(&mut self, k: &str) -> Result<i64, String> {
        let ctx = self.sub(k);
        entero(self.tomar(k)?, &ctx)
    }

    fn texto(&mut self, k: &str) -> Result<String, String> {
        let ctx = self.sub(k);
        texto(self.tomar(k)?, &ctx)
    }

    fn identificador(&mut self, k: &str) -> Result<String, String> {
        let s = self.texto(k)?;
        if es_identificador(&s) {
            Ok(s)
        } else {
            Err(format!("{}: identificador no válido", self.sub(k)))
        }
    }

    fn lista(&mut self, k: &str) -> Result<Vec<Valor>, String> {
        match self.tomar(k)? {
            Valor::Lista(l) => Ok(l),
            _ => Err(format!("{}: se esperaba un array", self.sub(k))),
        }
    }

    fn terminar(self) -> Result<(), String> {
        match self.mapa.keys().next() {
            Some(k) => Err(format!("{}: campo desconocido `{k}`", self.ctx)),
            None => Ok(()),
        }
    }
}

fn entero(v: Valor, ctx: &str) -> Result<i64, String> {
    match v {
        Valor::Entero(n) => Ok(n),
        _ => Err(format!("{ctx}: se esperaba un entero")),
    }
}

fn texto(v: Valor, ctx: &str) -> Result<String, String> {
    match v {
        Valor::Texto(s) => Ok(s),
        _ => Err(format!("{ctx}: se esperaba una cadena")),
    }
}

/// `^[A-Za-z0-9._-]{1,64}$`, byte a byte.
#[must_use]
pub fn es_identificador(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}

/// Lee un pedido ya analizado como JSON.
///
/// # Errors
///
/// Devuelve el motivo del error de formato.
pub fn leer_pedido(v: Valor) -> Result<Pedido, String> {
    let mut c = Campos::de(v, "pedido")?;
    if c.texto("formato")? != "retall-pedido/1" {
        return Err("pedido.formato distinto de \"retall-pedido/1\"".into());
    }
    let id = c.identificador("id")?;
    let unidad = c.texto("unidad")?;

    let mut pl = Campos::de(c.tomar("plancha")?, "pedido.plancha")?;
    let ancho = pl.entero("ancho")?;
    let alto = pl.entero("alto")?;
    let (m_izq, m_der, m_inf, m_sup) = match pl.opcional("margenes") {
        None => (0, 0, 0, 0),
        Some(m) => {
            let mut m = Campos::de(m, "pedido.plancha.margenes")?;
            let r = (
                m.entero("izquierdo")?,
                m.entero("derecho")?,
                m.entero("inferior")?,
                m.entero("superior")?,
            );
            m.terminar()?;
            r
        }
    };
    pl.terminar()?;

    let kerf = c.entero("kerf")?;
    let corte = c.texto("corte")?;
    let mut piezas = Vec::new();
    for (i, p) in c.lista("piezas")?.into_iter().enumerate() {
        let mut p = Campos::de(p, &format!("pedido.piezas[{i}]"))?;
        let id = p.identificador("id")?;
        let ancho = p.entero("ancho")?;
        let alto = p.entero("alto")?;
        let cantidad = p.entero("cantidad")?;
        let giro = match p.texto("giro")?.as_str() {
            "fija" => Giro::Fija,
            "giro90" => Giro::Giro90,
            _ => return Err(format!("pedido.piezas[{i}].giro fuera de sus valores")),
        };
        p.terminar()?;
        piezas.push(TipoPieza {
            id,
            ancho,
            alto,
            cantidad,
            giro,
        });
    }
    c.terminar()?;
    Ok(Pedido {
        id,
        unidad,
        ancho,
        alto,
        m_izq,
        m_der,
        m_inf,
        m_sup,
        kerf,
        corte,
        piezas,
    })
}

/// Lee una solución ya analizada como JSON, para un pedido que cumple R1–R6.
///
/// # Errors
///
/// Devuelve el motivo del error de formato.
pub fn leer_solucion(v: Valor, pedido: &Pedido) -> Result<Solucion, String> {
    let g2 = pedido.corte == "g2";
    let mut c = Campos::de(v, "solucion")?;
    if c.texto("formato")? != "retall-solucion/1" {
        return Err("solucion.formato distinto de \"retall-solucion/1\"".into());
    }
    if c.identificador("pedido")? != pedido.id {
        return Err("solucion.pedido distinto del id del pedido".into());
    }
    let mut planchas = Vec::new();
    for (k, pl) in c.lista("planchas")?.into_iter().enumerate() {
        let ctx = format!("solucion.planchas[{k}]");
        let mut pl = Campos::de(pl, &ctx)?;
        let mut colocaciones = Vec::new();
        for (j, col) in pl.lista("colocaciones")?.into_iter().enumerate() {
            let mut col = Campos::de(col, &format!("{ctx}.colocaciones[{j}]"))?;
            let pieza = col.identificador("pieza")?;
            let x = col.entero("x")?;
            let y = col.entero("y")?;
            let girada = match col.tomar("girada")? {
                Valor::Booleano(b) => b,
                _ => {
                    return Err(format!(
                        "{ctx}.colocaciones[{j}].girada: se esperaba un booleano"
                    ));
                }
            };
            col.terminar()?;
            colocaciones.push(Colocacion {
                pieza,
                x,
                y,
                girada,
            });
        }
        let arbol = match pl.opcional("arbol") {
            None => None,
            Some(_) if !g2 => return Err(format!("{ctx}.arbol presente con corte \"libre\"")),
            Some(a) => Some(leer_nodo(a, true, &format!("{ctx}.arbol"))?),
        };
        pl.terminar()?;
        planchas.push(Plancha {
            colocaciones,
            arbol,
        });
    }
    let mut ap = Campos::de(c.tomar("aprovechamiento")?, "solucion.aprovechamiento")?;
    let num = ap.entero("num")?;
    let den = ap.entero("den")?;
    ap.terminar()?;
    c.terminar()?;
    Ok(Solucion { planchas, num, den })
}

fn leer_nodo(v: Valor, raiz: bool, ctx: &str) -> Result<Nodo, String> {
    let mut c = Campos::de(v, ctx)?;
    let intervalo = if raiz {
        if c.tiene("desde") || c.tiene("hasta") {
            return Err(format!("{ctx}: la raíz no lleva `desde` ni `hasta`"));
        }
        None
    } else {
        Some((c.entero("desde")?, c.entero("hasta")?))
    };
    let clase = match c.texto("tipo")?.as_str() {
        "corte" => {
            let horizontales = match c.texto("cortes")?.as_str() {
                "horizontales" => true,
                "verticales" => false,
                _ => return Err(format!("{ctx}.cortes fuera de sus valores")),
            };
            let mut hijos = Vec::new();
            for (i, h) in c.lista("hijos")?.into_iter().enumerate() {
                hijos.push(leer_nodo(h, false, &format!("{ctx}.hijos[{i}]"))?);
            }
            ClaseNodo::Corte {
                horizontales,
                hijos,
            }
        }
        "pieza" => ClaseNodo::Pieza(c.entero("colocacion")?),
        "desperdicio" => ClaseNodo::Desperdicio,
        _ => return Err(format!("{ctx}.tipo fuera de sus valores")),
    };
    c.terminar()?;
    Ok(Nodo { intervalo, clase })
}
