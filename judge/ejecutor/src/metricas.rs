//! Métricas de SPEC.md §2.4 y comprobaciones de integridad del ejecutor.

use std::collections::BTreeMap;

use datos::referencias::{ReferenciaGrupo, TipoGrupo};
use serde_json::{Value, json};

use crate::conjunto::POR_GRUPO;
use crate::variante::Variante;

/// Resultado de una instancia en una variante.
#[derive(Debug, Clone)]
pub struct Resultado {
    /// Nombre de la instancia.
    pub instancia: String,
    /// Clase.
    pub clase: u8,
    /// Tamaño del grupo.
    pub n: u32,
    /// Índice dentro del grupo.
    pub indice: u8,
    /// Si es del conjunto de control.
    pub control: bool,
    /// Variante.
    pub variante: Variante,
    /// Cota de área calculada por el juez.
    pub cota_area: u64,
    /// Planchas, solo si la solución es válida.
    pub planchas: Option<u64>,
    /// `VALID`, el código del validador (`F`, `R1`…), `SOLVER`, `HILOS` o `JUEZ`.
    pub codigo: String,
    /// Motivo del rechazo.
    pub motivo: String,
    /// Tiempo de reloj.
    pub reloj_ms: u64,
    /// Tiempo de CPU, si se midió.
    pub cpu_ms: Option<u64>,
}

/// Porcentaje de una fracción con dos decimales, truncando hacia −∞: el
/// aprovechamiento (FORMATO.md §4) y la métrica secundaria. Los gaps usan
/// [`porcentaje_gap`].
///
/// # Examples
///
/// ```
/// use ejecutor::metricas::porcentaje;
/// assert_eq!(porcentaje(460_000, 1_319_200), "34.86%");
/// assert_eq!(porcentaje(-1, 300), "-0.34%");
/// assert_eq!(porcentaje(1, 0), "n/d");
/// ```
#[must_use]
pub fn porcentaje(num: i128, den: i128) -> String {
    if den <= 0 {
        return "n/d".into();
    }
    let Some(c) = num.checked_mul(10_000).map(|x| x.div_euclid(den)) else {
        return "n/d".into();
    };
    centesimas(c)
}

/// Porcentaje de un gap con dos decimales, redondeando hacia +∞ (el sentido
/// desfavorable: nunca se muestra un gap mejor que el real).
///
/// # Examples
///
/// ```
/// use ejecutor::metricas::porcentaje_gap;
/// assert_eq!(porcentaje_gap(1, 300), "0.34%");
/// assert_eq!(porcentaje_gap(-1, 300), "-0.33%");
/// assert_eq!(porcentaje_gap(1, 1), "100.00%");
/// assert_eq!(porcentaje_gap(1, 0), "n/d");
/// ```
#[must_use]
pub fn porcentaje_gap(num: i128, den: i128) -> String {
    if den <= 0 {
        return "n/d".into();
    }
    let Some(c) = num.checked_mul(10_000).and_then(|x| {
        let c = x.div_euclid(den);
        if x.rem_euclid(den) == 0 {
            Some(c)
        } else {
            c.checked_add(1)
        }
    }) else {
        return "n/d".into();
    };
    centesimas(c)
}

/// `c` centésimas de punto porcentual como texto (`-0.33%`).
fn centesimas(c: i128) -> String {
    let signo = if c < 0 { "-" } else { "" };
    let a = c.unsigned_abs();
    format!("{signo}{}.{:02}%", a / 100, a % 100)
}

/// Suma de planchas frente a suma de referencias sobre un conjunto de
/// elementos (instancias o grupos): gap = (Σ planchas − Σ ref) / Σ ref.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Agregado {
    /// Σ planchas.
    pub planchas: u64,
    /// Σ referencia.
    pub referencia: u64,
    /// Número de elementos sumados.
    pub elementos: u64,
}

impl Agregado {
    fn sumar(&mut self, planchas: u64, referencia: u64) -> Result<(), String> {
        let d = "desbordamiento en las métricas";
        self.planchas = self.planchas.checked_add(planchas).ok_or(d)?;
        self.referencia = self.referencia.checked_add(referencia).ok_or(d)?;
        self.elementos = self.elementos.checked_add(1).ok_or(d)?;
        Ok(())
    }

