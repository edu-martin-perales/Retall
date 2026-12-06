//! Construcción de pares pedido/solución válidos.
//!
//! Se construye primero la disposición (árbol de cortes o colocaciones
//! libres) y después se deriva el pedido de las piezas colocadas, así que la
//! solución es válida por construcción.

use std::collections::BTreeMap;

use crate::azar::Azar;
use crate::modelo::{Coloc, Hijo, MAXMED, Nodo, Pedido, Pieza, Plancha, Solucion, recalcular};

/// Huella colocada: posición y tamaño.
#[derive(Clone, Copy, Debug)]
struct Huella {
    x: i64,
    y: i64,
    a: i64,
    b: i64,
}

/// Parámetros de la base.
pub struct Params<'a> {
    /// Corte g2 (si no, libre).
    pub g2: bool,
    /// Kerf mínimo (0 o 1).
    pub kerf_min: i64,
    /// Orientación de los cortes por profundidad (`true` = horizontales).
    /// Su longitud es la profundidad máxima de un nodo interno.
    pub orient: &'a [bool],
}

/// Divide `[ini, fin]` en m ≥ 2 intervalos separados por `k` (R16).
pub fn particion(az: &mut Azar, ini: i64, fin: i64, k: i64) -> Option<Vec<(i64, i64)>> {
    let l = fin - ini;
    let mmax = (l + k) / (1 + k);
    if mmax < 2 {
        return None;
    }
    let m = az.rango(2, mmax.min(6));
    let disp = l - (m - 1) * k;
    let resto = disp - m;
    let longs: Vec<i64> = if resto % m == 0 && az.pm(250) {
        vec![1 + resto / m; m as usize]
    } else {
        let mut cortes: Vec<i64> = (0..m - 1).map(|_| az.rango(0, resto)).collect();
        cortes.sort_unstable();
        let mut v = Vec::with_capacity(m as usize);
        let mut prev = 0;
        for c in cortes {
            v.push(1 + c - prev);
            prev = c;
        }
        v.push(1 + resto - prev);
        v
    };
    let mut out = Vec::with_capacity(longs.len());
    let mut s = ini;
    for len in longs {
        out.push((s, s + len));
        s = s + len + k;
    }
    Some(out)
}

struct Constructor<'a> {
    az: &'a mut Azar,
    k: i64,
    orient: &'a [bool],
    libre: bool,
    huellas: Vec<Huella>,
}

impl Constructor<'_> {
    fn recorte(&mut self, total: i64) -> i64 {
        if self.az.pm(400) {
            total
        } else {
            self.az.rango(1, total)
        }
    }

    /// Sobrante final r ∈ [0, K] de un nodo interno (R16); con K = 0, 0.
    fn sobrante(&mut self) -> i64 {
        if self.k < 1 || !self.az.pm(350) {
            0
        } else if self.az.pm(300) {
            self.k
        } else {
            self.az.rango(1, self.k)
        }
    }

    fn nodo(&mut self, reg: [i64; 4], prof: usize, eje_padre: Option<bool>) -> Nodo {
        let [x0, x1, y0, y1] = reg;
        let p_div = [850, 600, 500, 450];
        if prof <= self.orient.len() && self.az.pm(p_div[(prof - 1).min(3)]) {
            let h = self.orient[prof - 1];
            let (ini, fin) = if h { (y0, y1) } else { (x0, x1) };
            // Sobrante final de 0 a K (R16): el último hijo acaba en fin − r.
            let r = self.sobrante();
            let parts = if prof == 1 && self.az.pm(250) {
                // Raíz con un solo hijo (R16: en la raíz basta m ≥ 1).
                (fin - r > ini).then(|| vec![(ini, fin - r)])
            } else {
                particion(self.az, ini, fin - r, self.k)
                    .or_else(|| particion(self.az, ini, fin, self.k))
            };
            if let Some(parts) = parts {
                let hijos = parts
                    .into_iter()
                    .map(|(s, e)| {
                        let r = if h { [x0, x1, s, e] } else { [s, e, y0, y1] };
                        Hijo {
                            desde: s,
                            hasta: e,
                            nodo: self.nodo(r, prof + 1, Some(h)),
                        }
                    })
                    .collect();
                return Nodo::Corte {
                    horizontales: h,
                    hijos,
                };
            }
        }
        if self.az.pm(750) {
            self.hoja(reg, eje_padre)
        } else {
            Nodo::Desperdicio
        }
    }

    fn hoja(&mut self, reg: [i64; 4], eje_padre: Option<bool>) -> Nodo {
        let [x0, x1, y0, y1] = reg;
        let (w, h) = (x1 - x0, y1 - y0);
        let hu = if self.libre {
            let a = self.recorte(w);
            let b = self.recorte(h);
            let x = self.az.rango(x0, x1 - a);
            let y = self.az.rango(y0, y1 - b);
            Huella { x, y, a, b }
        } else {
            let (a, b) = match eje_padre {
                None => (w, h),
                Some(true) => (self.recorte(w), h),
                Some(false) => (w, self.recorte(h)),
            };
            Huella { x: x0, y: y0, a, b }
        };
        self.huellas.push(hu);
        Nodo::Pieza((self.huellas.len() - 1) as i64)
    }

    /// Molinete de 4 piezas (no guillotina), solo en corte libre.
    fn molinete(&mut self, reg: [i64; 4]) -> bool {
        let [x0, x1, y0, y1] = reg;
        let lado = (x1 - x0).min(y1 - y0);
        let k = self.k;
        // l + k + s ≤ lado con l ≥ s + 1 ≥ 2.
        if lado < 3 + k {
            return false;
        }
        let s = self.az.rango(1, ((lado - k - 1) / 2).max(1));
        let lmax = lado - k - s;
        if lmax < s + 1 {
            return false;
        }
        let l = self.az.rango(s + 1, lmax);
        let t = l + k + s;
        let ox = self.az.rango(x0, x1 - t);
        let oy = self.az.rango(y0, y1 - t);
        for (x, y, a, b) in [
            (ox, oy, l, s),
            (ox + l + k, oy, s, l),
            (ox + s + k, oy + l + k, l, s),
            (ox, oy + s + k, s, l),
        ] {
            self.huellas.push(Huella { x, y, a, b });
        }
        true
    }
}

