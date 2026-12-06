//! Reglas R1–R22 de judge/REGLAS.md. Toda la aritmética se hace en i128
//! (FORMATO.md §5.4), donde ninguna suma ni producto de las reglas desborda.

use std::collections::{BTreeMap, HashMap};

use crate::formato::{ClaseNodo, Giro, Nodo, Pedido, Solucion};
use crate::{Codigo, Fallo};

const MAXMED: i128 = 1_000_000;
const MAXCANT: i128 = 100_000;
const MAXPIEZAS: i128 = 100_000;

fn r(n: u8, motivo: String) -> Fallo {
    Fallo {
        codigo: Codigo::R(n),
        motivo,
    }
}

/// Rectángulo semiabierto [x0, x1) × [y0, y1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rect {
    pub x0: i128,
    pub x1: i128,
    pub y0: i128,
    pub y1: i128,
}

/// Comprueba R1–R6 sobre el pedido.
///
/// # Errors
///
/// Devuelve la primera regla que falla.
pub fn reglas_pedido(p: &Pedido) -> Result<(), Fallo> {
    // R1
    if p.unidad.is_empty() {
        return Err(r(1, "la unidad está vacía".into()));
    }
    // R2
    let en = |v: i64, lo: i128, hi: i128| (lo..=hi).contains(&i128::from(v));
    let medidas = [
        ("ancho de la plancha", p.ancho),
        ("alto de la plancha", p.alto),
    ];
    for (que, v) in medidas {
        if !en(v, 1, MAXMED) {
            return Err(r(2, format!("{que} = {v} fuera de [1, MAXMED]")));
        }
    }
    for t in &p.piezas {
        for (que, v) in [("ancho", t.ancho), ("alto", t.alto)] {
            if !en(v, 1, MAXMED) {
                return Err(r(
                    2,
                    format!("{que} de {} = {v} fuera de [1, MAXMED]", t.id),
                ));
            }
        }
    }
    let ceros = [
        ("margen izquierdo", p.m_izq),
        ("margen derecho", p.m_der),
        ("margen inferior", p.m_inf),
        ("margen superior", p.m_sup),
        ("kerf", p.kerf),
    ];
    for (que, v) in ceros {
        if !en(v, 0, MAXMED) {
            return Err(r(2, format!("{que} = {v} fuera de [0, MAXMED]")));
        }
    }
    let mut total: i128 = 0;
    for t in &p.piezas {
        if !en(t.cantidad, 1, MAXCANT) {
            return Err(r(
                2,
                format!(
                    "cantidad de {} = {} fuera de [1, MAXCANT]",
                    t.id, t.cantidad
                ),
            ));
        }
        total = total.saturating_add(i128::from(t.cantidad));
    }
    if total > MAXPIEZAS {
        return Err(r(2, format!("suma de cantidades {total} > MAXPIEZAS")));
    }
    // R3
    let g = Geometria::de(p);
    if g.wu < 1 || g.hu < 1 {
        return Err(r(
            3,
            format!("área útil vacía: Wu = {}, Hu = {}", g.wu, g.hu),
        ));
    }
    // R4
    for t in &p.piezas {
        let (w, h) = (i128::from(t.ancho), i128::from(t.alto));
        let sin_girar = w <= g.wu && h <= g.hu;
        let girada = t.giro == Giro::Giro90 && h <= g.wu && w <= g.hu;
        if !sin_girar && !girada {
            return Err(r(4, format!("la pieza {} no cabe en el área útil", t.id)));
        }
    }
    // R5
    if p.corte != "libre" && p.corte != "g2" {
        return Err(r(5, "tipo de corte no admitido en la v1".into()));
    }
    // R6
    let mut vistos = HashMap::new();
    for t in &p.piezas {
        if vistos.insert(t.id.as_str(), ()).is_some() {
            return Err(r(6, format!("identificador de pieza repetido: {}", t.id)));
        }
    }
    Ok(())
}

