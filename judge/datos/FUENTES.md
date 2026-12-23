# judge/datos — fuentes, licencias y checksums

Bloque 3.7 de `docs/METODO.md`. Importado el 6/12/2026. Solo hay valores publicados, nunca soluciones.

## Contenido

| Ruta | Qué es | En git |
| --- | --- | --- |
| `referencias/libre-fija.tsv` | U_g y L_g por grupo (clase, n), libre/fija | Sí |
| `referencias/g2-fija.tsv` | Media z y Opt por grupo, g2/fija (U_g = z × 10 lo calcula el importador) | Sí |
| `referencias/totales.tsv` | Totales y medias que publican las fuentes, para comprobar la transcripción | Sí |
| `referencias/emparejamiento.tsv` | Lc (Côté et al.) y L0 (Puchinger y Raidl) por grupo, para emparejar las clases con las instancias | Sí |
| `CLASS.sha256` | SHA-256 de `CLASS.zip` y de cada uno de sus 501 archivos | Sí |
| `descargar-class.sh` | Descarga `CLASS.zip`, verifica los checksums y deja las instancias en `instancias/CLASS/` | Sí |
| `instancias/` | Las 500 instancias CLASS | **No** (`.gitignore`) |
| `src/lector.rs` | Lector y escritor del formato `.ins2D` de 2DPackLib | Sí |
| `src/referencias.rs` | Importador de los TSV (SPEC.md §2.4) | Sí |
| `src/generador.rs`, `src/main.rs` | Generadores de las clases 1–10 y binario `generar-control` | Sí |

Columnas de los TSV de referencias: `variante clase n magnitud forma publicado tipo opt publicacion version archivo sha256 tabla fila columna`. Una fila por valor. `fila` es la fila de datos dentro de la tabla, contando desde 1 (clase 1, n = 20 es la fila 1; clase 10, n = 100 es la 50). `tipo` es «óptimo demostrado», «mejor conocida» o «cota inferior»; el importador lo recalcula y falla si no coincide.

## Conjunto de instancias

**CLASS de 2DPackLib** (biblioteca 2DPackLib, OR Group de la Universidad de Bolonia). 500 instancias: clases 1–10 × n ∈ {20, 40, 60, 80, 100} × 10.

- Origen: <https://site.unibo.it/operations-research/en/research/2dpacklib/class.zip/@@download/file/CLASS.zip>
- SHA-256 de `CLASS.zip`: `9f5ca94d6a9ee5c9273302b8fbddf028c3f6a1d595e80622aafe79ec55589f9c` (descargado el 6/12/2026). Los de cada archivo, en `CLASS.sha256`.
- Licencia: **no declarada**. Por decisión de Edu (6/12/2026, cuestión A8) no se redistribuye: se descarga con `descargar-class.sh`, que verifica los checksums, a `judge/datos/instancias/`, ignorada por git. El lector usa esa carpeta o la de la variable `RETALL_CLASS`, y falla con un mensaje claro si falta.
- Formato: el de `format_description.txt` del propio zip (`m`, `W H`, y `i w_i h_i d_i b_i p_i`). En CLASS, `d_i = b_i = 1` y `p_i = 0`: cada línea es una pieza.

## Publicaciones (fuera del repositorio)

Los PDF están en `retall-fuentes/` (carpeta hermana del repositorio, ver su `FUENTES.md`). No se copian aquí. **Ninguna es la versión publicada**: por decisión de Edu (6/12/2026) se usan ya las versiones abiertas, y queda pendiente compararlas con las publicadas.

