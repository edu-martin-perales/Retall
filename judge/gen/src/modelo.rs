//! Modelo de pedido y solución (judge/FORMATO.md) y su conversión a JSON.

use serde_json::{Map, Value, json};

/// MAXMED de judge/REGLAS.md.
pub const MAXMED: i64 = 1_000_000;
/// MAXCANT de judge/REGLAS.md.
pub const MAXCANT: i64 = 100_000;
/// MAXPIEZAS de judge/REGLAS.md.
pub const MAXPIEZAS: i64 = 100_000;

/// Tipo de pieza del pedido.
#[derive(Clone, Debug)]
pub struct Pieza {
    /// Identificador.
    pub id: String,
    /// w_i.
    pub ancho: i64,
    /// h_i.
    pub alto: i64,
    /// q_i.
    pub cantidad: i64,
    /// g_i = giro90.
    pub giro90: bool,
}

/// Pedido.
#[derive(Clone, Debug)]
pub struct Pedido {
    /// Identificador del pedido.
    pub id: String,
    /// Etiqueta de la unidad.
    pub unidad: String,
    /// W.
    pub ancho: i64,
    /// H.
    pub alto: i64,
    /// [izquierdo, derecho, inferior, superior]; `None` = campo ausente.
    pub margenes: Option<[i64; 4]>,
    /// K.
    pub kerf: i64,
    /// T, como cadena.
    pub corte: String,
    /// Tipos de pieza.
    pub piezas: Vec<Pieza>,
}

impl Pedido {
    /// Márgenes efectivos.
    pub fn m(&self) -> [i64; 4] {
        self.margenes.unwrap_or([0; 4])
    }

    /// Área útil como [x0, x1, y0, y1].
    pub fn util(&self) -> [i64; 4] {
        let [i, d, inf, sup] = self.m();
        [i, self.ancho - d, inf, self.alto - sup]
    }

    /// Wu y Hu.
    pub fn wu_hu(&self) -> (i64, i64) {
        let [x0, x1, y0, y1] = self.util();
        (x1 - x0, y1 - y0)
    }

    /// ¿Es guillotina de 2 etapas?
    pub fn g2(&self) -> bool {
        self.corte == "g2"
    }

    /// Tipo por identificador.
    pub fn tipo(&self, id: &str) -> Option<&Pieza> {
        self.piezas.iter().find(|t| t.id == id)
    }
}

/// Colocación.
#[derive(Clone, Debug)]
pub struct Coloc {
    /// Identificador del tipo.
    pub pieza: String,
    /// x_p.
    pub x: i64,
    /// y_p.
    pub y: i64,
    /// r_p.
    pub girada: bool,
}

/// Nodo del árbol de corte.
#[derive(Clone, Debug)]
pub enum Nodo {
    /// Nodo interno.
    Corte {
        /// `true` = cortes horizontales.
        horizontales: bool,
        /// Hijos en orden.
        hijos: Vec<Hijo>,
    },
    /// Hoja «pieza» con su índice de colocación.
    Pieza(i64),
    /// Hoja «desperdicio».
    Desperdicio,
}

/// Hijo de un nodo interno, con su intervalo.
#[derive(Clone, Debug)]
pub struct Hijo {
    /// s_j.
    pub desde: i64,
    /// e_j.
    pub hasta: i64,
    /// Subárbol.
    pub nodo: Nodo,
}

/// Plancha de la solución.
#[derive(Clone, Debug)]
pub struct Plancha {
    /// Colocaciones.
    pub coloc: Vec<Coloc>,
    /// Árbol (solo g2).
    pub arbol: Option<Nodo>,
}

/// Solución.
#[derive(Clone, Debug)]
pub struct Solucion {
    /// `id` del pedido.
    pub pedido: String,
    /// Planchas.
    pub planchas: Vec<Plancha>,
    /// Numerador del aprovechamiento.
    pub num: i64,
    /// Denominador del aprovechamiento.
    pub den: i64,
}

/// Huella (a_p, b_p) de una colocación, si su tipo existe.
pub fn huella(p: &Pedido, c: &Coloc) -> Option<(i64, i64)> {
    let t = p.tipo(&c.pieza)?;
    Some(if c.girada {
        (t.alto, t.ancho)
    } else {
        (t.ancho, t.alto)
    })
}

/// Recalcula num y den a partir del pedido (R21).
pub fn recalcular(p: &Pedido, s: &mut Solucion) {
    let mut num: i128 = 0;
    for c in s.planchas.iter().flat_map(|k| &k.coloc) {
        if let Some((a, b)) = huella(p, c) {
            num += i128::from(a) * i128::from(b);
        }
    }
    let (wu, hu) = p.wu_hu();
    let den = s.planchas.len() as i128 * i128::from(wu) * i128::from(hu);
    s.num = i64::try_from(num).unwrap_or(i64::MAX);
    s.den = i64::try_from(den).unwrap_or(i64::MAX);
}

/// Tipo de un nodo visto al recorrer el árbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clase {
    /// Interno, con su orientación (`true` = horizontales).
    Interno(bool),
    /// Hoja «pieza».
    Pieza(i64),
    /// Hoja «desperdicio».
    Desperdicio,
}

