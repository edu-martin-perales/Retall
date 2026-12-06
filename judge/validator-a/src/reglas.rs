//! Reglas R1–R22 de judge/REGLAS.md. Toda la aritmética en i128 (FORMATO.md §5.4):
//! los operandos son i64, así que ninguna suma ni producto de dos o tres de ellos desborda.

use crate::Fallo;
use crate::modelo::{Colocacion, Nodo, Pedido, Pieza, Solucion};
use std::collections::{BTreeMap, BTreeSet};

pub const MAXMED: i128 = 1_000_000;
pub const MAXCANT: i128 = 100_000;
pub const MAXPIEZAS: i128 = 100_000;

/// Rectángulo [x0, x1] × [y0, y1].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rect {
    x0: i128,
    x1: i128,
    y0: i128,
    y1: i128,
}

impl Rect {
    fn area(&self) -> i128 {
        (self.x1 - self.x0) * (self.y1 - self.y0)
    }
}

impl std::fmt::Display for Rect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{},{}]x[{},{}]", self.x0, self.x1, self.y0, self.y1)
    }
}

struct Geo {
    k: i128,
    wu: i128,
    hu: i128,
    u: Rect,
}

fn geo(p: &Pedido) -> Geo {
    let (w, h) = (i128::from(p.ancho), i128::from(p.alto));
    let (mi, md) = (i128::from(p.m_izq), i128::from(p.m_der));
    let (minf, msup) = (i128::from(p.m_inf), i128::from(p.m_sup));
    Geo {
        k: i128::from(p.kerf),
        wu: w - mi - md,
        hu: h - minf - msup,
        u: Rect {
            x0: mi,
            x1: w - md,
            y0: minf,
            y1: h - msup,
        },
    }
}

fn en(v: i64, lo: i128, hi: i128) -> bool {
    (lo..=hi).contains(&i128::from(v))
}

/// R1–R6, en orden.
pub(crate) fn pedido(p: &Pedido) -> Result<(), Fallo> {
    // R1
    if p.unidad.is_empty() {
        return Err(Fallo::r(1, "la unidad está vacía"));
    }

    // R2
    let medidas = [
        ("plancha.ancho", p.ancho, 1),
        ("plancha.alto", p.alto, 1),
        ("margenes.izquierdo", p.m_izq, 0),
        ("margenes.derecho", p.m_der, 0),
        ("margenes.inferior", p.m_inf, 0),
        ("margenes.superior", p.m_sup, 0),
        ("kerf", p.kerf, 0),
    ];
    for (nombre, v, lo) in medidas {
        if !en(v, lo, MAXMED) {
            return Err(Fallo::r(
                2,
                format!("{nombre} = {v} fuera de [{lo}, {MAXMED}]"),
            ));
        }
    }
    let mut total: i128 = 0;
    for pz in &p.piezas {
        for (nombre, v) in [("ancho", pz.ancho), ("alto", pz.alto)] {
            if !en(v, 1, MAXMED) {
                return Err(Fallo::r(
                    2,
                    format!("pieza {}: {nombre} = {v} fuera de [1, {MAXMED}]", pz.id),
                ));
            }
        }
        if !en(pz.cantidad, 1, MAXCANT) {
            return Err(Fallo::r(
                2,
                format!(
                    "pieza {}: cantidad = {} fuera de [1, {MAXCANT}]",
                    pz.id, pz.cantidad
                ),
            ));
        }
        total += i128::from(pz.cantidad);
    }
    if total > MAXPIEZAS {
        return Err(Fallo::r(
            2,
            format!("suma de cantidades = {total} > {MAXPIEZAS}"),
        ));
    }

    // R3
    let g = geo(p);
    if g.wu < 1 || g.hu < 1 {
        return Err(Fallo::r(
            3,
            format!("área útil vacía: Wu = {}, Hu = {}", g.wu, g.hu),
        ));
    }

    // R4
    for pz in &p.piezas {
        let (w, h) = (i128::from(pz.ancho), i128::from(pz.alto));
        let normal = w <= g.wu && h <= g.hu;
        let girada = pz.giro90 && h <= g.wu && w <= g.hu;
        if !normal && !girada {
            return Err(Fallo::r(
                4,
                format!(
                    "la pieza {} ({}x{}) no cabe en el área útil {}x{}",
                    pz.id, w, h, g.wu, g.hu
                ),
            ));
        }
    }

    // R5
    if p.corte != "libre" && p.corte != "g2" {
        return Err(Fallo::r(
            5,
            format!("corte \"{}\" no admitido en la v1", p.corte),
        ));
    }

    // R6
    let mut ids = BTreeSet::new();
    for pz in &p.piezas {
        if !ids.insert(pz.id.as_str()) {
            return Err(Fallo::r(6, format!("id de pieza repetido \"{}\"", pz.id)));
        }
    }
    Ok(())
}