| Id | Archivo | Versión | SHA-256 | Qué se usa |
| --- | --- | --- | --- | --- |
| CHI2019 | `cote-haouari-iori-2019-preprint.pdf` | Preprint arXiv 1909.06835v1 (15/9/2019). No es INFORMS J. Comput. 33(3), 2021 | `3342725c5b65e691785869529afdb2fea7679eeb3f6db590163f6b12443d1f27` | Tabla 3 (columnas L, U, opt; Lc para emparejar), tablas 4 y 5 y fila «overall» para comprobar |
| PR2005 | `puchinger-raidl-2005-preprint.pdf` | Preprint enviado a Elsevier el 30/11/2005. No es EJOR 183(3), 2007 | `3bb85379ffd301235e39c81791b9931b763bd7f3b12ddaf8ac584b06dd4c666b` | Tabla 2, columna 2LBP (z, Opt) y fila «Average»; tabla 1, columna L0, para emparejar |
| BS2012 | `blum-schmid-2012-clases-arxiv.pdf` | Fuente secundaria: arXiv 1209.0880v1 (2012) | `d16a3f06eaa868eb68a29c1e64cf3610f071a4ee84b28877965c54244aaaa238` | Tablas 1–3: parámetros de generación de las clases 1–10 |

Las publicaciones son de pago en su versión publicada; los preprints y la fuente secundaria no declaran licencia. Aquí solo se guardan valores numéricos y sus referencias, no texto ni figuras.

## Comprobación de la variante

| Variante | Fuente | Corte | Recorte | Rotación | ¿Coincide con REGLAS.md? |
| --- | --- | --- | --- | --- | --- |
| libre/fija | CHI2019, tabla 3 | Libre, no guillotina (§1 y resumen: «items … cannot be rotated and cannot overlap») | No aplica | Fija | Sí, con K = 0 y márgenes 0 |
| g2/fija | PR2005, tabla 2, 2LBP | 2 etapas: «CPLEX applied to the ILP for 2-stage 2BP from [12]» (Lodi, Martello y Vigo, level packing). La primera etapa es horizontal (§1: «the first stage is only able to perform horizontal cuts») | Sí (ver nota) | Fija («we do not consider rotation», §3) | Sí: R17 (raíz horizontal), R19 (recorte) |

Nota sobre el recorte en g2 [Deducción]: el preprint no dice «trimming» con esa palabra. 2LBP es el modelo de *level packing* de [12], donde cada nivel tiene la altura de su pieza más alta y las demás quedan con hueco encima, que se elimina con un recorte. En la forma normal del §3 del preprint, el hueco queda en cada pila; con pilas de una sola pieza (2 etapas), eso es el recorte de R19. La orientación también cuadra: en la clase 7 de CLASS dominan las piezas con `w_i ∈ [66, 100]` y `h_i ∈ [1, 50]`, que es el tipo 1 de PR2005 («w_i uniformly random in [2/3 W, W]»), y `w_i` es el ancho, a lo largo de los cortes horizontales.

## Emparejamiento de clases (SPEC.md §2.4: por parámetros, no por número)

Las tres fuentes usan la numeración 1–6 Berkey y Wang, 7–10 Martello y Vigo (PR2005 la toma de Pisinger y Sigurd y la describe en p. 23; CHI2019 usa las instancias del OR Group Bologna). Comprobado con las instancias (`tests/instancias.rs`):

- Parámetros: en cada clase 1–6, el lado de la plancha y los rangos de `w_i` y `h_i` son los de BS2012, tabla 1 (y PR2005, p. 23). En las clases 7–10, la plancha es 100 × 100, cada pieza cae en algún tipo de BS2012, tabla 2, y el tipo dominante es el de la tabla 3.
- CHI2019, tabla 3, columna Lc (Σ área/(W·H) sin redondear, impreso como entero): los 50 grupos y el total 5734 se reproducen desde las instancias.
- PR2005, tabla 1, columna L0 (media de ⌈área/(W·H)⌉): los 50 grupos y la media 11,96 se reproducen exactamente.

## Totales comprobados (`tests/referencias.rs`)

- libre/fija: las sumas por clase reproducen CHI2019 tabla 4 (L, U, opt), las sumas por n reproducen la tabla 5, y el total, la fila «overall» (L = 7208, U = 7231, opt = 477).
- g2/fija: Σ U_g / 500 = 14,75 y Σ Opt / 50 = 9,52, la fila «Average» de PR2005 tabla 2.
- Coherencia: en cada grupo, U_g de g2/fija ≥ L_g de libre/fija.

