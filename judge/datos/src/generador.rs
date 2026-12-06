//! Generadores de las clases 1–10 para el conjunto de control (SPEC.md §2.4,
//! cuestión A9).
//!
//! Fuente: fuente secundaria Blum, Schmid y Baumgartner, arXiv 1209.0880v1
//! (`blum-schmid-2012-clases-arxiv.pdf`, SHA-256
//! `d16a3f06eaa868eb68a29c1e64cf3610f071a4ee84b28877965c54244aaaa238`):
//! tabla 1 (clases I–VI, Berkey y Wang) y tablas 2 y 3 (clases VII–X,
//! Martello y Vigo). No son los artículos originales de Berkey y Wang (1987)
//! ni de Martello y Vigo (1998), que no se han podido consultar.
//!
//! Decisiones de interpretación (anotadas en `judge/datos/FUENTES.md`):
//!
//! - Los límites fraccionarios (2/3·W, 1/2·W) se redondean hacia abajo:
//!   ⌊2·100/3⌋ = 66. Las instancias CLASS de 2DPackLib contienen piezas con
//!   lado 66 en los tipos 1 y 2, que el redondeo hacia arriba excluiría.
//! - Los porcentajes de la tabla 3 se aplican como probabilidades por pieza
//!   (0,7 / 0,1 / 0,1 / 0,1), como dice el preprint de Puchinger y Raidl
//!   (2005, p. 23): en las instancias CLASS el número de piezas del tipo
//!   dominante varía entre instancias del mismo grupo.
//!
//! Cada pieza tiene demanda 1, como en CLASS. Todo sale de un ChaCha8
//! sembrado: la misma semilla da la misma instancia en todas las plataformas.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::lector::{Instancia2D, NombreClass, Pieza};

/// Tamaños de grupo de CLASS (número de piezas por instancia).
pub const TAMANOS: [u32; 5] = [20, 40, 60, 80, 100];

/// Error del generador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorGenerador(pub String);

impl std::fmt::Display for ErrorGenerador {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "generador: {}", self.0)
    }
}

impl std::error::Error for ErrorGenerador {}

/// Intervalo cerrado de enteros `[min, max]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rango {
    /// Mínimo.
    pub min: u64,
    /// Máximo.
    pub max: u64,
}

const fn r(min: u64, max: u64) -> Rango {
    Rango { min, max }
}

/// Parámetros de las clases 1–6 (Berkey y Wang): rango común de `w_j` y
/// `h_j` y lado de la plancha cuadrada (Blum y Schmid, tabla 1).
pub const CLASES_BW: [(Rango, u64); 6] = [
    (r(1, 10), 10),
    (r(1, 10), 30),
    (r(1, 35), 40),
    (r(1, 35), 100),
    (r(1, 100), 100),
    (r(1, 100), 300),
];

/// Lado de la plancha cuadrada de las clases 7–10 (Blum y Schmid, tabla 2).
pub const LADO_MV: u64 = 100;

/// Rangos (ancho, alto) de los tipos de pieza 1–4 de Martello y Vigo para una
/// plancha W × H (Blum y Schmid, tabla 2), con los límites fraccionarios
/// redondeados hacia abajo.
#[must_use]
pub fn tipos_mv(ancho: u64, alto: u64) -> [(Rango, Rango); 4] {
    let dos_tercios = |x: u64| x.saturating_mul(2) / 3;
    let mitad = |x: u64| x / 2;
    [
        (r(dos_tercios(ancho), ancho), r(1, mitad(alto))),
        (r(1, mitad(ancho)), r(dos_tercios(alto), alto)),
        (r(mitad(ancho), ancho), r(mitad(alto), alto)),
        (r(1, mitad(ancho)), r(1, mitad(alto))),
    ]
}

/// Generador uniforme de enteros a partir de un ChaCha8 sembrado.
struct Azar(ChaCha8Rng);

