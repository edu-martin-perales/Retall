//! Instancias: carga de CLASS con verificación de checksums, conjunto de
//! control, pedidos JSON (FORMATO.md §2.3), cota de área y muestra `--fast`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use datos::generador;
use datos::lector::{self, Instancia2D, NombreClass};
use serde_json::{Value, json};

use crate::sha256;
use crate::variante::Variante;

/// Número de instancias de cada grupo (clase, n).
pub const POR_GRUPO: u8 = 10;

/// Una instancia que el juez va a resolver.
#[derive(Debug, Clone)]
pub struct Instancia {
    /// Nombre: `cl_CC_NNN_KK` (CLASS) o `ctl_CC_NNN_KK` (conjunto de control).
    pub nombre: String,
    /// Clase (1–10).
    pub clase: u8,
    /// Número de piezas del grupo.
    pub n: u32,
    /// Índice dentro del grupo.
    pub indice: u8,
    /// Si pertenece al conjunto de control (SPEC.md §2.4).
    pub control: bool,
    /// Contenido.
    pub datos: Instancia2D,
    /// Cota de área: ⌈Σ área de las piezas / área útil⌉ (márgenes 0).
    pub cota_area: u64,
}

/// Cota de área de una instancia sin márgenes: ⌈Σ área / (W × H)⌉.
///
/// # Errors
///
/// Si la plancha tiene área 0 o algún cálculo desborda.
pub fn cota_area(i: &Instancia2D) -> Result<u64, String> {
    let area = i.area_piezas().ok_or("el área de las piezas desborda")?;
    let util = u128::from(i.ancho)
        .checked_mul(u128::from(i.alto))
        .filter(|u| *u > 0)
        .ok_or("área de plancha nula o desbordada")?;
    u64::try_from(area.div_ceil(util)).map_err(|_| "cota de área fuera de rango".to_owned())
}

fn instancia(nombre: NombreClass, datos: Instancia2D, control: bool) -> Result<Instancia, String> {
    let base = nombre.archivo();
    let base = base.strip_suffix(".ins2D").unwrap_or(&base);
    let nombre_txt = if control {
        format!("ctl{}", base.strip_prefix("cl").unwrap_or(base))
    } else {
        base.to_owned()
    };
    let cota_area = cota_area(&datos).map_err(|e| format!("{nombre_txt}: {e}"))?;
    Ok(Instancia {
        nombre: nombre_txt,
        clase: nombre.clase,
        n: nombre.n,
        indice: nombre.indice,
        control,
        datos,
        cota_area,
    })
}

/// Carga las instancias CLASS de `carpeta` y verifica cada una con su SHA-256
/// del manifiesto (`judge/datos/CLASS.sha256`: líneas `<sha256>  CLASS/<archivo>`).
///
/// Falla si falta alguna instancia del manifiesto, si algún checksum no
/// coincide o si la carpeta tiene una instancia `cl_*.ins2D` que el
/// manifiesto no lista.
///
/// # Errors
///
/// Mensaje con la causa.
pub fn cargar_class(carpeta: &Path, manifiesto: &Path) -> Result<Vec<Instancia>, String> {
    let texto = fs::read_to_string(manifiesto)
        .map_err(|e| format!("no se puede leer {}: {e}", manifiesto.display()))?;
    let mut esperados = BTreeMap::new();
    for linea in texto.lines().filter(|l| !l.trim().is_empty()) {
        let (hash, ruta) = linea
            .split_once("  ")
            .ok_or_else(|| format!("línea de manifiesto no válida: {linea}"))?;
        if let Some(archivo) = ruta.strip_prefix("CLASS/")
            && archivo.ends_with(".ins2D")
        {
            esperados.insert(archivo.to_owned(), hash.to_ascii_lowercase());
        }
    }
    if esperados.is_empty() {
        return Err(format!(
            "el manifiesto {} no lista instancias",
            manifiesto.display()
        ));
    }
    if !carpeta.is_dir() {
        return Err(format!(
            "falta la carpeta de instancias {} (judge/datos/descargar-class.sh o RETALL_CLASS)",
            carpeta.display()
        ));
    }
    let entradas = fs::read_dir(carpeta)
        .map_err(|e| format!("no se puede leer {}: {e}", carpeta.display()))?;
    for e in entradas {
        let e = e.map_err(|e| format!("no se puede leer {}: {e}", carpeta.display()))?;
        let nombre = e.file_name().to_string_lossy().into_owned();
        if nombre.starts_with("cl_")
            && nombre.ends_with(".ins2D")
            && !esperados.contains_key(&nombre)
        {
            return Err(format!("{nombre} no está en el manifiesto"));
        }
    }
    let mut salida = Vec::with_capacity(esperados.len());
    for (archivo, hash) in &esperados {
        let ruta = carpeta.join(archivo);
        let bytes = fs::read(&ruta).map_err(|e| format!("falta {}: {e}", ruta.display()))?;
        let obtenido = sha256::hex(&bytes);
        if &obtenido != hash {
            return Err(format!(
                "checksum de {archivo}: esperado {hash}, obtenido {obtenido}"
            ));
        }
        let texto = String::from_utf8(bytes).map_err(|_| format!("{archivo} no es UTF-8"))?;
        let datos = lector::leer(&texto).map_err(|e| format!("{archivo}: {e}"))?;
        let nombre = NombreClass::leer(archivo).map_err(|e| format!("{archivo}: {e}"))?;
        salida.push(instancia(nombre, datos, false)?);
    }
    Ok(salida)
}