## Generadores del conjunto de control (`src/generador.rs`)

Fuente: BS2012 (fuente secundaria), tablas 1–3. No se han consultado Berkey y Wang (1987) ni Martello y Vigo (1998). Decisiones de interpretación, anotadas también en el código:

1. Límites fraccionarios redondeados hacia abajo: ⌊2·100/3⌋ = 66. Motivo: CLASS tiene piezas con lado 66 en los tipos 1 y 2, que ⌈2·100/3⌉ = 67 excluiría.
2. Los porcentajes de la tabla 3 de BS2012 se aplican como probabilidad por pieza (0,7 / 0,1 / 0,1 / 0,1), como dice PR2005, p. 23 («type 1 with prob. 0.7»). Motivo: en CLASS el número de piezas del tipo dominante varía de una instancia a otra del mismo grupo (por ejemplo, entre 11 y 17 de 20 en la clase 7).
3. Demanda 1 por pieza, como en CLASS. Semilla por instancia = SplitMix64 de (semilla, clase, n, índice); generador ChaCha8.

Uso: `cargo run --release --bin generar-control -- <semilla> <por_grupo> <carpeta>` escribe `por_grupo` instancias `.ins2D` por clase y tamaño. El tamaño del conjunto y la ruta de la semilla secreta están en SPEC.md, A9.

## Observaciones para Edu

- CHI2019, p. 20, dice que con otra configuración resolvieron la instancia 9 de la clase 3, n = 40, con un óptimo de 7 planchas. La tabla 3 no lo incluye (L = 93, U = 94, opt = 9). Por decisión de Edu, se mantiene la tabla: SPEC.md §2.4 exige tabla y fila, y el texto no dice si cambia L_g o U_g. El grupo queda como «mejor conocida». Se revisará con la versión publicada (SPEC.md, A16).
- libre/90° y g2/90° siguen sin fuente (SPEC.md §2.4).
- Comprobación cruzada de g2/fija (23/12/2026): la tesis doctoral de J. Puchinger, «Combining Metaheuristics and Integer Programming for Solving Cutting and Packing Problems» (TU Wien, <https://www.ac.tuwien.ac.at/files/pub/puchinger_06.pdf>, SHA-256 `06e8634089e66c0cb1c68a8043cf94333e71938d06e3a7bc3b12de89da022d0e`), tabla 5.2, columna 2LBP, da los mismos z y Opt que PR2005 en los 50 grupos. Su modelo de 2LBP (pp. 50–51) admite en un nivel piezas más bajas que él, lo que apoya la nota sobre el recorte. Es del mismo autor y no es la versión de EJOR: A16 sigue abierta.
- g2/fija por debajo de U_g (23/12/2026): la línea base usa menos planchas que U_g en tres grupos de «mejor conocida» (datos por grupo de `judge/regression.sh` con la línea base; el informe oficial solo desglosa por clase): (4,80), 33 frente a 34; (4,100), 40 frente a 42; (6,100), 36 frente a 37. PR2005 no demostró el óptimo en todas sus instancias (Opt = 9, 6 y 7, con 1000 s por ejecución, p. 21), y la línea base no baja de sus cotas de 2LBP (tabla 1: 31, 37 y 32). [Deducción] El modelo de la tesis (pp. 50–51, restricciones 5.2–5.5) equivale a R15–R20 con kerf y márgenes 0: niveles horizontales, piezas de distinto alto una al lado de otra y sin apilar. Por tanto, la referencia es débil en esos grupos y no hay indicio de reglas distintas. Sin demostrar: que la mejora esté en las instancias sin óptimo demostrado (no hay valores por instancia), que los archivos de instancias sean idénticos y que las versiones publicadas usen el mismo modelo (A16). U_g no se cambia.