fn identificador(az: &mut Azar) -> String {
    const ALFA: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-";
    if az.pm(500) {
        return format!("p{}", az.rango(0, 999));
    }
    let n = if az.pm(30) { 64 } else { az.rango(1, 8) };
    (0..n)
        .map(|_| char::from(ALFA[az.indice(ALFA.len())]))
        .collect()
}

/// Identificador nuevo que no está en `usados`.
pub fn id_nuevo(az: &mut Azar, usados: &[String]) -> String {
    loop {
        let id = identificador(az);
        if !usados.contains(&id) {
            return id;
        }
    }
}

fn dims(az: &mut Azar) -> (i64, i64, Option<[i64; 4]>) {
    let e = az.rango(0, 99);
    let (lo, hi) = if e < 50 {
        (4, 40)
    } else if e < 85 {
        (40, 3000)
    } else {
        (1000, MAXMED)
    };
    let mut lado = || {
        if hi == MAXMED && az.pm(300) {
            MAXMED
        } else {
            az.rango(lo, hi)
        }
    };
    let w = lado();
    let h = lado();
    let m = match az.rango(0, 99) {
        0..=29 => None,
        30..=44 => Some([0; 4]),
        _ => Some([
            az.rango(0, w / 6),
            az.rango(0, w / 6),
            az.rango(0, h / 6),
            az.rango(0, h / 6),
        ]),
    };
    (w, h, m)
}

fn remap(n: &mut Nodo, pos: &[usize]) {
    match n {
        Nodo::Pieza(i) => *i = pos[*i as usize] as i64,
        Nodo::Corte { hijos, .. } => hijos.iter_mut().for_each(|h| remap(&mut h.nodo, pos)),
        Nodo::Desperdicio => {}
    }
}

