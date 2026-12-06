//! Perturbaciones mínimas de un par válido para violar una regla concreta
//! de judge/REGLAS.md sin violar antes ninguna de número menor.

use crate::azar::Azar;
use crate::base::id_nuevo;
use crate::geom;
use crate::modelo::{
    Clase, Hijo, Info, MAXCANT, MAXMED, MAXPIEZAS, Nodo, Pedido, Pieza, Plancha, Solucion, huella,
    nodo_mut, recalcular, recorrer,
};

/// Aplica una perturbación que viola la regla `n` (1..=21). Devuelve el
/// nombre del modo, o `None` si este par no admite ninguna.
pub fn aplicar(az: &mut Azar, n: u8, p: &mut Pedido, s: &mut Solucion) -> Option<&'static str> {
    let modo = match n {
        1 => r1(p),
        2 => r2(az, p),
        3 => r3(az, p),
        4 => r4(az, p),
        5 => r5(az, p),
        6 => r6(az, p),
        7 => r7(az, p, s),
        8 => r8(az, p, s),
        9 => r9(az, p, s),
        10 => r10(az, p, s),
        11 => r11(az, s),
        12 => r12(az, p, s),
        13 => mover_junto(az, p, s, 13),
        14 => mover_junto(az, p, s, 14),
        15 => r15(az, s),
        16 => r16(az, p, s),
        17 | 18 => Some("arbol"),
        19 => r19(az, p, s),
        20 => r20(az, s),
        21 => return r21(az, s),
        _ => None,
    }?;
    if n >= 7 {
        recalcular(p, s);
    }
    Some(modo)
}

fn r1(p: &mut Pedido) -> Option<&'static str> {
    p.unidad = String::new();
    Some("unidad-vacia")
}

fn r2(az: &mut Azar, p: &mut Pedido) -> Option<&'static str> {
    let i = az.indice(p.piezas.len().max(1));
    Some(match az.rango(0, 8) {
        0 => {
            if az.pm(500) {
                p.ancho = 0;
            } else {
                p.alto = 0;
            }
            "plancha-cero"
        }
        1 => {
            if az.pm(500) {
                p.ancho = MAXMED + 1;
            } else {
                p.alto = MAXMED + 1;
            }
            "plancha-maxmed+1"
        }
        2 => {
            let t = p.piezas.get_mut(i)?;
            match az.rango(0, 3) {
                0 => t.ancho = 0,
                1 => t.alto = 0,
                2 => t.ancho = MAXMED + 1,
                _ => t.alto = -1,
            }
            "pieza-fuera-de-rango"
        }
        3 => {
            p.kerf = if az.pm(800) { -1 } else { MAXMED + 1 };
            "kerf"
        }
        4 => {
            let mut m = p.m();
            let j = az.indice(4);
            m[j] = if az.pm(800) { -1 } else { MAXMED + 1 };
            p.margenes = Some(m);
            "margen"
        }
        5 => {
            p.piezas.get_mut(i)?.cantidad = if az.pm(600) { 0 } else { MAXCANT + 1 };
            "cantidad"
        }
        6 => {
            // Σ q_i = MAXPIEZAS + 1, cada q_i ≤ MAXCANT.
            let total: i64 = p.piezas.iter().map(|t| t.cantidad).sum();
            let q = MAXPIEZAS + 1 - total;
            if !(1..=MAXCANT).contains(&q) {
                return None;
            }
            let usados: Vec<String> = p.piezas.iter().map(|t| t.id.clone()).collect();
            let mut t = p.piezas.get(i)?.clone();
            t.id = id_nuevo(az, &usados);
            t.cantidad = q;
            p.piezas.push(t);
            "suma-maxpiezas+1"
        }
        7 => {
            match az.rango(0, 3) {
                0 => p.ancho = i64::MIN,
                1 => p.kerf = i64::MAX,
                2 => p.piezas.get_mut(i)?.cantidad = i64::MIN,
                _ => p.piezas.get_mut(i)?.alto = i64::MAX,
            }
            "extremo-i64"
        }
        _ => {
            p.kerf = MAXMED + 1;
            "kerf-maxmed+1"
        }
    })
}