impl Azar {
    /// Entero en `[rango.min, rango.max]` por multiplicación y desplazamiento
    /// (independiente de la plataforma).
    fn en(&mut self, rango: Rango) -> Result<u64, ErrorGenerador> {
        let ancho = rango
            .max
            .checked_sub(rango.min)
            .and_then(|d| u128::from(d).checked_add(1))
            .ok_or_else(|| ErrorGenerador(format!("rango vacío {rango:?}")))?;
        let desplazado = (u128::from(self.0.next_u64()) * ancho) >> 64;
        let d = u64::try_from(desplazado).map_err(|_| ErrorGenerador("rango".into()))?;
        rango
            .min
            .checked_add(d)
            .ok_or_else(|| ErrorGenerador("desbordamiento".into()))
    }
}

/// Mezcla la semilla del conjunto con (clase, n, índice) para obtener la
/// semilla de una instancia (SplitMix64; la aritmética modular es
/// intencionada).
#[must_use]
pub fn semilla_instancia(semilla: u64, nombre: NombreClass) -> u64 {
    let mut z = semilla;
    for v in [
        u64::from(nombre.clase),
        u64::from(nombre.n),
        u64::from(nombre.indice),
    ] {
        z = z.wrapping_add(v).wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
    }
    z
}

/// Ancho y alto de una pieza de la clase `clase` (1–10).
fn dimensiones(clase: u8, azar: &mut Azar) -> Result<(u64, u64), ErrorGenerador> {
    let indice = usize::from(clase)
        .checked_sub(1)
        .ok_or_else(|| ErrorGenerador(format!("clase {clase} fuera de 1–10")))?;
    if let Some(&(rango, _)) = CLASES_BW.get(indice) {
        return Ok((azar.en(rango)?, azar.en(rango)?));
    }
    let dominante = indice
        .checked_sub(CLASES_BW.len())
        .filter(|&t| t < 4)
        .ok_or_else(|| ErrorGenerador(format!("clase {clase} fuera de 1–10")))?;
    // 0..=6: tipo dominante (probabilidad 0,7); 7, 8, 9: cada uno de los
    // otros tres tipos, en orden (0,1 cada uno).
    let sorteo = azar.en(r(0, 9))?;
    let t = match sorteo.checked_sub(7) {
        None => dominante,
        Some(k) => (0..4usize)
            .filter(|&t| t != dominante)
            .nth(usize::try_from(k).map_err(|_| ErrorGenerador("tipo".into()))?)
            .ok_or_else(|| ErrorGenerador("tipo".into()))?,
    };
    let (rw, rh) = tipos_mv(LADO_MV, LADO_MV)[t];
    Ok((azar.en(rw)?, azar.en(rh)?))
}

/// Genera una instancia de la clase `clase` (1–10) con `n` piezas a partir
/// de `semilla`.
///
/// # Errors
///
/// [`ErrorGenerador`] si la clase no está en 1–10 o `n` es 0.
///
/// # Examples
///
/// ```
/// let i = datos::generador::generar(5, 20, 42)?;
/// assert_eq!((i.ancho, i.alto, i.piezas.len()), (100, 100, 20));
/// assert_eq!(i, datos::generador::generar(5, 20, 42)?);
/// # Ok::<(), datos::generador::ErrorGenerador>(())
/// ```
pub fn generar(clase: u8, n: u32, semilla: u64) -> Result<Instancia2D, ErrorGenerador> {
    if n == 0 {
        return Err(ErrorGenerador("n debe ser ≥ 1".into()));
    }
    if !(1..=10).contains(&clase) {
        return Err(ErrorGenerador(format!("clase {clase} fuera de 1–10")));
    }
    let mut azar = Azar(ChaCha8Rng::seed_from_u64(semilla));
    let lado = match CLASES_BW.get(usize::from(clase) - 1) {
        Some(&(_, lado)) => lado,
        None => LADO_MV,
    };
    let mut piezas = Vec::new();
    for id in 1..=u64::from(n) {
        let (ancho, alto) = dimensiones(clase, &mut azar)?;
        piezas.push(Pieza {
            id,
            ancho,
            alto,
            demanda_min: 1,
            demanda_max: 1,
            beneficio: 0,
        });
    }
    Ok(Instancia2D {
        ancho: lado,
        alto: lado,
        piezas,
    })
}

