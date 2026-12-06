//! Recuento de instancias y piezas de CLASS (SPEC.md O9) y emparejamiento de
//! las clases con las fuentes por sus parámetros de generación (SPEC.md §2.4).
//!
//! Necesita las instancias descargadas con `judge/datos/descargar-class.sh`;
//! si faltan, falla con un mensaje que lo dice.

use std::collections::BTreeMap;

use datos::generador::{CLASES_BW, LADO_MV, TAMANOS, tipos_mv};
use datos::lector::{INSTANCIAS_CLASS, Instancia2D, NombreClass, carpeta_class, leer_carpeta};

const EMPAREJAMIENTO: &str = include_str!("../referencias/emparejamiento.tsv");

fn class() -> Vec<(NombreClass, Instancia2D)> {
    leer_carpeta(&carpeta_class()).unwrap_or_else(|e| panic!("{e}"))
}

fn grupos() -> BTreeMap<(u8, u32), Vec<Instancia2D>> {
    let mut g: BTreeMap<(u8, u32), Vec<Instancia2D>> = BTreeMap::new();
    for (n, i) in class() {
        g.entry((n.clase, n.n)).or_default().push(i);
    }
    g
}

#[test]
fn quinientas_instancias_y_sus_piezas() {
    let c = class();
    assert_eq!(c.len(), INSTANCIAS_CLASS);
    let mut esperados = Vec::new();
    for clase in 1..=10u8 {
        for n in TAMANOS {
            for indice in 1..=10u8 {
                esperados.push(NombreClass { clase, n, indice });
            }
        }
    }
    let nombres: Vec<NombreClass> = c.iter().map(|(n, _)| *n).collect();
    assert_eq!(nombres, esperados);
    let mut total = 0u64;
    for (nombre, i) in &c {
        // Cada instancia tiene n tipos de pieza con demanda exacta 1.
        assert_eq!(
            i.piezas.len(),
            usize::try_from(nombre.n).unwrap(),
            "{}",
            nombre.archivo()
        );
        for p in &i.piezas {
            assert_eq!((p.demanda_min, p.demanda_max, p.beneficio), (1, 1, 0));
        }
        assert_eq!(i.total_piezas(), Some(u64::from(nombre.n)));
        total += i.total_piezas().unwrap();
    }
    assert_eq!(total, 10 * 10 * (20 + 40 + 60 + 80 + 100));
}

#[test]
fn clases_por_parametros_de_generacion() {
    for ((clase, n), g) in grupos() {
        if clase <= 6 {
            let (rango, lado) = CLASES_BW[usize::from(clase - 1)];
            for i in &g {
                assert_eq!((i.ancho, i.alto), (lado, lado), "clase {clase}");
                for p in &i.piezas {
                    for v in [p.ancho, p.alto] {
                        assert!(rango.min <= v && v <= rango.max, "clase {clase} n {n}");
                    }
                }
            }
        } else {
            let tipos = tipos_mv(LADO_MV, LADO_MV);
            let de_tipo = |t: usize, w: u64, h: u64| {
                let (rw, rh) = tipos[t];
                rw.min <= w && w <= rw.max && rh.min <= h && h <= rh.max
            };
            let mut cuenta = [0u32; 4];
            for i in &g {
                assert_eq!((i.ancho, i.alto), (LADO_MV, LADO_MV));
                for p in &i.piezas {
                    let tipos_de_p: Vec<usize> =
                        (0..4).filter(|&t| de_tipo(t, p.ancho, p.alto)).collect();
                    assert!(
                        !tipos_de_p.is_empty(),
                        "clase {clase}: pieza {}×{} sin tipo",
                        p.ancho,
                        p.alto
                    );
                    for t in tipos_de_p {
                        cuenta[t] += 1;
                    }
                }
            }
            let dominante = usize::from(clase - 7);
            for t in 0..4 {
                if t != dominante {
                    assert!(
                        cuenta[dominante] > 2 * cuenta[t],
                        "clase {clase} n {n}: {cuenta:?}"
                    );
                }
            }
        }
    }
}

/// Lc (Côté et al., tabla 3) = Σ área/(W·H) sin redondear, impreso como
/// entero; L0 (Puchinger y Raidl, tabla 1) = media de ⌈área/(W·H)⌉ con un
/// decimal. Las instancias deben reproducir los dos.
#[test]
fn emparejamiento_con_las_fuentes() {
    let g = grupos();
    let mut filas = 0;
    // Denominador común de W·H ∈ {100, 900, 1600, 10000, 90000}.
    let comun: u128 = 1_440_000;
    let mut lc_total: u128 = 0;
    let mut l0_total: u128 = 0;
    for linea in EMPAREJAMIENTO.lines().skip(1) {
        let c: Vec<&str> = linea.split('\t').collect();
        let clase: u8 = c[0].parse().unwrap();
        let n: u32 = c[1].parse().unwrap();
        let lc: u128 = c[2].parse().unwrap();
        let l0_10: u128 = c[3].replace('.', "").parse().unwrap();
        let inst = &g[&(clase, n)];
        assert_eq!(inst.len(), 10);
        let wh = u128::from(inst[0].ancho) * u128::from(inst[0].alto);
        let areas: Vec<u128> = inst.iter().map(|i| i.area_piezas().unwrap()).collect();
        let suma: u128 = areas.iter().sum();
        // |suma/wh − lc| ≤ 1/2
        assert!(
            (2 * suma).abs_diff(2 * lc * wh) <= wh,
            "Lc clase {clase} n {n}"
        );
        let techo: u128 = areas.iter().map(|a| a.div_ceil(wh)).sum();
        assert_eq!(techo, l0_10, "L0 clase {clase} n {n}");
        lc_total += suma * (comun / wh);
        l0_total += techo;
        filas += 1;
    }
    assert_eq!(filas, 50);
    // Totales publicados: Lc overall = 5734 (CHI tabla 3), L0 Average = 11.96 (PR tabla 1).
    assert!((2 * lc_total).abs_diff(2 * 5734 * comun) <= comun);
    assert!(
        (l0_total * 2).abs_diff(1196 * 10) <= 10,
        "Σ L0 = {l0_total}"
    );
}