fn r3(az: &mut Azar, p: &mut Pedido) -> Option<&'static str> {
    let mut m = p.m();
    let extra = az.rango(0, 1);
    if az.pm(500) {
        // Wu = 0 o −1 subiendo el margen derecho.
        m[1] = p.ancho - m[0] + extra;
    } else {
        m[3] = p.alto - m[2] + extra;
    }
    if m.iter().any(|v| !(0..=MAXMED).contains(v)) {
        return None;
    }
    p.margenes = Some(m);
    Some(if extra == 0 {
        "util-cero"
    } else {
        "util-negativa"
    })
}

fn r4(az: &mut Azar, p: &mut Pedido) -> Option<&'static str> {
    let (wu, hu) = p.wu_hu();
    let i = az.indice(p.piezas.len());
    let t = p.piezas.get_mut(i)?;
    let ancho = az.pm(500);
    // Fija: 1 más que el área útil en un eje. Con giro: no cabe en ninguna
    // orientación.
    let (v, modo) = if t.giro90 {
        (wu.max(hu) + 1, "no-cabe-ni-girada")
    } else if ancho {
        (wu + 1, "ancho-util+1")
    } else {
        (hu + 1, "alto-util+1")
    };
    if v > MAXMED {
        return None;
    }
    if ancho {
        t.ancho = v;
    } else {
        t.alto = v;
    }
    Some(modo)
}

fn r5(az: &mut Azar, p: &mut Pedido) -> Option<&'static str> {
    p.corte = az
        .elegir(&["g3", "Libre", "G2", "guillotina", "", " libre", "g2 "])
        .to_owned();
    Some("corte")
}

fn r6(az: &mut Azar, p: &mut Pedido) -> Option<&'static str> {
    let i = az.indice(p.piezas.len());
    if p.piezas.len() >= 2 && az.pm(500) {
        let mut j = az.indice(p.piezas.len());
        if j == i {
            j = (i + 1) % p.piezas.len();
        }
        p.piezas[j].id = p.piezas[i].id.clone();
        Some("id-repetido")
    } else {
        let t = p.piezas.get(i)?.clone();
        p.piezas.push(t);
        Some("tipo-repetido")
    }
}

fn arbol_vacio(p: &Pedido) -> Option<Nodo> {
    p.g2().then_some(Nodo::Desperdicio)
}

fn r7(az: &mut Azar, p: &mut Pedido, s: &mut Solucion) -> Option<&'static str> {
    if az.pm(300) {
        s.planchas.clear();
        Some("sin-planchas")
    } else {
        let k = az.rango(0, s.planchas.len() as i64) as usize;
        s.planchas.insert(
            k,
            Plancha {
                coloc: Vec::new(),
                arbol: if az.pm(800) { arbol_vacio(p) } else { None },
            },
        );
        Some("plancha-vacia")
    }
}

fn una_coloc(az: &mut Azar, s: &Solucion) -> Option<(usize, usize)> {
    let ks: Vec<usize> = (0..s.planchas.len())
        .filter(|&k| !s.planchas[k].coloc.is_empty())
        .collect();
    if ks.is_empty() {
        return None;
    }
    let k = az.elegir(&ks);
    Some((k, az.indice(s.planchas[k].coloc.len())))
}

fn r8(az: &mut Azar, p: &Pedido, s: &mut Solucion) -> Option<&'static str> {
    let (k, j) = una_coloc(az, s)?;
    let c = &mut s.planchas[k].coloc[j];
    // Primero, mismo identificador con otra caja (se comparan byte a byte).
    let cambiado: String = c
        .pieza
        .chars()
        .map(|ch| {
            if ch.is_ascii_lowercase() {
                ch.to_ascii_uppercase()
            } else {
                ch.to_ascii_lowercase()
            }
        })
        .collect();
    if cambiado != c.pieza && p.tipo(&cambiado).is_none() && az.pm(500) {
        c.pieza = cambiado;
        return Some("otra-caja");
    }
    let usados: Vec<String> = p.piezas.iter().map(|t| t.id.clone()).collect();
    c.pieza = id_nuevo(az, &usados);
    Some("tipo-inexistente")
}