/// Genera un conjunto de control: `por_grupo` instancias de cada clase 1–10 y
/// cada tamaño de [`TAMANOS`], con nombres `cl_CC_NNN_KK`.
///
/// # Errors
///
/// [`ErrorGenerador`] si `por_grupo` no está en 1–99.
pub fn conjunto(
    semilla: u64,
    por_grupo: u8,
) -> Result<Vec<(NombreClass, Instancia2D)>, ErrorGenerador> {
    if !(1..=99).contains(&por_grupo) {
        return Err(ErrorGenerador("por_grupo debe estar en 1–99".into()));
    }
    let mut salida = Vec::new();
    for clase in 1..=10 {
        for n in TAMANOS {
            for indice in 1..=por_grupo {
                let nombre = NombreClass { clase, n, indice };
                let i = generar(clase, n, semilla_instancia(semilla, nombre))?;
                salida.push((nombre, i));
            }
        }
    }
    Ok(salida)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn determinista_y_sensible_a_la_semilla() {
        assert_eq!(generar(7, 100, 1).unwrap(), generar(7, 100, 1).unwrap());
        assert_ne!(generar(7, 100, 1).unwrap(), generar(7, 100, 2).unwrap());
        let a = conjunto(9, 2).unwrap();
        assert_eq!(a.len(), 100);
        assert_eq!(a, conjunto(9, 2).unwrap());
    }

    #[test]
    fn clases_bw_respetan_tabla_1() {
        for clase in 1..=6u8 {
            let (rango, lado) = CLASES_BW[usize::from(clase - 1)];
            let mut vistos = (u64::MAX, 0u64);
            for s in 0..50 {
                let i = generar(clase, 100, s).unwrap();
                assert_eq!((i.ancho, i.alto), (lado, lado));
                for p in &i.piezas {
                    for v in [p.ancho, p.alto] {
                        assert!(rango.min <= v && v <= rango.max);
                        vistos = (vistos.0.min(v), vistos.1.max(v));
                    }
                }
            }
            assert_eq!(vistos, (rango.min, rango.max), "clase {clase}");
        }
    }

    #[test]
    fn clases_mv_respetan_tablas_2_y_3() {
        let tipos = tipos_mv(100, 100);
        assert_eq!(tipos[0], (r(66, 100), r(1, 50)));
        assert_eq!(tipos[1], (r(1, 50), r(66, 100)));
        assert_eq!(tipos[2], (r(50, 100), r(50, 100)));
        assert_eq!(tipos[3], (r(1, 50), r(1, 50)));
        let de_tipo = |t: usize, w: u64, h: u64| {
            let (rw, rh) = tipos[t];
            rw.min <= w && w <= rw.max && rh.min <= h && h <= rh.max
        };
        for clase in 7..=10u8 {
            let dominante = usize::from(clase - 7);
            let (mut total, mut dom) = (0u32, 0u32);
            for s in 0..100 {
                let i = generar(clase, 100, s).unwrap();
                assert_eq!((i.ancho, i.alto), (100, 100));
                for p in &i.piezas {
                    assert!((0..4).any(|t| de_tipo(t, p.ancho, p.alto)));
                    total += 1;
                    dom += u32::from(de_tipo(dominante, p.ancho, p.alto));
                }
            }
            // 10 000 piezas, p ≥ 0,7: muy por encima de 6 500.
            assert!(dom * 100 >= total * 65, "clase {clase}: {dom}/{total}");
        }
    }

    #[test]
    fn errores() {
        assert!(generar(0, 20, 1).is_err());
        assert!(generar(11, 20, 1).is_err());
        assert!(generar(1, 0, 1).is_err());
        assert!(conjunto(1, 0).is_err());
    }
}