/// Información de un nodo con su región calculada.
#[derive(Clone, Debug)]
pub struct Info {
    /// Índices de hijo desde la raíz.
    pub ruta: Vec<usize>,
    /// Profundidad (raíz = 1).
    pub prof: usize,
    /// Región [x0, x1, y0, y1].
    pub reg: [i64; 4],
    /// Orientación de los cortes del padre (`None` en la raíz).
    pub eje_padre: Option<bool>,
    /// Clase del nodo.
    pub clase: Clase,
}

/// Recorre el árbol en preorden calculando regiones.
pub fn recorrer(raiz: &Nodo, reg: [i64; 4]) -> Vec<Info> {
    let mut out = Vec::new();
    rec(raiz, reg, 1, &mut Vec::new(), None, &mut out);
    out
}

fn rec(
    n: &Nodo,
    reg: [i64; 4],
    prof: usize,
    ruta: &mut Vec<usize>,
    eje_padre: Option<bool>,
    out: &mut Vec<Info>,
) {
    let clase = match n {
        Nodo::Corte { horizontales, .. } => Clase::Interno(*horizontales),
        Nodo::Pieza(i) => Clase::Pieza(*i),
        Nodo::Desperdicio => Clase::Desperdicio,
    };
    out.push(Info {
        ruta: ruta.clone(),
        prof,
        reg,
        eje_padre,
        clase,
    });
    if let Nodo::Corte {
        horizontales,
        hijos,
    } = n
    {
        let [x0, x1, y0, y1] = reg;
        for (i, h) in hijos.iter().enumerate() {
            let r = if *horizontales {
                [x0, x1, h.desde, h.hasta]
            } else {
                [h.desde, h.hasta, y0, y1]
            };
            ruta.push(i);
            rec(&h.nodo, r, prof + 1, ruta, Some(*horizontales), out);
            ruta.pop();
        }
    }
}

/// Nodo mutable por ruta.
pub fn nodo_mut<'a>(raiz: &'a mut Nodo, ruta: &[usize]) -> Option<&'a mut Nodo> {
    let mut n = raiz;
    for &i in ruta {
        match n {
            Nodo::Corte { hijos, .. } => n = &mut hijos.get_mut(i)?.nodo,
            _ => return None,
        }
    }
    Some(n)
}

/// Pedido como JSON.
pub fn pedido_json(p: &Pedido) -> Value {
    let mut plancha = Map::new();
    plancha.insert("ancho".into(), p.ancho.into());
    plancha.insert("alto".into(), p.alto.into());
    if let Some([i, d, inf, sup]) = p.margenes {
        plancha.insert(
            "margenes".into(),
            json!({"izquierdo": i, "derecho": d, "inferior": inf, "superior": sup}),
        );
    }
    let piezas: Vec<Value> = p
        .piezas
        .iter()
        .map(|t| {
            json!({
                "id": t.id,
                "ancho": t.ancho,
                "alto": t.alto,
                "cantidad": t.cantidad,
                "giro": if t.giro90 { "giro90" } else { "fija" },
            })
        })
        .collect();
    json!({
        "formato": "retall-pedido/1",
        "id": p.id,
        "unidad": p.unidad,
        "plancha": Value::Object(plancha),
        "kerf": p.kerf,
        "corte": p.corte,
        "piezas": piezas,
    })
}

fn nodo_json(n: &Nodo, intervalo: Option<(i64, i64)>) -> Value {
    let mut m = Map::new();
    if let Some((d, h)) = intervalo {
        m.insert("desde".into(), d.into());
        m.insert("hasta".into(), h.into());
    }
    match n {
        Nodo::Corte {
            horizontales,
            hijos,
        } => {
            m.insert("tipo".into(), "corte".into());
            m.insert(
                "cortes".into(),
                if *horizontales {
                    "horizontales"
                } else {
                    "verticales"
                }
                .into(),
            );
            let hs: Vec<Value> = hijos
                .iter()
                .map(|h| nodo_json(&h.nodo, Some((h.desde, h.hasta))))
                .collect();
            m.insert("hijos".into(), hs.into());
        }
        Nodo::Pieza(i) => {
            m.insert("tipo".into(), "pieza".into());
            m.insert("colocacion".into(), (*i).into());
        }
        Nodo::Desperdicio => {
            m.insert("tipo".into(), "desperdicio".into());
        }
    }
    Value::Object(m)
}

/// Solución como JSON.
pub fn solucion_json(s: &Solucion) -> Value {
    let planchas: Vec<Value> = s
        .planchas
        .iter()
        .map(|k| {
            let mut m = Map::new();
            let cs: Vec<Value> = k
                .coloc
                .iter()
                .map(|c| json!({"pieza": c.pieza, "x": c.x, "y": c.y, "girada": c.girada}))
                .collect();
            m.insert("colocaciones".into(), cs.into());
            if let Some(a) = &k.arbol {
                m.insert("arbol".into(), nodo_json(a, None));
            }
            Value::Object(m)
        })
        .collect();
    json!({
        "formato": "retall-solucion/1",
        "pedido": s.pedido,
        "planchas": planchas,
        "aprovechamiento": {"num": s.num, "den": s.den},
    })
}