fn huella(c: &Colocacion, pz: &Pieza) -> Rect {
    let (w, h) = (i128::from(pz.ancho), i128::from(pz.alto));
    let (a, b) = if c.girada { (h, w) } else { (w, h) };
    let (x, y) = (i128::from(c.x), i128::from(c.y));
    Rect {
        x0: x,
        x1: x + a,
        y0: y,
        y1: y + b,
    }
}

/// Primer par (por barrido en x) de huellas que no están separadas con `sep`.
fn primer_par_no_separado(h: &[Rect], sep: i128) -> Option<(usize, usize)> {
    let mut orden: Vec<usize> = (0..h.len()).collect();
    orden.sort_by_key(|&i| (h[i].x0, i));
    for (pos, &i) in orden.iter().enumerate() {
        for &j in &orden[pos + 1..] {
            // x0_j ≥ x0_i: si x0_j ≥ x1_i + sep, este y todos los siguientes están
            // separados en x.
            if h[j].x0 >= h[i].x1 + sep {
                break;
            }
            let sep_x = h[i].x1 + sep <= h[j].x0 || h[j].x1 + sep <= h[i].x0;
            let sep_y = h[i].y1 + sep <= h[j].y0 || h[j].y1 + sep <= h[i].y0;
            if !sep_x && !sep_y {
                return Some((i.min(j), i.max(j)));
            }
        }
    }
    None
}

/// Nodo del árbol con su contexto calculado.
struct Info<'a> {
    nodo: &'a Nodo,
    prof: u32,
    region: Rect,
    /// `Some(true)` si lo crearon cortes horizontales; `None` para la raíz.
    eje_padre: Option<bool>,
    ruta: String,
}

fn recorrer<'a>(
    nodo: &'a Nodo,
    prof: u32,
    region: Rect,
    eje_padre: Option<bool>,
    ruta: String,
    out: &mut Vec<Info<'a>>,
) {
    out.push(Info {
        nodo,
        prof,
        region,
        eje_padre,
        ruta: ruta.clone(),
    });
    if let Nodo::Corte {
        horizontales,
        hijos,
    } = nodo
    {
        for (i, h) in hijos.iter().enumerate() {
            let (d, e) = (i128::from(h.desde), i128::from(h.hasta));
            let r = if *horizontales {
                Rect {
                    x0: region.x0,
                    x1: region.x1,
                    y0: d,
                    y1: e,
                }
            } else {
                Rect {
                    x0: d,
                    x1: e,
                    y0: region.y0,
                    y1: region.y1,
                }
            };
            recorrer(
                &h.nodo,
                prof + 1,
                r,
                Some(*horizontales),
                format!("{ruta}.hijos[{i}]"),
                out,
            );
        }
    }
}

/// R22: n ≥ ⌈num / (Wu × Hu)⌉, es decir, n × Wu × Hu ≥ num.
pub fn r22(n: i128, num: i128, wu: i128, hu: i128) -> Result<(), Fallo> {
    if n * wu * hu >= num {
        Ok(())
    } else {
        Err(Fallo::r(22, "fallo del juez"))
    }
}