/// Genera el conjunto de control (SPEC.md §2.4) con la semilla secreta.
///
/// # Errors
///
/// Si `por_grupo` no está en 1–99 o alguna instancia no es válida.
pub fn control(semilla: u64, por_grupo: u8) -> Result<Vec<Instancia>, String> {
    generador::conjunto(semilla, por_grupo)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|(n, d)| instancia(n, d, true))
        .collect()
}

/// Pedido JSON de una instancia en una variante (FORMATO.md §2.3).
///
/// # Errors
///
/// Si alguna línea de piezas tiene demanda mínima distinta de la máxima o
/// nula: el pedido no puede representarla.
pub fn pedido(i: &Instancia, v: Variante) -> Result<Value, String> {
    let mut piezas = Vec::with_capacity(i.datos.piezas.len());
    for (k, p) in i.datos.piezas.iter().enumerate() {
        if p.demanda_min != p.demanda_max || p.demanda_min == 0 {
            return Err(format!(
                "{}: la pieza {} tiene demanda {}..{}",
                i.nombre, p.id, p.demanda_min, p.demanda_max
            ));
        }
        piezas.push(json!({
            "id": format!("p{}", k + 1),
            "ancho": p.ancho,
            "alto": p.alto,
            "cantidad": p.demanda_min,
            "giro": v.giro(),
        }));
    }
    Ok(json!({
        "formato": "retall-pedido/1",
        "id": caso(&i.nombre, v),
        "unidad": "u",
        "plancha": { "ancho": i.datos.ancho, "alto": i.datos.alto },
        "kerf": 0,
        "corte": v.corte(),
        "piezas": piezas,
    }))
}

/// Nombre de caso: `<instancia>.<variante>`, que es también el `id` del pedido.
#[must_use]
pub fn caso(instancia: &str, v: Variante) -> String {
    format!("{instancia}.{}", v.nombre())
}