/// Genera un par pedido/solución válido con los parámetros dados.
pub fn generar(az: &mut Azar, prm: &Params<'_>) -> (Pedido, Solucion) {
    let (w, h, margenes) = dims(az);
    let mut p = Pedido {
        id: identificador(az),
        unidad: az
            .elegir(&[
                "mm", "u", "cm", " ", "µm", "pulgadas", "\u{1}", "m²", "\"q\"",
            ])
            .to_owned(),
        ancho: w,
        alto: h,
        margenes,
        kerf: 0,
        corte: if prm.g2 { "g2" } else { "libre" }.to_owned(),
        piezas: Vec::new(),
    };
    let (wu, hu) = p.wu_hu();
    let kmax = (wu.min(hu) / 15).max(1);
    p.kerf = if prm.kerf_min == 0 && az.pm(400) {
        0
    } else if az.pm(600) {
        az.rango(1, kmax.min(3))
    } else {
        az.rango(1, kmax)
    };
    let util = p.util();
    let n = match az.rango(0, 99) {
        0..=44 => 1,
        45..=74 => 2,
        75..=89 => 3,
        _ => 4,
    };

    // Disposición de cada plancha.
    let mut planchas: Vec<(Vec<Huella>, Option<Nodo>)> = Vec::new();
    for _ in 0..n {
        let mut c = Constructor {
            az,
            k: p.kerf,
            orient: prm.orient,
            libre: !prm.g2,
            huellas: Vec::new(),
        };
        let mut arbol = None;
        for _ in 0..20 {
            c.huellas.clear();
            if !prm.g2 && c.az.pm(150) && c.molinete(util) {
                break;
            }
            let a = c.nodo(util, 1, None);
            if !c.huellas.is_empty() {
                arbol = Some(a);
                break;
            }
        }
        if c.huellas.is_empty() {
            arbol = Some(c.hoja(util, None));
        }
        let huellas = c.huellas;
        planchas.push((huellas, if prm.g2 { arbol } else { None }));
    }

    // Tipos: se agrupan las huellas por dimensiones sin girar.
    struct Acum {
        girada: bool,
        cantidad: i64,
    }
    let mut grupos: BTreeMap<(i64, i64), Acum> = BTreeMap::new();
    let mut giros: Vec<Vec<bool>> = Vec::new();
    for (hs, _) in &planchas {
        let mut g = Vec::new();
        for hu in hs {
            let girada = az.pm(if hu.a == hu.b { 300 } else { 400 });
            let clave = if girada { (hu.b, hu.a) } else { (hu.a, hu.b) };
            let e = grupos.entry(clave).or_insert(Acum {
                girada: false,
                cantidad: 0,
            });
            e.girada |= girada;
            e.cantidad += 1;
            g.push(girada);
        }
        giros.push(g);
    }
    let mut ids: BTreeMap<(i64, i64), String> = BTreeMap::new();
    let mut usados: Vec<String> = Vec::new();
    for (&(tw, th), acc) in &grupos {
        let id = id_nuevo(az, &usados);
        usados.push(id.clone());
        ids.insert((tw, th), id.clone());
        p.piezas.push(Pieza {
            id,
            ancho: tw,
            alto: th,
            cantidad: acc.cantidad,
            giro90: acc.girada || az.pm(350),
        });
    }
    az.barajar(&mut p.piezas);

    let mut s = Solucion {
        pedido: p.id.clone(),
        planchas: Vec::new(),
        num: 0,
        den: 0,
    };
    for ((hs, mut arbol), g) in planchas.into_iter().zip(giros) {
        let mut coloc: Vec<(usize, Coloc)> = hs
            .iter()
            .zip(g)
            .enumerate()
            .map(|(i, (hu, girada))| {
                let clave = if girada { (hu.b, hu.a) } else { (hu.a, hu.b) };
                let pieza = ids.get(&clave).cloned().unwrap_or_default();
                (
                    i,
                    Coloc {
                        pieza,
                        x: hu.x,
                        y: hu.y,
                        girada,
                    },
                )
            })
            .collect();
        az.barajar(&mut coloc);
        let mut pos = vec![0usize; coloc.len()];
        for (nuevo, (viejo, _)) in coloc.iter().enumerate() {
            pos[*viejo] = nuevo;
        }
        if let Some(a) = arbol.as_mut() {
            remap(a, &pos);
        }
        s.planchas.push(Plancha {
            coloc: coloc.into_iter().map(|(_, c)| c).collect(),
            arbol,
        });
    }
    recalcular(&p, &mut s);
    (p, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom;
    use crate::modelo::{Clase, recorrer};

    #[test]
    fn particion_cumple_r16() {
        let mut az = Azar::new(3);
        for _ in 0..2000 {
            let ini = az.rango(0, 50);
            let fin = ini + az.rango(1, 200);
            let k = az.rango(0, 7);
            if let Some(v) = particion(&mut az, ini, fin, k) {
                assert!(v.len() >= 2);
                assert_eq!(v[0].0, ini);
                assert_eq!(v[v.len() - 1].1, fin);
                for w in v.windows(2) {
                    assert_eq!(w[1].0, w[0].1 + k);
                }
                assert!(v.iter().all(|(s, e)| e > s));
            }
        }
    }

    /// R16 de judge/REGLAS.md sobre un árbol: devuelve, por cada nodo
    /// interno, (profundidad, m, sobrante f − e_m); falla si se viola.
    fn r16(n: &Nodo, reg: [i64; 4], prof: usize, k: i64, out: &mut Vec<(usize, usize, i64)>) {
        let Nodo::Corte {
            horizontales,
            hijos,
        } = n
        else {
            return;
        };
        let [x0, x1, y0, y1] = reg;
        let (ini, fin) = if *horizontales { (y0, y1) } else { (x0, x1) };
        let m = hijos.len();
        assert!(m >= if prof == 1 { 1 } else { 2 });
        assert_eq!(hijos[0].desde, ini);
        let em = hijos[m - 1].hasta;
        assert!(fin - k <= em && em <= fin);
        for (j, h) in hijos.iter().enumerate() {
            assert!(h.hasta > h.desde);
            if j + 1 < m {
                assert_eq!(hijos[j + 1].desde, h.hasta + k);
            }
            let r = if *horizontales {
                [x0, x1, h.desde, h.hasta]
            } else {
                [h.desde, h.hasta, y0, y1]
            };
            r16(&h.nodo, r, prof + 1, k, out);
        }
        out.push((prof, m, fin - em));
    }

    #[test]
    fn las_bases_g2_cubren_raiz_unica_y_sobrante() {
        let mut az = Azar::new(5);
        let orient = [true, false];
        // [raíz única con hoja «pieza», raíz única con nodo vertical,
        //  sobrante en la raíz, sobrante en profundidad 2, sobrante = K]
        let mut visto = [false; 5];
        for _ in 0..3000 {
            let (p, s) = generar(
                &mut az,
                &Params {
                    g2: true,
                    kerf_min: 1,
                    orient: &orient,
                },
            );
            let con_margenes = p.m().iter().all(|&v| v > 0);
            for pl in &s.planchas {
                let Some(a) = &pl.arbol else {
                    panic!("g2 sin árbol")
                };
                let mut v = Vec::new();
                r16(a, p.util(), 1, p.kerf, &mut v);
                if let Nodo::Corte { hijos, .. } = a
                    && hijos.len() == 1
                {
                    match hijos[0].nodo {
                        Nodo::Pieza(_) => visto[0] = true,
                        Nodo::Corte {
                            horizontales: false,
                            ..
                        } => visto[1] = true,
                        _ => {}
                    }
                }
                if con_margenes {
                    for &(prof, _, r) in &v {
                        if r > 0 {
                            visto[if prof == 1 { 2 } else { 3 }] = true;
                        }
                        if r == p.kerf {
                            visto[4] = true;
                        }
                    }
                }
            }
        }
        assert_eq!(visto, [true; 5]);
    }

    #[test]
    fn las_bases_cumplen_geometria_y_recuento() {
        let mut az = Azar::new(11);
        for i in 0..3000 {
            let g2 = i % 2 == 0;
            let orient = [true, false];
            let (p, s) = generar(
                &mut az,
                &Params {
                    g2,
                    kerf_min: 0,
                    orient: &orient,
                },
            );
            assert_eq!(geom::primera(&p, &s), None, "{p:?} {s:?}");
            for t in &p.piezas {
                let n = s
                    .planchas
                    .iter()
                    .flat_map(|k| &k.coloc)
                    .filter(|c| c.pieza == t.id)
                    .count() as i64;
                assert_eq!(n, t.cantidad);
            }
            assert!(s.planchas.iter().all(|k| !k.coloc.is_empty()));
            if g2 {
                for k in &s.planchas {
                    let Some(a) = &k.arbol else {
                        panic!("g2 sin árbol")
                    };
                    r16(a, p.util(), 1, p.kerf, &mut Vec::new());
                    let mut refs: Vec<i64> = recorrer(a, p.util())
                        .iter()
                        .filter_map(|n| match n.clase {
                            Clase::Pieza(i) => Some(i),
                            _ => None,
                        })
                        .collect();
                    refs.sort_unstable();
                    let esperado: Vec<i64> = (0..k.coloc.len() as i64).collect();
                    assert_eq!(refs, esperado);
                }
            }
        }
    }
}