fn r9(az: &mut Azar, p: &mut Pedido, s: &mut Solucion) -> Option<&'static str> {
    match az.rango(0, 3) {
        0 => {
            let i = az.indice(p.piezas.len());
            let t = p.piezas.get_mut(i)?;
            if t.cantidad >= MAXCANT {
                return None;
            }
            t.cantidad += 1;
            Some("cantidad+1")
        }
        1 => {
            let i = az.indice(p.piezas.len());
            let t = p.piezas.get_mut(i)?;
            if t.cantidad < 2 {
                return None;
            }
            t.cantidad -= 1;
            Some("cantidad-1")
        }
        2 => {
            let (k, j) = una_coloc(az, s)?;
            if s.planchas[k].coloc.len() < 2 {
                return None;
            }
            s.planchas[k].coloc.remove(j);
            Some("falta-colocacion")
        }
        _ => {
            let (k, j) = una_coloc(az, s)?;
            let c = s.planchas[k].coloc[j].clone();
            s.planchas[k].coloc.push(c);
            Some("colocacion-de-mas")
        }
    }
}

fn r10(az: &mut Azar, p: &mut Pedido, s: &mut Solucion) -> Option<&'static str> {
    let (wu, hu) = p.wu_hu();
    if az.pm(500) {
        // Una colocación de un tipo fijo pasa a girada.
        let mut cand = Vec::new();
        for (k, pl) in s.planchas.iter().enumerate() {
            for (j, c) in pl.coloc.iter().enumerate() {
                if p.tipo(&c.pieza).is_some_and(|t| !t.giro90) && !c.girada {
                    cand.push((k, j));
                }
            }
        }
        if cand.is_empty() {
            return None;
        }
        let (k, j) = az.elegir(&cand);
        let c = &mut s.planchas[k].coloc[j];
        let cuadrada = p.tipo(&c.pieza).is_some_and(|t| t.ancho == t.alto);
        c.girada = true;
        Some(if cuadrada {
            "cuadrada-girada"
        } else {
            "fija-girada"
        })
    } else {
        // Un tipo con colocaciones giradas pasa a fijo (sin romper R4).
        let cand: Vec<usize> = (0..p.piezas.len())
            .filter(|&i| {
                let t = &p.piezas[i];
                t.giro90
                    && t.ancho <= wu
                    && t.alto <= hu
                    && s.planchas
                        .iter()
                        .flat_map(|k| &k.coloc)
                        .any(|c| c.pieza == t.id && c.girada)
            })
            .collect();
        if cand.is_empty() {
            return None;
        }
        let i = az.elegir(&cand);
        p.piezas[i].giro90 = false;
        Some("tipo-pasa-a-fijo")
    }
}

fn r11(az: &mut Azar, s: &mut Solucion) -> Option<&'static str> {
    let (k, j) = una_coloc(az, s)?;
    let c = &mut s.planchas[k].coloc[j];
    let v = az.elegir(&[-1, -1, MAXMED + 1, MAXMED + 1, i64::MIN, i64::MAX]);
    if az.pm(500) {
        c.x = v;
    } else {
        c.y = v;
    }
    Some(if v == -1 {
        "negativa"
    } else if v == MAXMED + 1 {
        "maxmed+1"
    } else {
        "extremo-i64"
    })
}

fn r12(az: &mut Azar, p: &Pedido, s: &mut Solucion) -> Option<&'static str> {
    let (k, j) = una_coloc(az, s)?;
    let (a, b) = huella(p, &s.planchas[k].coloc[j])?;
    let [x0, x1, y0, y1] = p.util();
    let c = &mut s.planchas[k].coloc[j];
    let modo = match az.rango(0, 3) {
        0 => {
            c.x = x0 - 1;
            "izquierda"
        }
        1 => {
            c.x = x1 - a + 1;
            "derecha"
        }
        2 => {
            c.y = y0 - 1;
            "abajo"
        }
        _ => {
            c.y = y1 - b + 1;
            "arriba"
        }
    };
    if !(0..=MAXMED).contains(&c.x) || !(0..=MAXMED).contains(&c.y) {
        return None;
    }
    Some(modo)
}

