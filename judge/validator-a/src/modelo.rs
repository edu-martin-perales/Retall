//! Conversión del JSON a pedido y solución con los errores de formato (`F`) de
//! FORMATO.md §2, §3 y §5.2. Aquí no se comprueba ninguna regla Rn: los rangos de las
//! reglas se comprueban en `reglas`.

use crate::json::Json;

pub struct Pedido {
    pub id: String,
    pub unidad: String,
    pub ancho: i64,
    pub alto: i64,
    pub m_izq: i64,
    pub m_der: i64,
    pub m_inf: i64,
    pub m_sup: i64,
    pub kerf: i64,
    pub corte: String,
    pub piezas: Vec<Pieza>,
}

pub struct Pieza {
    pub id: String,
    pub ancho: i64,
    pub alto: i64,
    pub cantidad: i64,
    pub giro90: bool,
}

pub struct Solucion {
    pub planchas: Vec<Plancha>,
    pub num: i64,
    pub den: i64,
}

pub struct Plancha {
    pub colocaciones: Vec<Colocacion>,
    pub arbol: Option<Nodo>,
}

pub struct Colocacion {
    pub pieza: String,
    pub x: i64,
    pub y: i64,
    pub girada: bool,
}

pub enum Nodo {
    Corte {
        horizontales: bool,
        hijos: Vec<Hijo>,
    },
    Pieza(i64),
    Desperdicio,
}

pub struct Hijo {
    pub desde: i64,
    pub hasta: i64,
    pub nodo: Nodo,
}

type R<T> = Result<T, String>;

struct Campos<'a> {
    ctx: String,
    pares: &'a [(String, Json)],
}

impl<'a> Campos<'a> {
    fn get(&self, k: &str) -> Option<&'a Json> {
        self.pares.iter().find(|(n, _)| n == k).map(|(_, v)| v)
    }

    fn req(&self, k: &str) -> R<&'a Json> {
        self.get(k)
            .ok_or_else(|| format!("{}: falta el campo \"{k}\"", self.ctx))
    }
}

fn tipo_incorrecto(j: &Json, ctx: &str, esperado: &str) -> String {
    match j {
        Json::Null => format!("{ctx}: null no es un valor válido"),
        Json::NumNoEntero => {
            format!("{ctx}: número con parte decimal, exponente o fuera de [-2^63, 2^63-1]")
        }
        otro => format!("{ctx}: se esperaba {esperado}, hay {}", otro.nombre_tipo()),
    }
}

fn objeto<'a>(j: &'a Json, ctx: &str, oblig: &[&str], opc: &[&str]) -> R<Campos<'a>> {
    let Json::Obj(pares) = j else {
        return Err(tipo_incorrecto(j, ctx, "un objeto"));
    };
    for (k, _) in pares {
        if !oblig.contains(&k.as_str()) && !opc.contains(&k.as_str()) {
            return Err(format!("{ctx}: campo desconocido \"{k}\""));
        }
    }
    for k in oblig {
        if !pares.iter().any(|(n, _)| n == k) {
            return Err(format!("{ctx}: falta el campo \"{k}\""));
        }
    }
    Ok(Campos {
        ctx: ctx.to_owned(),
        pares,
    })
}

fn entero(j: &Json, ctx: &str) -> R<i64> {
    match j {
        Json::Int(v) => Ok(*v),
        otro => Err(tipo_incorrecto(otro, ctx, "un entero")),
    }
}

fn cadena<'a>(j: &'a Json, ctx: &str) -> R<&'a str> {
    match j {
        Json::Str(s) => Ok(s),
        otro => Err(tipo_incorrecto(otro, ctx, "una cadena")),
    }
}

fn booleano(j: &Json, ctx: &str) -> R<bool> {
    match j {
        Json::Bool(b) => Ok(*b),
        otro => Err(tipo_incorrecto(otro, ctx, "un booleano")),
    }
}

fn array<'a>(j: &'a Json, ctx: &str) -> R<&'a [Json]> {
    match j {
        Json::Arr(v) => Ok(v),
        otro => Err(tipo_incorrecto(otro, ctx, "un array")),
    }
}

