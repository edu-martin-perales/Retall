//! Las referencias importadas reproducen los totales y medias que publican
//! las propias fuentes (`referencias/totales.tsv`), y son coherentes entre
//! variantes. No necesita las instancias.

use std::collections::{BTreeMap, BTreeSet};

use datos::referencias::{ReferenciaGrupo, TipoGrupo, Variante, todas};

const TOTALES: &str = include_str!("../referencias/totales.tsv");

/// Hashes de las fuentes, copiados de `retall-fuentes/FUENTES.md`.
const SHA_CHI: &str = "3342725c5b65e691785869529afdb2fea7679eeb3f6db590163f6b12443d1f27";
const SHA_PR: &str = "3bb85379ffd301235e39c81791b9931b763bd7f3b12ddaf8ac584b06dd4c666b";

fn refs(v: Variante) -> Vec<ReferenciaGrupo> {
    todas()
        .unwrap()
        .into_iter()
        .filter(|r| r.variante == v)
        .collect()
}

/// (variante, agrupa, clave, magnitud) → valor publicado.
fn totales() -> BTreeMap<(String, String, String, String), String> {
    let mut m = BTreeMap::new();
    let mut l = TOTALES.lines();
    assert!(
        l.next()
            .unwrap()
            .starts_with("variante\tagrupa\tclave\tmagnitud\tpublicado")
    );
    for linea in l {
        let c: Vec<&str> = linea.split('\t').collect();
        assert_eq!(c.len(), 12, "{linea}");
        let k = (c[0].into(), c[1].into(), c[2].into(), c[3].into());
        assert!(m.insert(k, c[4].to_owned()).is_none(), "{linea}");
    }
    m
}

fn total(
    t: &BTreeMap<(String, String, String, String), String>,
    v: &str,
    a: &str,
    k: &str,
    m: &str,
) -> u64 {
    t[&(v.into(), a.into(), k.into(), m.into())]
        .parse()
        .unwrap()
}

#[test]
fn cien_grupos_completos() {
    for v in [Variante::LibreFija, Variante::G2Fija] {
        let r = refs(v);
        let grupos: BTreeSet<(u8, u32)> = r.iter().map(|g| (g.clase, g.n)).collect();
        assert_eq!(r.len(), 50);
        assert_eq!(grupos.len(), 50);
        for g in &r {
            let (pub_, sha) = match v {
                Variante::LibreFija => ("CHI2019", SHA_CHI),
                Variante::G2Fija => ("PR2005", SHA_PR),
            };
            assert_eq!(g.fuente_u.publicacion, pub_);
            assert_eq!(g.fuente_u.sha256, sha);
            assert!(g.fuente_u.version.starts_with("preprint"));
            assert_eq!(g.l_g.is_some(), v == Variante::LibreFija);
        }
    }
}

#[test]
fn libre_fija_reproduce_tablas_3_4_y_5() {
    let r = refs(Variante::LibreFija);
    let t = totales();
    let mut por_clase: BTreeMap<u8, (u64, u64, u64)> = BTreeMap::new();
    let mut por_n: BTreeMap<u32, (u64, u64, u64)> = BTreeMap::new();
    for g in &r {
        for e in [
            por_clase.entry(g.clase).or_default(),
            por_n.entry(g.n).or_default(),
        ] {
            e.0 += g.l_g.unwrap();
            e.1 += g.u_g;
            e.2 += u64::from(g.opt);
        }
    }
    for (c, (l, u, o)) in &por_clase {
        let k = c.to_string();
        assert_eq!(*l, total(&t, "libre/fija", "clase", &k, "L"), "clase {c} L");
        assert_eq!(*u, total(&t, "libre/fija", "clase", &k, "U"), "clase {c} U");
        assert_eq!(
            *o,
            total(&t, "libre/fija", "clase", &k, "opt"),
            "clase {c} opt"
        );
    }
    for (n, (l, u, o)) in &por_n {
        let k = n.to_string();
        assert_eq!(*l, total(&t, "libre/fija", "n", &k, "L"), "n {n} L");
        assert_eq!(*u, total(&t, "libre/fija", "n", &k, "U"), "n {n} U");
        assert_eq!(*o, total(&t, "libre/fija", "n", &k, "opt"), "n {n} opt");
    }
    let suma = |f: fn(&ReferenciaGrupo) -> u64| r.iter().map(f).sum::<u64>();
    assert_eq!(
        suma(|g| g.l_g.unwrap()),
        total(&t, "libre/fija", "total", "500", "L")
    );
    assert_eq!(
        suma(|g| g.u_g),
        total(&t, "libre/fija", "total", "500", "U")
    );
    assert_eq!(
        suma(|g| u64::from(g.opt)),
        total(&t, "libre/fija", "total", "500", "opt")
    );
}

#[test]
fn g2_fija_reproduce_la_media_de_la_tabla_2() {
    let r = refs(Variante::G2Fija);
    let t = totales();
    // Media de z publicada con dos decimales: Σ U_g / 500 redondeado.
    let z = &t[&("g2/fija".into(), "media".into(), "50".into(), "z".into())];
    let z100: u64 = z.replace('.', "").parse().unwrap();
    let suma_u: u64 = r.iter().map(|g| g.u_g).sum();
    // |Σ U_g / 500 − z| ≤ 0,005  ⇔  |Σ U_g − 5·z100| ≤ 2,5
    assert!(
        (suma_u * 2).abs_diff(z100 * 10) <= 5,
        "Σ U_g = {suma_u}, z = {z}"
    );
    // Media de Opt con dos decimales sobre 50 grupos: exacta.
    let o = &t[&("g2/fija".into(), "media".into(), "50".into(), "opt".into())];
    let o100: u64 = o.replace('.', "").parse().unwrap();
    let suma_o: u64 = r.iter().map(|g| u64::from(g.opt)).sum();
    assert_eq!(suma_o * 100, o100 * 50, "Σ Opt = {suma_o}, media = {o}");
}

#[test]
fn coherencia_entre_variantes() {
    let libre: BTreeMap<(u8, u32), ReferenciaGrupo> = refs(Variante::LibreFija)
        .into_iter()
        .map(|g| ((g.clase, g.n), g))
        .collect();
    for g in refs(Variante::G2Fija) {
        let l = &libre[&(g.clase, g.n)];
        // Guillotina de 2 etapas es una restricción del corte libre.
        assert!(g.u_g >= l.l_g.unwrap(), "clase {} n {}", g.clase, g.n);
        if g.tipo == TipoGrupo::OptimoDemostrado && l.tipo == TipoGrupo::OptimoDemostrado {
            assert!(g.u_g >= l.u_g, "clase {} n {}", g.clase, g.n);
        }
    }
}