    /// Gap en porcentaje, redondeado hacia +∞ (`n/d` si no hay elementos).
    #[must_use]
    pub fn gap(&self) -> String {
        porcentaje_gap(
            i128::from(self.planchas) - i128::from(self.referencia),
            i128::from(self.referencia),
        )
    }

    fn json(&self) -> Value {
        json!({
            "planchas": self.planchas,
            "referencia": self.referencia,
            "elementos": self.elementos,
            "gap": self.gap(),
        })
    }
}

/// Grupos que cumplen la métrica secundaria (Σ planchas ≤ U_g) sobre el total.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cuenta {
    /// Grupos con Σ planchas ≤ U_g.
    pub cumplen: u64,
    /// Grupos considerados.
    pub total: u64,
}

impl Cuenta {
    /// `cumplen/total (porcentaje)`.
    #[must_use]
    pub fn texto(&self) -> String {
        format!(
            "{}/{} ({})",
            self.cumplen,
            self.total,
            porcentaje(i128::from(self.cumplen), i128::from(self.total))
        )
    }

    fn json(&self) -> Value {
        json!({ "cumplen": self.cumplen, "total": self.total, "porcentaje": porcentaje(i128::from(self.cumplen), i128::from(self.total)) })
    }
}

/// Métricas de un conjunto de instancias y grupos de una variante.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metricas {
    /// Instancias con solución válida.
    pub validas: u64,
    /// Instancias ejecutadas.
    pub instancias: u64,
    /// Gap frente a la cota de área, sobre las instancias válidas.
    pub area: Agregado,
    /// Grupos completos (las 10 instancias, todas válidas).
    pub grupos_completos: u64,
    /// (a) Gap frente a U_g, grupos de tipo óptimo demostrado.
    pub optimo: Agregado,
    /// (b) Gap frente a U_g, grupos de tipo mejor conocida.
    pub mejor_conocida: Agregado,
    /// (c) Gap frente a Σ L_g, grupos con L_g publicado.
    pub frente_l: Agregado,
    /// Secundaria en grupos de tipo óptimo demostrado.
    pub secundaria_optimo: Cuenta,
    /// Secundaria en grupos de tipo mejor conocida.
    pub secundaria_mejor: Cuenta,
    /// g2: gap frente a L_g del problema libre con la misma rotación.
    pub relajada_l: Agregado,
    /// g2: gap frente a la suma de cotas de área, en los demás grupos.
    pub relajada_area: Agregado,
}

impl Metricas {
    /// Representación JSON.
    #[must_use]
    pub fn json(&self) -> Value {
        json!({
            "validas": self.validas,
            "instancias": self.instancias,
            "gap_area": self.area.json(),
            "grupos_completos": self.grupos_completos,
            "gap_optimo": self.optimo.json(),
            "gap_mejor_conocida": self.mejor_conocida.json(),
            "gap_l": self.frente_l.json(),
            "secundaria_optimo": self.secundaria_optimo.json(),
            "secundaria_mejor_conocida": self.secundaria_mejor.json(),
            "gap_relajada_l": self.relajada_l.json(),
            "gap_relajada_area": self.relajada_area.json(),
        })
    }
}

/// Métricas de una variante: total y por clase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetricasVariante {
    /// Variante.
    pub variante: Variante,
    /// Totales de la variante (nunca se agregan entre variantes).
    pub total: Metricas,
    /// Desglose por clase.
    pub por_clase: BTreeMap<u8, Metricas>,
    /// Conjunto de control: gap frente a la cota de área, aparte.
    pub control: Metricas,
}

impl MetricasVariante {
    /// Representación JSON.
    #[must_use]
    pub fn json(&self) -> Value {
        let clases: serde_json::Map<String, Value> = self
            .por_clase
            .iter()
            .map(|(c, m)| (format!("{c:02}"), m.json()))
            .collect();
        json!({
            "variante": self.variante.nombre(),
            "total": self.total.json(),
            "por_clase": clases,
            "control": self.control.json(),
        })
    }
}

fn buscar(
    refs: &[ReferenciaGrupo],
    v: Option<datos::referencias::Variante>,
    clase: u8,
    n: u32,
) -> Option<&ReferenciaGrupo> {
    let v = v?;
    refs.iter()
        .find(|r| r.variante == v && r.clase == clase && r.n == n)
}