/// Magnitudes de la plancha en i128.
struct Geometria {
    w: i128,
    h: i128,
    mi: i128,
    md: i128,
    minf: i128,
    msup: i128,
    k: i128,
    wu: i128,
    hu: i128,
}

impl Geometria {
    fn de(p: &Pedido) -> Self {
        let (w, h) = (i128::from(p.ancho), i128::from(p.alto));
        let (mi, md) = (i128::from(p.m_izq), i128::from(p.m_der));
        let (minf, msup) = (i128::from(p.m_inf), i128::from(p.m_sup));
        Self {
            w,
            h,
            mi,
            md,
            minf,
            msup,
            k: i128::from(p.kerf),
            wu: w - mi - md,
            hu: h - minf - msup,
        }
    }

    fn u(&self) -> Rect {
        Rect {
            x0: self.mi,
            x1: self.w - self.md,
            y0: self.minf,
            y1: self.h - self.msup,
        }
    }
}

/// Comprueba R7–R22 sobre una solución de un pedido que cumple R1–R6.
///
/// # Errors
///
/// Devuelve la regla de número más bajo que falla en cualquier plancha.
pub fn reglas_solucion(p: &Pedido, s: &Solucion) -> Result<(), Fallo> {
    let g = Geometria::de(p);
    let n = s.planchas.len();

    // R7
    if n == 0 {
        return Err(r(7, "la solución no tiene planchas".into()));
    }
    for (k, pl) in s.planchas.iter().enumerate() {
        if pl.colocaciones.is_empty() {
            return Err(r(7, format!("la plancha {k} no tiene colocaciones")));
        }
    }

    // R8
    let indice: HashMap<&str, usize> = p
        .piezas
        .iter()
        .enumerate()
        .map(|(i, t)| (t.id.as_str(), i))
        .collect();
    let mut tipos: Vec<Vec<usize>> = Vec::with_capacity(n);
    for (k, pl) in s.planchas.iter().enumerate() {
        let mut v = Vec::with_capacity(pl.colocaciones.len());
        for (j, c) in pl.colocaciones.iter().enumerate() {
            match indice.get(c.pieza.as_str()) {
                Some(&i) => v.push(i),
                None => {
                    return Err(r(
                        8,
                        format!("plancha {k}, colocación {j}: tipo {} inexistente", c.pieza),
                    ));
                }
            }
        }
        tipos.push(v);
    }

    // R9
    let mut cuenta = vec![0i128; p.piezas.len()];
    for &i in tipos.iter().flatten() {
        if let Some(c) = cuenta.get_mut(i) {
            *c = c.saturating_add(1);
        }
    }
    for (t, c) in p.piezas.iter().zip(&cuenta) {
        if *c != i128::from(t.cantidad) {
            return Err(r(
                9,
                format!("tipo {}: {c} colocaciones, se piden {}", t.id, t.cantidad),
            ));
        }
    }

    // R10
    for (k, pl) in s.planchas.iter().enumerate() {
        for (j, (c, &i)) in pl.colocaciones.iter().zip(&tipos[k]).enumerate() {
            if c.girada && p.piezas[i].giro == Giro::Fija {
                return Err(r(
                    10,
                    format!("plancha {k}, colocación {j}: tipo fijo {} girado", c.pieza),
                ));
            }
        }
    }

    // R11
    for (k, pl) in s.planchas.iter().enumerate() {
        for (j, c) in pl.colocaciones.iter().enumerate() {
            for (eje, v) in [("x", c.x), ("y", c.y)] {
                if !(0..=MAXMED).contains(&i128::from(v)) {
                    return Err(r(
                        11,
                        format!("plancha {k}, colocación {j}: {eje} = {v} fuera de [0, MAXMED]"),
                    ));
                }
            }
        }
    }

    // Huellas R_p.
    let huellas: Vec<Vec<Rect>> = s
        .planchas
        .iter()
        .zip(&tipos)
        .map(|(pl, ts)| {
            pl.colocaciones
                .iter()
                .zip(ts)
                .map(|(c, &i)| {
                    let t = &p.piezas[i];
                    let (w, h) = (i128::from(t.ancho), i128::from(t.alto));
                    let (a, b) = if c.girada { (h, w) } else { (w, h) };
                    let (x, y) = (i128::from(c.x), i128::from(c.y));
                    Rect {
                        x0: x,
                        x1: x + a,
                        y0: y,
                        y1: y + b,
                    }
                })
                .collect()
        })
        .collect();

    // R12
    let u = g.u();
    for (k, hs) in huellas.iter().enumerate() {
        for (j, h) in hs.iter().enumerate() {
            if h.x0 < u.x0 || h.x1 > u.x1 || h.y0 < u.y0 || h.y1 > u.y1 {
                return Err(r(
                    12,
                    format!("plancha {k}, colocación {j}: la huella sale del área útil"),
                ));
            }
        }
    }

    // R13 y R14
    for (regla, holgura) in [(13u8, 0i128), (14u8, g.k)] {
        for (k, hs) in huellas.iter().enumerate() {
            if let Some((a, b)) = primer_solape(hs, holgura) {
                let que = if regla == 13 {
                    "se solapan"
                } else {
                    "no están separadas por el kerf"
                };
                return Err(r(
                    regla,
                    format!("plancha {k}: las colocaciones {a} y {b} {que}"),
                ));
            }
        }
    }

    if p.corte == "g2" {
        reglas_g2(&g, s, &huellas)?;
    }

    // R21
    let num: i128 = huellas
        .iter()
        .flatten()
        .map(|h| (h.x1 - h.x0) * (h.y1 - h.y0))
        .sum();
    let n128 = i128::try_from(n).unwrap_or(i128::MAX);
    let den = n128.saturating_mul(g.wu).saturating_mul(g.hu);
    if i128::from(s.num) != num || i128::from(s.den) != den {
        return Err(r(
            21,
            format!(
                "aprovechamiento declarado {}/{}, debe ser {num}/{den}",
                s.num, s.den
            ),
        ));
    }

    // R22
    comprobar_r22(n128, num, g.wu.saturating_mul(g.hu))
}