/// R7–R22, en orden; cada regla sobre todas las planchas antes de pasar a la siguiente.
/// Requiere que el pedido cumpla R1–R6.
pub(crate) fn solucion(p: &Pedido, s: &Solucion) -> Result<(), Fallo> {
    let g = geo(p);
    let tipos: BTreeMap<&str, &Pieza> = p.piezas.iter().map(|pz| (pz.id.as_str(), pz)).collect();
    let colocaciones = || {
        s.planchas.iter().enumerate().flat_map(|(k, pl)| {
            pl.colocaciones
                .iter()
                .enumerate()
                .map(move |(i, c)| (k, i, c))
        })
    };

    // R7
    if s.planchas.is_empty() {
        return Err(Fallo::r(7, "la solución no declara ninguna plancha"));
    }
    for (k, pl) in s.planchas.iter().enumerate() {
        if pl.colocaciones.is_empty() {
            return Err(Fallo::r(7, format!("la plancha {k} no tiene colocaciones")));
        }
    }

    // R8
    for (k, i, c) in colocaciones() {
        if !tipos.contains_key(c.pieza.as_str()) {
            return Err(Fallo::r(
                8,
                format!(
                    "planchas[{k}].colocaciones[{i}]: la pieza \"{}\" no existe en el pedido",
                    c.pieza
                ),
            ));
        }
    }

    // R9
    let mut cuenta: BTreeMap<&str, i128> = BTreeMap::new();
    for (_, _, c) in colocaciones() {
        *cuenta.entry(c.pieza.as_str()).or_insert(0) += 1;
    }
    for pz in &p.piezas {
        let n = cuenta.get(pz.id.as_str()).copied().unwrap_or(0);
        if n != i128::from(pz.cantidad) {
            return Err(Fallo::r(
                9,
                format!(
                    "pieza {}: {n} colocaciones, se piden {}",
                    pz.id, pz.cantidad
                ),
            ));
        }
    }

    // Tipo de cada colocación (todas existen por R8).
    let mut tipo_de: Vec<Vec<&Pieza>> = Vec::with_capacity(s.planchas.len());
    for pl in &s.planchas {
        let mut v = Vec::with_capacity(pl.colocaciones.len());
        for c in &pl.colocaciones {
            match tipos.get(c.pieza.as_str()) {
                Some(pz) => v.push(*pz),
                None => return Err(Fallo::r(8, format!("pieza \"{}\" inexistente", c.pieza))),
            }
        }
        tipo_de.push(v);
    }

    // R10
    for (k, i, c) in colocaciones() {
        if c.girada && !tipo_de[k][i].giro90 {
            return Err(Fallo::r(
                10,
                format!(
                    "planchas[{k}].colocaciones[{i}]: la pieza {} es fija y está girada",
                    c.pieza
                ),
            ));
        }
    }

    // R11
    for (k, i, c) in colocaciones() {
        if !en(c.x, 0, MAXMED) || !en(c.y, 0, MAXMED) {
            return Err(Fallo::r(
                11,
                format!(
                    "planchas[{k}].colocaciones[{i}]: posición ({}, {}) fuera de [0, {MAXMED}]",
                    c.x, c.y
                ),
            ));
        }
    }

    let huellas: Vec<Vec<Rect>> = s
        .planchas
        .iter()
        .zip(&tipo_de)
        .map(|(pl, ts)| {
            pl.colocaciones
                .iter()
                .zip(ts)
                .map(|(c, pz)| huella(c, pz))
                .collect()
        })
        .collect();

    // R12
    for (k, hs) in huellas.iter().enumerate() {
        for (i, h) in hs.iter().enumerate() {
            if h.x0 < g.u.x0 || h.x1 > g.u.x1 || h.y0 < g.u.y0 || h.y1 > g.u.y1 {
                return Err(Fallo::r(
                    12,
                    format!(
                        "planchas[{k}].colocaciones[{i}]: huella {h} fuera del área útil {}",
                        g.u
                    ),
                ));
            }
        }
    }

    // R13
    for (k, hs) in huellas.iter().enumerate() {
        if let Some((i, j)) = primer_par_no_separado(hs, 0) {
            return Err(Fallo::r(
                13,
                format!(
                    "plancha {k}: las colocaciones {i} {} y {j} {} se solapan",
                    hs[i], hs[j]
                ),
            ));
        }
    }

    // R14
    for (k, hs) in huellas.iter().enumerate() {
        if let Some((i, j)) = primer_par_no_separado(hs, g.k) {
            return Err(Fallo::r(
                14,
                format!(
                    "plancha {k}: las colocaciones {i} {} y {j} {} no están separadas con kerf {}",
                    hs[i], hs[j], g.k
                ),
            ));
        }
    }

    if p.corte == "g2" {
        guillotina_g2(s, &g, &huellas)?;
    }

    // R21
    let num: i128 = huellas.iter().flatten().map(Rect::area).sum();
    let n = s.planchas.len() as i128;
    let den = n * g.wu * g.hu;
    if i128::from(s.num) != num || i128::from(s.den) != den {
        return Err(Fallo::r(
            21,
            format!(
                "aprovechamiento declarado {}/{}, el exacto sin simplificar es {num}/{den}",
                s.num, s.den
            ),
        ));
    }

    // R22
    r22(n, num, g.wu, g.hu)
}