/// Mueve una colocación junto a otra de su plancha, con un hueco que da el
/// código buscado: 13 (solape de 1 unidad o más), 14 (hueco K − 1) o 0
/// (hueco K exacto: sigue siendo válido).
pub fn mover_junto(
    az: &mut Azar,
    p: &Pedido,
    s: &mut Solucion,
    objetivo: u8,
) -> Option<&'static str> {
    let k = p.kerf;
    if objetivo == 14 && k < 1 {
        return None;
    }
    let ks: Vec<usize> = (0..s.planchas.len())
        .filter(|&i| s.planchas[i].coloc.len() >= 2)
        .collect();
    if ks.is_empty() {
        return None;
    }
    let pl = az.elegir(&ks);
    let n = s.planchas[pl].coloc.len();
    let i = az.indice(n);
    let mut j = az.indice(n);
    if j == i {
        j = (i + 1) % n;
    }
    let (ap, bp) = huella(p, &s.planchas[pl].coloc[i])?;
    let (aq, bq) = huella(p, &s.planchas[pl].coloc[j])?;
    let (xp, yp) = (s.planchas[pl].coloc[i].x, s.planchas[pl].coloc[i].y);
    // g: hueco en el eje principal; o: hueco en el otro eje (diagonal).
    let (g, o, modo) = match objetivo {
        13 => {
            let g = -az.elegir(&[1, 1, 1, ap.min(aq)]);
            (g, if az.pm(400) { Some(-1) } else { None }, "solape")
        }
        14 => (
            k - 1,
            if az.pm(400) { Some(k - 1) } else { None },
            "kerf-corto",
        ),
        _ => {
            if k >= 1 && az.pm(500) {
                (k - 1, Some(k), "rozando-diagonal")
            } else {
                (k, if az.pm(300) { Some(k) } else { None }, "rozando")
            }
        }
    };
    let lado = az.rango(0, 3);
    let otro = |ini: i64, lp: i64, lq: i64, arriba: bool| match o {
        None => ini,
        Some(h) if arriba => ini + lp + h,
        Some(h) => ini - lq - h,
    };
    let arriba = az.pm(500);
    let (x, y) = match lado {
        0 => (xp + ap + g, otro(yp, bp, bq, arriba)),
        1 => (xp - aq - g, otro(yp, bp, bq, arriba)),
        2 => (otro(xp, ap, aq, arriba), yp + bp + g),
        _ => (otro(xp, ap, aq, arriba), yp - bq - g),
    };
    let viejo = s.planchas[pl].coloc[j].clone();
    s.planchas[pl].coloc[j].x = x;
    s.planchas[pl].coloc[j].y = y;
    let esperado = if objetivo == 0 { None } else { Some(objetivo) };
    if !(0..=MAXMED).contains(&x) || !(0..=MAXMED).contains(&y) || geom::primera(p, s) != esperado {
        s.planchas[pl].coloc[j] = viejo;
        return None;
    }
    Some(modo)
}

fn r15(az: &mut Azar, s: &mut Solucion) -> Option<&'static str> {
    let k = az.indice(s.planchas.len());
    s.planchas.get_mut(k)?.arbol = None;
    Some("sin-arbol")
}

/// Plancha al azar y sus nodos.
fn nodos(az: &mut Azar, p: &Pedido, s: &Solucion) -> Option<(usize, Vec<Info>)> {
    let k = az.indice(s.planchas.len());
    let a = s.planchas.get(k)?.arbol.as_ref()?;
    Some((k, recorrer(a, p.util())))
}