/// `^[A-Za-z0-9._-]{1,64}$`, byte a byte.
pub fn es_identificador(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn identificador(j: &Json, ctx: &str) -> R<String> {
    let s = cadena(j, ctx)?;
    if es_identificador(s) {
        Ok(s.to_owned())
    } else {
        Err(format!(
            "{ctx}: \"{s}\" no cumple el patrón de identificador ^[A-Za-z0-9._-]{{1,64}}$"
        ))
    }
}

pub fn leer_pedido(j: &Json) -> R<Pedido> {
    let c = objeto(
        j,
        "pedido",
        &[
            "formato", "id", "unidad", "plancha", "kerf", "corte", "piezas",
        ],
        &[],
    )?;
    let formato = cadena(c.req("formato")?, "pedido.formato")?;
    if formato != "retall-pedido/1" {
        return Err(format!(
            "pedido.formato es \"{formato}\", se esperaba \"retall-pedido/1\""
        ));
    }
    let id = identificador(c.req("id")?, "pedido.id")?;
    let unidad = cadena(c.req("unidad")?, "pedido.unidad")?.to_owned();

    let pl = objeto(
        c.req("plancha")?,
        "pedido.plancha",
        &["ancho", "alto"],
        &["margenes"],
    )?;
    let ancho = entero(pl.req("ancho")?, "pedido.plancha.ancho")?;
    let alto = entero(pl.req("alto")?, "pedido.plancha.alto")?;
    let (m_izq, m_der, m_inf, m_sup) = match pl.get("margenes") {
        None => (0, 0, 0, 0),
        Some(m) => {
            let ctx = "pedido.plancha.margenes";
            let m = objeto(
                m,
                ctx,
                &["izquierdo", "derecho", "inferior", "superior"],
                &[],
            )?;
            (
                entero(m.req("izquierdo")?, &format!("{ctx}.izquierdo"))?,
                entero(m.req("derecho")?, &format!("{ctx}.derecho"))?,
                entero(m.req("inferior")?, &format!("{ctx}.inferior"))?,
                entero(m.req("superior")?, &format!("{ctx}.superior"))?,
            )
        }
    };
    let kerf = entero(c.req("kerf")?, "pedido.kerf")?;
    let corte = cadena(c.req("corte")?, "pedido.corte")?.to_owned();

    let mut piezas = Vec::new();
    for (i, pj) in array(c.req("piezas")?, "pedido.piezas")?.iter().enumerate() {
        let ctx = format!("pedido.piezas[{i}]");
        let p = objeto(pj, &ctx, &["id", "ancho", "alto", "cantidad", "giro"], &[])?;
        let giro = cadena(p.req("giro")?, &format!("{ctx}.giro"))?;
        let giro90 = match giro {
            "fija" => false,
            "giro90" => true,
            otro => {
                return Err(format!(
                    "{ctx}.giro es \"{otro}\", se esperaba \"fija\" o \"giro90\""
                ));
            }
        };
        piezas.push(Pieza {
            id: identificador(p.req("id")?, &format!("{ctx}.id"))?,
            ancho: entero(p.req("ancho")?, &format!("{ctx}.ancho"))?,
            alto: entero(p.req("alto")?, &format!("{ctx}.alto"))?,
            cantidad: entero(p.req("cantidad")?, &format!("{ctx}.cantidad"))?,
            giro90,
        });
    }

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

/// `g2` indica si el pedido tiene `corte = "g2"` (si no, es `"libre"`: R5 ya se cumplió).
pub fn leer_solucion(j: &Json, id_pedido: &str, g2: bool) -> R<Solucion> {
    let c = objeto(
        j,
        "solucion",
        &["formato", "pedido", "planchas", "aprovechamiento"],
        &[],
    )?;
    let formato = cadena(c.req("formato")?, "solucion.formato")?;
    if formato != "retall-solucion/1" {
        return Err(format!(
            "solucion.formato es \"{formato}\", se esperaba \"retall-solucion/1\""
        ));
    }
    let pedido = identificador(c.req("pedido")?, "solucion.pedido")?;
    if pedido != id_pedido {
        return Err(format!(
            "solucion.pedido es \"{pedido}\" y el id del pedido es \"{id_pedido}\""
        ));
    }

    let mut planchas = Vec::new();
    for (k, pj) in array(c.req("planchas")?, "solucion.planchas")?
        .iter()
        .enumerate()
    {
        let ctx = format!("planchas[{k}]");
        let p = objeto(pj, &ctx, &["colocaciones"], &["arbol"])?;
        let mut colocaciones = Vec::new();
        for (i, cj) in array(p.req("colocaciones")?, &format!("{ctx}.colocaciones"))?
            .iter()
            .enumerate()
        {
            let cctx = format!("{ctx}.colocaciones[{i}]");
            let col = objeto(cj, &cctx, &["pieza", "x", "y", "girada"], &[])?;
            colocaciones.push(Colocacion {
                pieza: identificador(col.req("pieza")?, &format!("{cctx}.pieza"))?,
                x: entero(col.req("x")?, &format!("{cctx}.x"))?,
                y: entero(col.req("y")?, &format!("{cctx}.y"))?,
                girada: booleano(col.req("girada")?, &format!("{cctx}.girada"))?,
            });
        }
        let arbol = match p.get("arbol") {
            None => None,
            Some(_) if !g2 => {
                return Err(format!(
                    "{ctx}: \"arbol\" no está permitido con corte \"libre\""
                ));
            }
            Some(a) => Some(leer_nodo(a, &format!("{ctx}.arbol"), true)?.0),
        };
        planchas.push(Plancha {
            colocaciones,
            arbol,
        });
    }

    let a = objeto(
        c.req("aprovechamiento")?,
        "solucion.aprovechamiento",
        &["num", "den"],
        &[],
    )?;
    let num = entero(a.req("num")?, "solucion.aprovechamiento.num")?;
    let den = entero(a.req("den")?, "solucion.aprovechamiento.den")?;

    Ok(Solucion { planchas, num, den })
}

/// Devuelve el nodo y, si no es la raíz, su intervalo (`desde`, `hasta`).
fn leer_nodo(j: &Json, ctx: &str, raiz: bool) -> R<(Nodo, Option<(i64, i64)>)> {
    let Json::Obj(pares) = j else {
        return Err(tipo_incorrecto(j, ctx, "un nodo (objeto)"));
    };
    let tipo_j = pares
        .iter()
        .find(|(k, _)| k == "tipo")
        .map(|(_, v)| v)
        .ok_or_else(|| format!("{ctx}: falta el campo \"tipo\""))?;
    let tipo = cadena(tipo_j, &format!("{ctx}.tipo"))?;
    let mut oblig: Vec<&str> = match tipo {
        "corte" => vec!["tipo", "cortes", "hijos"],
        "pieza" => vec!["tipo", "colocacion"],
        "desperdicio" => vec!["tipo"],
        otro => {
            return Err(format!(
                "{ctx}.tipo es \"{otro}\", se esperaba \"corte\", \"pieza\" o \"desperdicio\""
            ));
        }
    };
    if raiz {
        if pares.iter().any(|(k, _)| k == "desde" || k == "hasta") {
            return Err(format!("{ctx}: la raíz no lleva \"desde\" ni \"hasta\""));
        }
    } else {
        oblig.extend(["desde", "hasta"]);
    }
    let c = objeto(j, ctx, &oblig, &[])?;

    let intervalo = if raiz {
        None
    } else {
        Some((
            entero(c.req("desde")?, &format!("{ctx}.desde"))?,
            entero(c.req("hasta")?, &format!("{ctx}.hasta"))?,
        ))
    };

    let nodo = match tipo {
        "corte" => {
            let horizontales = match cadena(c.req("cortes")?, &format!("{ctx}.cortes"))? {
                "horizontales" => true,
                "verticales" => false,
                otro => {
                    return Err(format!(
                        "{ctx}.cortes es \"{otro}\", se esperaba \"horizontales\" o \"verticales\""
                    ));
                }
            };
            let mut hijos = Vec::new();
            for (i, hj) in array(c.req("hijos")?, &format!("{ctx}.hijos"))?
                .iter()
                .enumerate()
            {
                let hctx = format!("{ctx}.hijos[{i}]");
                match leer_nodo(hj, &hctx, false)? {
                    (nodo, Some((desde, hasta))) => hijos.push(Hijo { desde, hasta, nodo }),
                    (_, None) => return Err(format!("{hctx}: faltan \"desde\" y \"hasta\"")),
                }
            }
            Nodo::Corte {
                horizontales,
                hijos,
            }
        }
        "pieza" => Nodo::Pieza(entero(c.req("colocacion")?, &format!("{ctx}.colocacion"))?),
        _ => Nodo::Desperdicio,
    };
    Ok((nodo, intervalo))
}
