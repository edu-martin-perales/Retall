//! Datos de referencia del juez de retall (bloque 3.7 de `docs/METODO.md`).
//!
//! - [`lector`]: lector y escritor del formato `.ins2D` de 2DPackLib, y
//!   lectura de las 500 instancias CLASS, que no se versionan (se descargan
//!   con `judge/datos/descargar-class.sh`).
//! - [`referencias`]: valores de referencia publicados por grupo y variante,
//!   versionados en `judge/datos/referencias/`.
//! - [`generador`]: generadores de las clases 1–10 para el conjunto de
//!   control.
//!
//! Las fuentes, licencias y checksums están en `judge/datos/FUENTES.md`.

pub mod generador;
pub mod lector;
pub mod referencias;