/// R22: n ≥ ⌈num / (Wu × Hu)⌉. Si falla, es un fallo del juez.
pub(crate) fn comprobar_r22(n: i128, num: i128, area: i128) -> Result<(), Fallo> {
    let cota = if area > 0 && num >= 0 {
        num.saturating_add(area - 1) / area
    } else {
        i128::MAX
    };
    if n >= cota {
        Ok(())
    } else {
        Err(r(22, "fallo del juez".into()))
    }
}

/// Primer par (por orden de barrido) de huellas que no están separadas con
/// holgura `k`: se amplía cada huella en `k` hacia +x y +y y se buscan
/// interiores que se cortan. Barrido en x con un árbol de intervalos en y,
/// O(n log n). Las huellas tienen lados ≥ 1.
pub(crate) fn primer_solape(hs: &[Rect], k: i128) -> Option<(usize, usize)> {
    // (x, 0 = cierre / 1 = apertura, índice): los cierres van antes que las
    // aperturas en la misma x, porque tocarse está permitido.
    let mut eventos: Vec<(i128, u8, usize)> = Vec::with_capacity(hs.len().saturating_mul(2));
    for (i, h) in hs.iter().enumerate() {
        eventos.push((h.x0, 1, i));
        eventos.push((h.x1 + k, 0, i));
    }
    eventos.sort_unstable();
    // Intervalos activos en y, disjuntos dos a dos: inicio -> (fin, índice).
    let mut activos: BTreeMap<i128, (i128, usize)> = BTreeMap::new();
    for (_, clase, i) in eventos {
        let h = hs[i];
        let (y0, y1) = (h.y0, h.y1 + k);
        if clase == 0 {
            activos.remove(&y0);
            continue;
        }
        // Al ser disjuntos, el activo de mayor inicio < y1 es el de mayor fin
        // entre los candidatos: basta con mirarlo a él.
        if let Some((_, &(fin, j))) = activos.range(..y1).next_back()
            && fin > y0
        {
            return Some((j.min(i), j.max(i)));
        }
        activos.insert(y0, (y1, i));
    }
    None
}