fn r16(az: &mut Azar, p: &Pedido, s: &mut Solucion) -> Option<&'static str> {
    let (k, infos) = nodos(az, p, s)?;
    let kerf = p.kerf;
    let raiz = s.planchas[k].arbol.as_mut()?;
    // ¿La raíz es un nodo con un solo hijo (válido en la raíz)?
    let raiz_unica = matches!(&*raiz, Nodo::Corte { hijos, .. } if hijos.len() == 1);
    if az.pm(250) {
        // Un nodo con un solo hijo fuera de la raíz (m = 1 a profundidad ≥ 2).
        let hojas: Vec<&Info> = infos
            .iter()
            .filter(|i| !matches!(i.clase, Clase::Interno(_)))
            .collect();
        if hojas.is_empty() {
            return None;
        }
        let h = hojas[az.indice(hojas.len())].clone();
        let [x0, x1, y0, y1] = h.reg;
        let n = nodo_mut(raiz, &h.ruta)?;
        let viejo = std::mem::replace(n, Nodo::Desperdicio);
        let envolver = |horiz: bool, nodo: Nodo| {
            let (d, e) = if horiz { (y0, y1) } else { (x0, x1) };
            Nodo::Corte {
                horizontales: horiz,
                hijos: vec![Hijo {
                    desde: d,
                    hasta: e,
                    nodo,
                }],
            }
        };
        return Some(match h.prof {
            1 => {
                // La raíz hoja pasa a raíz con un hijo (válido) que es un
                // nodo vertical con un solo hijo (R16).
                *n = envolver(true, envolver(false, viejo));
                "hijo-unico-bajo-raiz-unica"
            }
            2 => {
                *n = envolver(false, viejo);
                if raiz_unica {
                    "hijo-unico-prof2-raiz-unica"
                } else {
                    "hijo-unico-prof2"
                }
            }
            _ => {
                *n = envolver(az.pm(500), viejo);
                "hijo-unico-prof3"
            }
        });
    }
    let internos: Vec<&Info> = infos
        .iter()
        .filter(|i| matches!(i.clase, Clase::Interno(_)))
        .collect();
    if internos.is_empty() {
        return None;
    }
    // Con raíz de un solo hijo, la mitad de las veces se perturba la raíz.
    let ni = if raiz_unica && az.pm(500) {
        internos[0].clone()
    } else {
        internos[az.indice(internos.len())].clone()
    };
    let Clase::Interno(horiz) = ni.clase else {
        return None;
    };
    let [x0, x1, y0, y1] = ni.reg;
    let (ini, fin) = if horiz { (y0, y1) } else { (x0, x1) };
    let Nodo::Corte { hijos, .. } = nodo_mut(raiz, &ni.ruta)? else {
        return None;
    };
    let m = hijos.len();
    let unico = m == 1;
    let j = az.indice(m);
    let delta = if az.pm(500) { 1 } else { -1 };
    Some(match az.rango(0, 6) {
        0 if m >= 2 => {
            let j = 1 + az.indice(m - 1);
            hijos[j].desde += delta;
            if delta < 0 {
                "kerf-corto"
            } else {
                "kerf-largo"
            }
        }
        1 => {
            // El último hijo acaba 1 después del fin de la región.
            hijos[m - 1].hasta = fin + 1;
            if unico { "fin+1-raiz-unica" } else { "fin+1" }
        }
        2 => {
            // Sobrante final K + 1: el último hijo acaba K + 1 antes del fin.
            let e = fin - kerf - 1;
            if e <= hijos[m - 1].desde {
                return None;
            }
            hijos[m - 1].hasta = e;
            if unico {
                "sobrante-k+1-raiz-unica"
            } else {
                "sobrante-k+1"
            }
        }
        3 => {
            hijos[0].desde = ini + delta;
            "inicio-desplazado"
        }
        4 => {
            hijos[j].hasta = hijos[j].desde;
            "hijo-vacio"
        }
        5 => {
            let h = &mut hijos[j];
            std::mem::swap(&mut h.desde, &mut h.hasta);
            "hijo-invertido"
        }
        _ => {
            if az.pm(500) {
                hijos[m - 1].hasta = i64::MAX;
            } else {
                hijos[0].desde = i64::MIN;
            }
            "extremo-i64"
        }
    })
}

/// Da a la colocación (k, j) un tipo propio de dimensiones (a, b) sin girar,
/// manteniendo R2, R4 y R9.
fn tipo_propio(
    az: &mut Azar,
    p: &mut Pedido,
    s: &mut Solucion,
    k: usize,
    j: usize,
    a: i64,
    b: i64,
) -> Option<()> {
    let (wu, hu) = p.wu_hu();
    if a < 1 || b < 1 || a > wu || b > hu {
        return None;
    }
    let viejo = s.planchas[k].coloc[j].pieza.clone();
    let usados: Vec<String> = p.piezas.iter().map(|t| t.id.clone()).collect();
    let id = id_nuevo(az, &usados);
    let pos = p.piezas.iter().position(|t| t.id == viejo)?;
    p.piezas[pos].cantidad -= 1;
    if p.piezas[pos].cantidad == 0 {
        p.piezas.remove(pos);
    }
    p.piezas.push(Pieza {
        id: id.clone(),
        ancho: a,
        alto: b,
        cantidad: 1,
        giro90: az.pm(300),
    });
    let c = &mut s.planchas[k].coloc[j];
    c.pieza = id;
    c.girada = false;
    Some(())
}