/// Muestra `--fast` de un agente (SPEC.md §2.5): una instancia por clase y
/// variante, así que es determinista y estratificada. Para la clase c y la
/// variante v se toma la instancia j = (agente + 13·c + 29·v) mod 50 del
/// grupo de la clase (j / 10 da el tamaño y j mod 10 el índice). Dos agentes
/// cuyo número difiere módulo 50 no comparten ninguna instancia en ningún
/// estrato, y los agentes 0–49 cubren las 500 × 4.
///
/// Devuelve pares (posición en `instancias`, variante), ordenados.
///
/// # Errors
///
/// Si falta alguna instancia que la muestra necesita.
pub fn muestra(
    instancias: &[Instancia],
    agente: u64,
    variantes: &[Variante],
) -> Result<Vec<(usize, Variante)>, String> {
    let mut salida = Vec::new();
    for clase in 1u8..=10 {
        for &v in variantes {
            let j = (agente % 50 + 13 * u64::from(clase) + 29 * v.indice()) % 50;
            let n = generador::TAMANOS
                .get(usize::try_from(j / 10).map_err(|e| e.to_string())?)
                .copied()
                .ok_or("tamaño fuera de rango")?;
            let indice = u8::try_from(j % 10 + 1).map_err(|e| e.to_string())?;
            let pos = instancias
                .iter()
                .position(|i| !i.control && i.clase == clase && i.n == n && i.indice == indice)
                .ok_or_else(|| {
                    format!("falta la instancia de clase {clase}, n = {n}, índice {indice}")
                })?;
            salida.push((pos, v));
        }
    }
    salida.sort();
    salida.dedup();
    Ok(salida)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sintetica(clase: u8, n: u32, indice: u8) -> Instancia {
        let t = "2\n10 10\n1 5 5 1 1 0\n2 6 6 1 1 0\n";
        instancia(
            NombreClass { clase, n, indice },
            lector::leer(t).unwrap(),
            false,
        )
        .unwrap()
    }

    fn todas() -> Vec<Instancia> {
        let mut v = Vec::new();
        for c in 1..=10 {
            for n in generador::TAMANOS {
                for k in 1..=10 {
                    v.push(sintetica(c, n, k));
                }
            }
        }
        v
    }

    #[test]
    fn cota_de_area_redondea_hacia_arriba() {
        // 25 + 36 = 61 sobre 100: 1 plancha.
        assert_eq!(sintetica(1, 20, 1).cota_area, 1);
        let t = "1\n10 10\n1 10 10 1 1 0\n";
        assert_eq!(cota_area(&lector::leer(t).unwrap()).unwrap(), 1);
        let t = "2\n10 10\n1 10 10 1 1 0\n2 1 1 1 1 0\n";
        assert_eq!(cota_area(&lector::leer(t).unwrap()).unwrap(), 2);
    }

    #[test]
    fn pedido_segun_formato() {
        let i = sintetica(3, 40, 7);
        let p = pedido(&i, Variante::G290).unwrap();
        assert_eq!(p["id"], "cl_03_040_07.g2-90");
        assert_eq!(p["corte"], "g2");
        assert_eq!(p["kerf"], 0);
        assert_eq!(p["piezas"][1]["id"], "p2");
        assert_eq!(p["piezas"][1]["giro"], "giro90");
        assert!(p["plancha"].get("margenes").is_none());
    }

    #[test]
    fn muestras_estratificadas_y_disjuntas() {
        let ins = todas();
        let a = muestra(&ins, 0, &Variante::TODAS).unwrap();
        let b = muestra(&ins, 1, &Variante::TODAS).unwrap();
        assert_eq!(a.len(), 40);
        assert_eq!(a, muestra(&ins, 0, &Variante::TODAS).unwrap());
        assert!(a.iter().all(|x| !b.contains(x)));
        // Una por clase y variante.
        for c in 1..=10 {
            for v in Variante::TODAS {
                assert_eq!(
                    a.iter()
                        .filter(|(p, w)| ins[*p].clase == c && *w == v)
                        .count(),
                    1
                );
            }
        }
        // Los agentes 0–49 cubren todo.
        let mut todo = std::collections::BTreeSet::new();
        for k in 0..50 {
            todo.extend(muestra(&ins, k, &Variante::TODAS).unwrap());
        }
        assert_eq!(todo.len(), 2000);
    }

    #[test]
    fn manifiesto_verificado() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp/manifiesto");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let t = "1\n10 10\n1 5 5 1 1 0\n";
        fs::write(dir.join("cl_01_020_01.ins2D"), t).unwrap();
        let m = dir.join("m.sha256");
        fs::write(
            &m,
            format!("{}  CLASS/cl_01_020_01.ins2D\n", sha256::hex(t.as_bytes())),
        )
        .unwrap();
        assert_eq!(cargar_class(&dir, &m).unwrap().len(), 1);
        fs::write(dir.join("cl_01_020_01.ins2D"), "1\n10 10\n1 5 6 1 1 0\n").unwrap();
        assert!(cargar_class(&dir, &m).unwrap_err().contains("checksum"));
        fs::write(
            &m,
            format!("{}  CLASS/cl_01_020_02.ins2D\n", "0".repeat(64)),
        )
        .unwrap();
        assert!(cargar_class(&dir, &m).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