/// Nodo del árbol con su contexto.
struct NodoPlano<'a> {
    nodo: &'a Nodo,
    prof: u32,
    region: Rect,
    /// Orientación de los cortes que crearon el nodo (`None` en la raíz).
    creado_por: Option<bool>,
}

fn aplanar<'a>(
    nodo: &'a Nodo,
    prof: u32,
    region: Rect,
    creado_por: Option<bool>,
    out: &mut Vec<NodoPlano<'a>>,
) {
    out.push(NodoPlano {
        nodo,
        prof,
        region,
        creado_por,
    });
    if let ClaseNodo::Corte {
        horizontales,
        hijos,
    } = &nodo.clase
    {
        for h in hijos {
            let Some((d, e)) = h.intervalo else { continue };
            let (d, e) = (i128::from(d), i128::from(e));
            let sub = if *horizontales {
                Rect {
                    y0: d,
                    y1: e,
                    ..region
                }
            } else {
                Rect {
                    x0: d,
                    x1: e,
                    ..region
                }
            };
            aplanar(h, prof.saturating_add(1), sub, Some(*horizontales), out);
        }
    }
}

fn reglas_g2(g: &Geometria, s: &Solucion, huellas: &[Vec<Rect>]) -> Result<(), Fallo> {
    // R15
    let mut arboles = Vec::with_capacity(s.planchas.len());
    for (k, pl) in s.planchas.iter().enumerate() {
        match &pl.arbol {
            Some(a) => arboles.push(a),
            None => return Err(r(15, format!("la plancha {k} no declara árbol de corte"))),
        }
    }
    let planos: Vec<Vec<NodoPlano<'_>>> = arboles
        .iter()
        .map(|a| {
            let mut v = Vec::new();
            aplanar(a, 1, g.u(), None, &mut v);
            v
        })
        .collect();

    // R16
    for (k, nodos) in planos.iter().enumerate() {
        for np in nodos {
            let ClaseNodo::Corte {
                horizontales,
                hijos,
            } = &np.nodo.clase
            else {
                continue;
            };
            let (ini, fin) = if *horizontales {
                (np.region.y0, np.region.y1)
            } else {
                (np.region.x0, np.region.x1)
            };
            let ints: Vec<(i128, i128)> = hijos
                .iter()
                .filter_map(|h| h.intervalo)
                .map(|(d, e)| (i128::from(d), i128::from(e)))
                .collect();
            let mal = |m: &str| {
                r(
                    16,
                    format!("plancha {k}, nodo de profundidad {}: {m}", np.prof),
                )
            };
            // En la raíz basta un hijo; en los demás nodos internos, dos.
            if ints.is_empty() {
                return Err(mal("nodo interno sin hijos"));
            }
            if np.prof != 1 && ints.len() < 2 {
                return Err(mal("menos de dos hijos"));
            }
            if ints.first().map(|x| x.0) != Some(ini) {
                return Err(mal("el primer hijo no empieza en el inicio de la región"));
            }
            // Sobrante final: f − K ≤ e_m ≤ f.
            if let Some(&(_, em)) = ints.last()
                && (em > fin || em < fin - g.k)
            {
                return Err(mal(
                    "el último hijo no acaba entre el fin de la región menos el kerf y el fin",
                ));
            }
            for (d, e) in &ints {
                if e <= d {
                    return Err(mal("hijo con hasta ≤ desde"));
                }
            }
            for par in ints.windows(2) {
                if let [a, b] = par
                    && b.0 != a.1 + g.k
                {
                    return Err(mal("la separación entre hijos no es el kerf"));
                }
            }
        }
    }

    // R17
    for (k, nodos) in planos.iter().enumerate() {
        for np in nodos {
            if let ClaseNodo::Corte { horizontales, .. } = &np.nodo.clase {
                let mal = (np.prof == 1 && !horizontales) || (np.prof == 2 && *horizontales);
                if mal {
                    return Err(r(
                        17,
                        format!(
                            "plancha {k}: nodo de profundidad {} con cortes en la orientación equivocada",
                            np.prof
                        ),
                    ));
                }
            }
        }
    }

    // R18
    for (k, nodos) in planos.iter().enumerate() {
        for np in nodos {
            if matches!(np.nodo.clase, ClaseNodo::Corte { .. }) && np.prof > 2 {
                return Err(r(
                    18,
                    format!("plancha {k}: nodo interno de profundidad {}", np.prof),
                ));
            }
        }
    }

    // R19 (solo hojas con índice válido)
    for (k, nodos) in planos.iter().enumerate() {
        let hs = &huellas[k];
        for np in nodos {
            let ClaseNodo::Pieza(idx) = np.nodo.clase else {
                continue;
            };
            let Some(h) = usize::try_from(idx).ok().and_then(|i| hs.get(i)) else {
                continue;
            };
            let z = np.region;
            let empieza = h.x0 == z.x0 && h.y0 == z.y0;
            let encaja = match np.creado_por {
                None => h.x1 == z.x1 && h.y1 == z.y1,
                Some(true) => h.y1 == z.y1 && h.x1 <= z.x1,
                Some(false) => h.x1 == z.x1 && h.y1 <= z.y1,
            };
            if !empieza || !encaja {
                return Err(r(
                    19,
                    format!("plancha {k}: la colocación {idx} no encaja en su hoja"),
                ));
            }
        }
    }

    // R20
    for (k, nodos) in planos.iter().enumerate() {
        let len = s.planchas[k].colocaciones.len();
        let mut refs = vec![0u32; len];
        for np in nodos {
            let ClaseNodo::Pieza(idx) = np.nodo.clase else {
                continue;
            };
            match usize::try_from(idx).ok().and_then(|i| refs.get_mut(i)) {
                Some(c) => *c = c.saturating_add(1),
                None => {
                    return Err(r(
                        20,
                        format!("plancha {k}: índice de colocación {idx} no válido"),
                    ));
                }
            }
        }
        if let Some(j) = refs.iter().position(|&c| c != 1) {
            return Err(r(
                20,
                format!(
                    "plancha {k}: la colocación {j} la referencian {} hojas",
                    refs[j]
                ),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fuerza_bruta(hs: &[Rect], k: i128) -> bool {
        for i in 0..hs.len() {
            for j in (i + 1)..hs.len() {
                let (p, q) = (hs[i], hs[j]);
                let sep =
                    p.x1 + k <= q.x0 || q.x1 + k <= p.x0 || p.y1 + k <= q.y0 || q.y1 + k <= p.y0;
                if !sep {
                    return true;
                }
            }
        }
        false
    }

    /// Generador congruencial lineal, determinista.
    struct Lcg(u64);
    impl Lcg {
        fn sig(&mut self, m: u64) -> i128 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            i128::from((self.0 >> 33) % m)
        }
    }

    #[test]
    fn barrido_igual_que_fuerza_bruta() {
        let mut g = Lcg(42);
        for caso in 0..20_000 {
            let n = usize::try_from(g.sig(7) + 1).unwrap();
            let lado = 3 + g.sig(20);
            let k = g.sig(3);
            let hs: Vec<Rect> = (0..n)
                .map(|_| {
                    let (x, y) = (g.sig(lado as u64), g.sig(lado as u64));
                    Rect {
                        x0: x,
                        x1: x + 1 + g.sig(4),
                        y0: y,
                        y1: y + 1 + g.sig(4),
                    }
                })
                .collect();
            assert_eq!(
                primer_solape(&hs, k).is_some(),
                fuerza_bruta(&hs, k),
                "caso {caso}: {hs:?} k={k}"
            );
        }
    }

    #[test]
    fn r22() {
        assert!(comprobar_r22(1, 100, 100).is_ok());
        assert!(comprobar_r22(2, 101, 100).is_ok());
        assert!(comprobar_r22(1, 0, 100).is_ok());
        assert_eq!(
            comprobar_r22(1, 101, 100).unwrap_err().codigo,
            Codigo::R(22)
        );
    }
}