/// R15–R20.
fn guillotina_g2(s: &Solucion, g: &Geo, huellas: &[Vec<Rect>]) -> Result<(), Fallo> {
    // R15
    let mut arboles = Vec::with_capacity(s.planchas.len());
    for (k, pl) in s.planchas.iter().enumerate() {
        match &pl.arbol {
            Some(a) => arboles.push(a),
            None => {
                return Err(Fallo::r(
                    15,
                    format!("la plancha {k} no declara árbol de corte"),
                ));
            }
        }
    }
    let infos: Vec<Vec<Info<'_>>> = arboles
        .iter()
        .enumerate()
        .map(|(k, a)| {
            let mut v = Vec::new();
            recorrer(a, 1, g.u, None, format!("planchas[{k}].arbol"), &mut v);
            v
        })
        .collect();

    // R16
    for info in infos.iter().flatten() {
        let Nodo::Corte {
            horizontales,
            hijos,
        } = info.nodo
        else {
            continue;
        };
        let r = info.region;
        let (ini, fin) = if *horizontales {
            (r.y0, r.y1)
        } else {
            (r.x0, r.x1)
        };
        let fallo = |m: String| Err(Fallo::r(16, format!("{}: {m}", info.ruta)));
        let (Some(primero), Some(ultimo)) = (hijos.first(), hijos.last()) else {
            return fallo("nodo interno sin hijos".into());
        };
        // En la raíz basta un hijo; en los demás nodos internos, dos.
        let minimo = if info.prof == 1 { 1 } else { 2 };
        if hijos.len() < minimo {
            return fallo(format!(
                "{} hijo(s); se exigen al menos {minimo}",
                hijos.len()
            ));
        }
        if i128::from(primero.desde) != ini {
            return fallo(format!(
                "el primer hijo empieza en {} y la región en {ini}",
                primero.desde
            ));
        }
        // Sobrante final: f − K ≤ e_m ≤ f.
        let em = i128::from(ultimo.hasta);
        if em > fin || em < fin - g.k {
            return fallo(format!(
                "el último hijo acaba en {}; debe acabar entre {} y {fin}",
                ultimo.hasta,
                fin - g.k
            ));
        }
        for (j, h) in hijos.iter().enumerate() {
            if h.hasta <= h.desde {
                return fallo(format!("hijo {j}: hasta {} ≤ desde {}", h.hasta, h.desde));
            }
        }
        for (j, par) in hijos.windows(2).enumerate() {
            let esperado = i128::from(par[0].hasta) + g.k;
            if i128::from(par[1].desde) != esperado {
                return fallo(format!(
                    "hijo {}: empieza en {}, se esperaba {} + K = {esperado}",
                    j + 1,
                    par[1].desde,
                    par[0].hasta
                ));
            }
        }
    }

    // R17
    for info in infos.iter().flatten() {
        if let Nodo::Corte { horizontales, .. } = info.nodo {
            let mal = match info.prof {
                1 => !*horizontales,
                2 => *horizontales,
                _ => false,
            };
            if mal {
                return Err(Fallo::r(
                    17,
                    format!(
                        "{}: nodo de profundidad {} con cortes {}",
                        info.ruta,
                        info.prof,
                        if *horizontales {
                            "horizontales"
                        } else {
                            "verticales"
                        }
                    ),
                ));
            }
        }
    }

    // R18
    for info in infos.iter().flatten() {
        if matches!(info.nodo, Nodo::Corte { .. }) && info.prof > 2 {
            return Err(Fallo::r(
                18,
                format!("{}: nodo interno a profundidad {}", info.ruta, info.prof),
            ));
        }
    }

    // R19 (solo hojas «pieza» con índice válido)
    for (k, lista) in infos.iter().enumerate() {
        for info in lista {
            let Nodo::Pieza(idx) = info.nodo else {
                continue;
            };
            let Some(h) = usize::try_from(*idx).ok().and_then(|i| huellas[k].get(i)) else {
                continue;
            };
            let r = info.region;
            let ok = match info.eje_padre {
                None => *h == r,
                Some(horizontales) => {
                    let inicio = h.x0 == r.x0 && h.y0 == r.y0;
                    if horizontales {
                        inicio && h.y1 == r.y1 && h.x1 <= r.x1
                    } else {
                        inicio && h.x1 == r.x1 && h.y1 <= r.y1
                    }
                }
            };
            if !ok {
                return Err(Fallo::r(
                    19,
                    format!(
                        "{}: la huella {h} de la colocación {idx} no encaja en la hoja {r}",
                        info.ruta
                    ),
                ));
            }
        }
    }

    // R20
    for (k, lista) in infos.iter().enumerate() {
        let n = huellas[k].len();
        let mut refs = vec![0usize; n];
        for info in lista {
            let Nodo::Pieza(idx) = info.nodo else {
                continue;
            };
            match usize::try_from(*idx).ok().filter(|&i| i < n) {
                Some(i) => refs[i] += 1,
                None => {
                    return Err(Fallo::r(
                        20,
                        format!(
                            "{}: índice de colocación {idx} fuera de [0, {n})",
                            info.ruta
                        ),
                    ));
                }
            }
        }
        if let Some((i, &c)) = refs.iter().enumerate().find(|&(_, &c)| c != 1) {
            return Err(Fallo::r(
                20,
                format!("planchas[{k}].colocaciones[{i}]: referenciada por {c} hojas"),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r22_cota_de_area() {
        assert!(r22(1, 100, 10, 10).is_ok());
        assert!(r22(2, 101, 10, 10).is_ok());
        let e = r22(1, 101, 10, 10).unwrap_err();
        assert_eq!(e.codigo, crate::Codigo::R(22));
        assert_eq!(e.motivo, "fallo del juez");
    }

    #[test]
    fn barrido_detecta_solape_tras_pieza_larga() {
        let r = |x0, x1, y0, y1| Rect { x0, x1, y0, y1 };
        // La primera es larga; la tercera solapa con ella aunque la segunda no.
        let h = [r(0, 100, 0, 1), r(1, 2, 5, 6), r(50, 51, 0, 1)];
        assert_eq!(primer_par_no_separado(&h, 0), Some((0, 2)));
        let h = [r(0, 10, 0, 10), r(10, 20, 0, 10)];
        assert_eq!(primer_par_no_separado(&h, 0), None);
        assert_eq!(primer_par_no_separado(&h, 1), Some((0, 1)));
    }
}