/// Calcula las métricas de cada variante y las comprobaciones de integridad
/// de SPEC.md §2.4. Devuelve también los errores del juez: una instancia con
/// menos planchas que su cota de área, un grupo que suma menos que L_g (de
/// su variante o, en g2, del problema libre con la misma rotación) o un
/// grupo de tipo óptimo que suma menos que U_g.
#[must_use]
pub fn calcular(
    resultados: &[Resultado],
    refs: &[ReferenciaGrupo],
    variantes: &[Variante],
) -> (Vec<MetricasVariante>, Vec<String>) {
    let mut errores = Vec::new();
    let mut salida = Vec::new();
    for &v in variantes {
        let mut total = Metricas::default();
        let mut control = Metricas::default();
        let mut por_clase: BTreeMap<u8, Metricas> = BTreeMap::new();
        let mut grupos: BTreeMap<(u8, u32), Vec<&Resultado>> = BTreeMap::new();
        for r in resultados.iter().filter(|r| r.variante == v) {
            let destinos: Vec<&mut Metricas> = if r.control {
                vec![&mut control]
            } else {
                grupos.entry((r.clase, r.n)).or_default().push(r);
                vec![&mut total, por_clase.entry(r.clase).or_default()]
            };
            for m in destinos {
                m.instancias += 1;
                if let Some(p) = r.planchas {
                    m.validas += 1;
                    if let Err(e) = m.area.sumar(p, r.cota_area) {
                        errores.push(e);
                    }
                }
            }
            if let Some(p) = r.planchas
                && p < r.cota_area
            {
                errores.push(format!(
                    "{}.{} usa {p} planchas, menos que su cota de área {}",
                    r.instancia,
                    v.nombre(),
                    r.cota_area
                ));
            }
        }
        for ((clase, n), rs) in &grupos {
            let mut indices: Vec<u8> = rs.iter().map(|r| r.indice).collect();
            indices.sort_unstable();
            indices.dedup();
            let completo = indices.len() == usize::from(POR_GRUPO)
                && rs.len() == usize::from(POR_GRUPO)
                && rs.iter().all(|r| r.planchas.is_some());
            if !completo {
                continue;
            }
            let suma: u64 = rs.iter().filter_map(|r| r.planchas).sum();
            let cotas: u64 = rs.iter().map(|r| r.cota_area).sum();
            let propia = buscar(refs, v.referencia(), *clase, *n);
            let libre = v
                .libre_misma_rotacion()
                .and_then(|l| buscar(refs, l.referencia(), *clase, *n));
            let grupo = format!("grupo clase {clase} n = {n} de {}", v.nombre());
            for m in [&mut total, por_clase.entry(*clase).or_default()] {
                m.grupos_completos += 1;
                let mut r: Result<(), String> = Ok(());
                if let Some(g) = propia {
                    let (agr, sec) = match g.tipo {
                        TipoGrupo::OptimoDemostrado => (&mut m.optimo, &mut m.secundaria_optimo),
                        TipoGrupo::MejorConocida => {
                            (&mut m.mejor_conocida, &mut m.secundaria_mejor)
                        }
                    };
                    r = r.and(agr.sumar(suma, g.u_g));
                    sec.total += 1;
                    if suma <= g.u_g {
                        sec.cumplen += 1;
                    }
                    if let Some(l) = g.l_g {
                        r = r.and(m.frente_l.sumar(suma, l));
                    }
                }
                if v.libre_misma_rotacion().is_some() {
                    r = r.and(match libre.and_then(|g| g.l_g) {
                        Some(l) => m.relajada_l.sumar(suma, l),
                        None => m.relajada_area.sumar(suma, cotas),
                    });
                }
                if let Err(e) = r {
                    errores.push(e);
                }
            }
            if let Some(g) = propia {
                if g.l_g.is_some_and(|l| suma < l) {
                    errores.push(format!("{grupo} suma {suma}, menos que L_g"));
                }
                if g.tipo == TipoGrupo::OptimoDemostrado && suma < g.u_g {
                    errores.push(format!(
                        "{grupo} suma {suma}, menos que U_g = {} de un grupo de óptimo demostrado",
                        g.u_g
                    ));
                }
            }
            if let Some(l) = libre.and_then(|g| g.l_g)
                && suma < l
            {
                errores.push(format!(
                    "{grupo} suma {suma}, menos que L_g = {l} del problema libre"
                ));
            }
        }
        salida.push(MetricasVariante {
            variante: v,
            total,
            por_clase,
            control,
        });
    }
    (salida, errores)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn res(clase: u8, n: u32, indice: u8, v: Variante, p: u64, cota: u64) -> Resultado {
        Resultado {
            instancia: format!("cl_{clase:02}_{n:03}_{indice:02}"),
            clase,
            n,
            indice,
            control: false,
            variante: v,
            cota_area: cota,
            planchas: Some(p),
            codigo: "VALID".into(),
            motivo: String::new(),
            reloj_ms: 0,
            cpu_ms: None,
        }
    }

    #[test]
    fn porcentajes() {
        assert_eq!(porcentaje(1_774_700, 3_298_000), "53.81%");
        assert_eq!(porcentaje(1, 1), "100.00%");
        assert_eq!(porcentaje(0, 5), "0.00%");
    }

    #[test]
    fn grupo_completo_frente_a_referencias() {
        let refs = datos::referencias::todas().unwrap();
        // Clase 1, n = 20, libre/fija: U = L = 71, óptimo demostrado.
        let mut rs: Vec<Resultado> = (1..=10)
            .map(|k| res(1, 20, k, Variante::LibreFija, 8, 7))
            .collect();
        let (m, e) = calcular(&rs, &refs, &[Variante::LibreFija]);
        assert!(e.is_empty(), "{e:?}");
        let t = &m[0].total;
        assert_eq!(t.grupos_completos, 1);
        assert_eq!(
            t.optimo,
            Agregado {
                planchas: 80,
                referencia: 71,
                elementos: 1
            }
        );
        // 9/71 = 12.676…%: hacia +∞.
        assert_eq!(t.optimo.gap(), "12.68%");
        assert_eq!(
            t.secundaria_optimo,
            Cuenta {
                cumplen: 0,
                total: 1
            }
        );
        assert_eq!(t.frente_l.referencia, 71);
        assert_eq!(
            t.area,
            Agregado {
                planchas: 80,
                referencia: 70,
                elementos: 10
            }
        );
        // Un grupo de óptimo demostrado que suma menos que U_g es un error del juez.
        for r in &mut rs {
            r.planchas = Some(7);
        }
        let (_, e) = calcular(&rs, &refs, &[Variante::LibreFija]);
        assert_eq!(e.len(), 2, "{e:?}");
        // Una instancia bajo su cota de área, también.
        rs[0].planchas = Some(6);
        let (_, e) = calcular(&rs[..1], &refs, &[Variante::LibreFija]);
        assert_eq!(e.len(), 1);
    }

    #[test]
    fn g2_usa_la_cota_relajada() {
        let refs = datos::referencias::todas().unwrap();
        let rs: Vec<Resultado> = (1..=10)
            .flat_map(|k| {
                [
                    res(1, 20, k, Variante::G2Fija, 8, 7),
                    res(1, 20, k, Variante::G290, 8, 7),
                ]
            })
            .collect();
        let (m, e) = calcular(&rs, &refs, &[Variante::G2Fija, Variante::G290]);
        assert!(e.is_empty(), "{e:?}");
        assert_eq!(m[0].total.relajada_l.referencia, 71);
        assert_eq!(m[0].total.relajada_area.elementos, 0);
        assert_eq!(m[1].total.relajada_area.referencia, 70);
        assert_eq!(m[1].total.optimo.elementos, 0);
    }

    #[test]
    fn grupo_incompleto_no_cuenta() {
        let refs = datos::referencias::todas().unwrap();
        let mut rs: Vec<Resultado> = (1..=10)
            .map(|k| res(1, 20, k, Variante::LibreFija, 8, 7))
            .collect();
        rs[3].planchas = None;
        let (m, _) = calcular(&rs, &refs, &[Variante::LibreFija]);
        assert_eq!(m[0].total.grupos_completos, 0);
        assert_eq!(m[0].total.validas, 9);
    }
}