fn r19(az: &mut Azar, p: &mut Pedido, s: &mut Solucion) -> Option<&'static str> {
    let (k, infos) = nodos(az, p, s)?;
    let hojas: Vec<&Info> = infos
        .iter()
        .filter(|i| matches!(i.clase, Clase::Pieza(_)))
        .collect();
    if hojas.is_empty() {
        return None;
    }
    let h = hojas[az.indice(hojas.len())].clone();
    let Clase::Pieza(idx) = h.clase else {
        return None;
    };
    let j = usize::try_from(idx).ok()?;
    let (a, b) = huella(p, s.planchas[k].coloc.get(j)?)?;
    let [x0, x1, y0, y1] = h.reg;
    match az.rango(0, 4) {
        0 => {
            // Desplazada 1 dentro de la hoja, en el eje del recorte.
            let c = &mut s.planchas[k].coloc[j];
            match h.eje_padre {
                Some(true) if c.x + a < x1 => c.x += 1,
                Some(false) if c.y + b < y1 => c.y += 1,
                _ => return None,
            }
            Some("desplazada")
        }
        1 => {
            // 1 más corta que la hoja en el eje de los cortes (o la raíz).
            let (na, nb) = match h.eje_padre {
                Some(true) => (a, b - 1),
                Some(false) => (a - 1, b),
                None if az.pm(500) => (a - 1, b),
                None => (a, b - 1),
            };
            tipo_propio(az, p, s, k, j, na, nb)?;
            Some(if h.eje_padre.is_none() {
                "raiz-menor"
            } else {
                "mas-corta"
            })
        }
        2 => {
            // 1 más larga que la hoja en el eje del recorte.
            let (na, nb) = match h.eje_padre {
                Some(true) if x0 + a == x1 => (a + 1, b),
                Some(false) if y0 + b == y1 => (a, b + 1),
                _ => return None,
            };
            tipo_propio(az, p, s, k, j, na, nb)?;
            if geom::primera(p, s).is_some() {
                return None;
            }
            Some("excede-hoja")
        }
        3 => {
            // Dos hojas intercambian su colocación.
            let otra = hojas[az.indice(hojas.len())];
            let Clase::Pieza(i2) = otra.clase else {
                return None;
            };
            if i2 == idx {
                return None;
            }
            let raiz = s.planchas[k].arbol.as_mut()?;
            *nodo_mut(raiz, &h.ruta)? = Nodo::Pieza(i2);
            *nodo_mut(raiz, &otra.ruta)? = Nodo::Pieza(idx);
            Some("intercambio")
        }
        _ => {
            // Dos hojas apuntan a la misma colocación.
            let otra = hojas[az.indice(hojas.len())];
            if otra.ruta == h.ruta {
                return None;
            }
            let raiz = s.planchas[k].arbol.as_mut()?;
            *nodo_mut(raiz, &otra.ruta)? = Nodo::Pieza(idx);
            Some("hoja-doble")
        }
    }
}

fn r20(az: &mut Azar, s: &mut Solucion) -> Option<&'static str> {
    let k = az.indice(s.planchas.len());
    let n = s.planchas.get(k)?.coloc.len() as i64;
    let raiz = s.planchas[k].arbol.as_mut()?;
    let infos = recorrer(raiz, [0, 0, 0, 0]);
    let hojas: Vec<&Info> = infos
        .iter()
        .filter(|i| matches!(i.clase, Clase::Pieza(_)))
        .collect();
    if hojas.is_empty() {
        return None;
    }
    let h = hojas[az.indice(hojas.len())];
    let (nuevo, modo) = match az.rango(0, 3) {
        0 => (Nodo::Desperdicio, "sin-hoja"),
        1 => (Nodo::Pieza(n), "indice-fuera"),
        2 => (Nodo::Pieza(-1), "indice-negativo"),
        _ => (Nodo::Pieza(i64::MAX), "indice-enorme"),
    };
    *nodo_mut(raiz, &h.ruta)? = nuevo;
    Some(modo)
}

fn r21(az: &mut Azar, s: &mut Solucion) -> Option<&'static str> {
    let d = if az.pm(500) { 1 } else { -1 };
    Some(match az.rango(0, 5) {
        0 => {
            s.num += d;
            "num+-1"
        }
        1 => {
            s.den += d;
            "den+-1"
        }
        2 => {
            if s.num == s.den {
                return None;
            }
            std::mem::swap(&mut s.num, &mut s.den);
            "intercambiada"
        }
        3 => {
            let g = mcd(s.num, s.den);
            if g <= 1 {
                return None;
            }
            s.num /= g;
            s.den /= g;
            "simplificada"
        }
        4 => {
            s.num = 0;
            "num-cero"
        }
        _ => {
            s.num = -s.num;
            s.den = -s.den;
            "negativa"
        }
    })
}

fn mcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
