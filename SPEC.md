# retall: especificación de alto nivel

> `retall` (en valenciano, el retal o recorte que sobra al cortar) es un motor de nesting 2D en Rust: calcula cómo colocar las piezas que hay que cortar sobre las planchas de material para gastar el mínimo número de planchas.
>
> Este documento es la definición de **"terminado"**. Describe qué se construye y cómo se comprueba, no cómo se implementa. Cualquier cambio en él requiere la aprobación de Edu.

---

## 1. Objetivos y restricciones

### 1.1 Qué es

`retall` tiene un doble propósito:

1. **Producto:** un optimizador de cortes útil para la industria (madera, cartón, chapa, textil), cuyo resultado se entiende en euros: planchas ahorradas y porcentaje de aprovechamiento.
2. **Experimento:** una evaluación del sistema *Claude Code + Rust + vibecoding*, configurado **solo con documentación de primer nivel** (Anthropic, proyecto Rust, Microsoft Pragmatic Rust Guidelines) y medido frente a un **juez externo objetivo**.

### 1.2 Alcance por versiones

| Versión | Incluye |
|---|---|
| **v1** | Piezas **rectangulares**. Problema de **bin packing 2D** (planchas idénticas de tamaño fijo; minimizar el número de planchas). Dos tipos de corte: **libre** (no guillotina) y **guillotina de 2 etapas** (primera etapa horizontal, con recorte). Rotación **por pieza**: fija o con giro de 90°. **Kerf** (ancho de corte) y **márgenes** de plancha. Entregables: crate librería, CLI y salida SVG. El crate `core` compila para `wasm32`. |
| **v1.1** | **Guillotina de 3 etapas**. **Demo web WASM** (página estática). **Zonas defectuosas** en la plancha (o pasan a la v2). |
| **v2** | **Strip packing** (rollo de ancho fijo; minimizar el largo). **Piezas irregulares** (polígonos) con no-fit polygon. Rotación por pieza como **conjunto de ángulos permitidos** (0/90/180/270 u otros). Juez: conjuntos ESICUP. *La v2 tendrá su propia revisión de esta spec antes de empezar.* |

### 1.3 Qué NO es

- No es un ERP ni un software de gestión de pedidos. No incluye stock, costes ni planificación de máquinas.
- No genera código máquina (G-code, DXF para CNC). Su salida es el plan de corte (JSON + SVG).
- No hay **rotación libre continua** en ninguna versión.
- No hay knapsack 2D: siempre se colocan **todas** las piezas del pedido.
- No usa bibliotecas que ya resuelvan packing o nesting (por ejemplo `jagua-rs` o `sparrow`). Todo el motor es propio.
- No admite plataformas distintas de las de la §4.3. Windows no es objetivo. Linux es objetivo en las condiciones de §4.3 (compila, pasa los tests y ejecuta el juez rápido y la no regresión), pero no ejecuta el juez oficial.

### 1.4 Restricciones del modelo

- **Medidas enteras** en una unidad fija (dimensiones, posiciones, kerf, márgenes). El pedido declara la unidad. Sin coma flotante en el modelo ni en el validador, para que la validación sea exacta y sin tolerancias. *(Se revisará para las irregulares de la v2.)*
- **Determinismo:** con la misma entrada, la misma semilla y el mismo presupuesto de iteraciones, el solver produce exactamente la misma solución, byte a byte, en todas las plataformas de §4.3 y con un solo hilo. En `core` no se itera sobre colecciones con orden no determinista (como `HashMap` o `HashSet` con el hasher por defecto).
- **Aritmética:** se declara el rango máximo de las medidas de entrada (cuestión A12); el validador y el solver rechazan las entradas fuera de rango. Ninguna operación puede desbordar en silencio: `overflow-checks = true` en todos los perfiles, incluido `release`, y cada magnitud (longitud, área, número de planchas) tiene su propio tipo.
- **Calidad del código:** `unsafe` prohibido (`forbid`), Clippy sin avisos (`-D warnings`), y `unwrap`/`expect` prohibidos fuera de los tests. Fuera de los tests, `#[allow]` o `#[expect]` sobre lints del workspace solo se admiten con `reason = "..."` y si figuran en `judge/EXCEPCIONES.md`, una lista que aprueba Edu y que está protegida como el resto de `judge/`. La CI rechaza cualquier otro. La API pública sigue las Rust API Guidelines y las reglas AI de Microsoft: tipos fuertes, una sola ruta por elemento público, documentación con ejemplos ejecutables y tests no tautológicos.

---

## 2. El juez externo

El juez es lo que dice sin ambigüedad si cada objetivo se cumple. **Nada de `judge/` (reglas, formato, validadores, referencias, ejecutor y muestras) es trabajo de los agentes del solver.** Los agentes ejecutan `judge/fast.sh` y los scripts del juez, pero tienen denegada la lectura de `judge/validator-*/` con reglas `deny`, que no cubren todo lo que puede leer una orden de terminal (`docs/HARNESS.md`, «Límites»).

### 2.1 Componentes

| Componente | Qué es | Quién lo produce |
|---|---|---|
| **`judge/REGLAS.md`** | Definición formal de qué es una solución válida para cada tipo de corte, rotación, kerf y margen. | **Edu**, a mano. |
| **Validador** | Programa que recibe pedido y solución y responde *válida / inválida (motivo)*. | Sesiones separadas, **sin acceso al código del solver**, solo a partir de `REGLAS.md`. |
| **Valores de referencia** | Mejor solución conocida y, si se publica, mejor cota inferior de cada grupo y variante con fuente (§2.4). | **Literatura** (las fuentes de §2.4), con publicación, versión, tabla y fila anotadas. 2DPackLib solo aporta las instancias. |
| **Cota de área** | ⌈área total de las piezas / área útil de la plancha⌉. | Calculada por el **juez**, nunca por los agentes. |
| **Ejecutor del juez** | Lanza el solver sobre las instancias, valida cada solución, calcula las métricas y escribe el informe. | Parte de `judge/`. |

**Reglas de dominio (C9):** kerf, márgenes, rotación por pieza y tipo de corte (libre o guillotina de 2 etapas, con el recorte de R19; A1) son parámetros del pedido. En las instancias de benchmark valen kerf = 0, márgenes = 0 y la rotación que fije la variante. El validador comprueba además que se coloca exactamente la cantidad pedida de cada pieza, ni más ni menos. Otras reglas de dominio para la v1: cuestión A13.

### 2.2 Garantías de independencia del validador

1. Se construye **antes** que el solver, en un crate sin ninguna dependencia del solver.
2. Se verifica con **dos implementaciones independientes** del validador que deben coincidir en todos los casos.
3. Un **agente atacante** intenta construir soluciones inválidas que el validador acepte. Cada hallazgo se convierte en un caso de test.
4. **Revisión visual por muestreo** de soluciones (SVG) por parte de Edu.
5. Se incluyen **casos diseñados a mano** por Edu (válidos e inválidos), sobre todo para el kerf y los márgenes, que los benchmarks no cubren.
6. Después, la carpeta **`judge/` se congela**: cualquier cambio requiere la aprobación explícita de Edu en la PR. La congelación se impone con herramientas, no solo por escrito: una regla `deny` con `Edit(./judge/**)` en `.claude/settings.json`, un hook `PreToolUse` que bloquea (`exit 2`) cualquier ruta dentro de `judge/`, y la CI y el hook `pre-receive` rechazan cualquier commit de los agentes que modifique `judge/`.
7. Las mismas tres barreras (regla `deny` de edición, hook `PreToolUse` y rechazo en CI y `pre-receive` de commits cuyo autor empiece por `agente-`) protegen también `SPEC.md`, `judge-hooks/`, `.claude/`, `.github/workflows/` (o la ruta de la CI), `.devcontainer/`, `rust-toolchain.toml` y `clippy.toml`. Las secciones `[workspace.lints]` y `[profile.*]` de `Cargo.toml` se protegen **solo en la CI y en el `pre-receive`**, que comparan esas secciones con las del commit anterior y rechazan cualquier cambio de un agente. La regla `deny` y el hook `PreToolUse` no se aplican a `Cargo.toml`, porque los agentes necesitan editarlo.

### 2.3 Instancias

- **Juez oficial de la v1:** las **500 instancias clásicas de bin packing 2D**, clases 1–10 (Berkey & Wang, clases 1–6; Martello & Vigo, clases 7–10), tomadas de **2DPackLib**.
- **Variantes evaluadas:** {rotación fija, rotación 90°} × {libre, guillotina 2 etapas}, es decir, **4 variantes**.
- Los valores de referencia se **versionan en el repositorio** con su fuente y su versión. 2DPackLib no declara licencia, así que sus instancias no se redistribuyen: se descargan con un script de `judge/` que verifica sus checksums (versionados) y quedan fuera de git (A8). Fuentes, licencias y checksums: `judge/datos/FUENTES.md`.
- Los agentes solo tienen acceso a los **valores** de referencia, nunca a las soluciones publicadas (cómo están colocadas las piezas).

### 2.4 Métricas (cuatro niveles)

**Grupos y referencias:**

- **Grupo:** (clase, n), 10 instancias. Las clases se emparejan con cada fuente por sus parámetros de generación, nunca por su número.
- **Referencia de grupo, por variante:** U_g = suma publicada de las mejores soluciones del grupo y, si se publica, L_g = suma de cotas inferiores, cada una con fuente, versión, tabla y fila. Si la fuente publica medias, U_g = media × 10; el importador falla si el resultado no es entero.
- **Tipo de grupo:** "óptimo demostrado" si las 10 instancias están demostradas (Opt = 10, o U_g = L_g); si no, "mejor conocida".
- **Por instancia**, la única referencia es la cota de área que calcula el juez.

**Niveles:**

1. **Requisito duro:** el **100 %** de las soluciones son válidas según el validador. Una sola solución inválida suspende la ejecución entera.
2. **Métrica principal:** por variante y desglosada por clase, **nunca agregada entre variantes**: (a) **gap frente a óptimo** = (Σ planchas − Σ U_g) / Σ U_g, solo sobre grupos de tipo óptimo; (b) la misma fórmula, solo sobre grupos de tipo mejor conocida; (c) **gap frente a Σ L_g**, aparte. Nunca se suman entre sí. El informe da el número de grupos de cada tipo.
3. **Métrica secundaria:** **% de grupos** con Σ planchas ≤ U_g. Los grupos de tipo óptimo se cuentan por separado.
4. **No regresión:** en ninguna variante la suma de planchas de las 500 instancias, con las 3 semillas fijas del modo de no regresión, es mayor que en el último commit aceptado en la rama compartida, y ningún par (instancia, variante) válido pasa a inválido. No se exige par a par: con el mismo solver y otra semilla empeoran entre 44 y 78 de los 2000.

**Fuentes:**

- **libre/fija:** Côté, Haouari e Iori, preprint arXiv 1909.06835v1 (2019), tabla 3 (L, U y opt por clase y n). No es la versión publicada en *INFORMS J. Comput.* 33(3), 2021 (A16).
- **g2/fija:** Puchinger y Raidl, preprint de 2005, tabla 2, columna 2LBP (media z con un decimal y Opt). No es la versión publicada en *EJOR* 183(3), 2007 (A16).
- **libre/90° y g2/90°:** sin fuente verificada. Hasta que la haya, solo gap frente a la cota de área (y, en g2, frente a cota relajada).
- **Generadores de las clases 1–10 (conjunto de control):** fuente secundaria, Blum y Schmid, arXiv 1209.0880v1 (2012), tablas 1–3. Los originales (Berkey y Wang, 1987; Martello y Vigo, 1998) no se han consultado (A16).
- Lodi, Martello y Vigo (2004) no sirve como referencia: solo publica cocientes redondeados.

**Gap frente a cota relajada (g2):** una cifra sobre los grupos con L_g publicado del problema libre con la misma rotación, frente a esa Σ L_g; otra sobre los demás, frente a la suma de cotas de área. Nunca se suman.

**Umbrales (A6, resuelta):** se aplican al resultado del juez oficial a **10 s**, sobre el **total de cada variante** (los 50 grupos o, en (a), (b) y la secundaria, todos los de su tipo). El resultado a 1 s y el desglose por clase se informan, sin umbral. **X_v** y **X₂_v** son gaps máximos; **Y_v**, el mínimo de la métrica secundaria. Se cumplen si la cifra del informe es ≤ X_v o X₂_v, o ≥ Y_v; en los gaps equivale a no pasar de T planchas.

| Variante | Métrica | Línea base | Objetivo E | Umbral |
|---|---|---|---|---|
| libre/fija | gap (a), 38 grupos de tipo óptimo | 3,55 % (5759 planchas) | 0,00 % (5562) | **X ≤ 0,35 %** (T = 5581) |
| libre/fija | gap (b), 12 grupos de tipo mejor conocida | 6,06 % (1770) | 0,00 % (1669) | **X ≤ 0,60 %** (T = 1679) |
| libre/fija | secundaria, tipo óptimo | 4/38 (10,52 %) | 38/38 | **Y ≥ 78,94 %** (30/38) |
| libre/fija | secundaria, tipo mejor conocida | 0/12 (0,00 %) | 12/12 | **Y ≥ 50,00 %** (6/12) |
| libre/90° | gap frente a la cota de área | 22,40 % (7319) | 17,56 % (7030, estimado) | **X ≤ 18,03 %** (T = 7058) |
| g2/fija | gap frente a cota relajada (Σ L_g) | 4,46 % (7529) | 2,27 % (7371) | **X₂ ≤ 2,47 %** (T = 7386) |
| g2/90° | gap frente a cota relajada (cotas de área) | 22,40 % (7319) | 19,84 % (7166, estimado) | **X₂ ≤ 20,09 %** (T = 7181) |

**Regla de los umbrales.** Entradas: el informe del juez oficial de la línea base a 10 s y `judge/datos/referencias`. La línea base es siempre el `crates/` del commit e238756, también cuando se repite (A5, A9 y A16); nunca un solver posterior. Todo se calcula con enteros; solo se redondea donde se indica.

- **B** = Σ planchas de la línea base y **R** = denominador del gap, sobre los mismos grupos: Σ U_g en (a) y (b), Σ L_g de libre/fija en g2/fija y Σ cotas de área en las variantes de 90° (5980 en CLASS). El informe da gaps, no planchas: B = ⌊R · (1 + gap)⌋, que es exacta porque R < 10 000.
- **E** = planchas que se toman como objetivo; no es una cota, y un solver puede mejorarlo. En las variantes de rotación fija, para cada clase y tipo de grupo se toma el menor entre Σ U_g y las planchas de la línea base (desglose por clase del informe), y se suman: en (a) y (b), solo las de su tipo; en g2/fija, todas. Así, lo que la línea base ya mejora en una clase y tipo no compensa a las demás: pasa en g2/fija, en los grupos de mejor conocida de las clases 4 (100 planchas frente a 103) y 6 (59 frente a 60), y por eso E = 7371 y no 7375. U_g no cambia: sigue siendo el valor publicado. En las variantes de 90°, que no tienen fuente, E se estima con la mejora de la variante de rotación fija con el mismo corte: E = ⌈B × E(fija) / B(fija)⌉, sobre los 50 grupos. Estas sumas juntan tipos de referencia solo para calcular umbrales; no se publican como métrica.
- **Gaps:** el umbral cierra 9/10 de la distancia entre la línea base y E: T = ⌊(9·E + B) / 10⌋, y X_v (o X₂_v) = (T − R) / R, en porcentaje con dos decimales redondeado hacia +∞, como los gaps del informe.
- **Secundaria:** con G grupos del tipo y C que ya cumplen en la línea base, hacen falta C + ⌈f·(G − C)⌉ grupos, con f = 3/4 en los de tipo óptimo y f = 1/2 en los de mejor conocida, que son los más difíciles: ni la fuente cierra todas sus instancias. Y_v es ese número entre G, en porcentaje con dos decimales redondeado hacia −∞.

Los valores se basan en las versiones abiertas de las fuentes (A16). Después solo cambian si se corrige una referencia (A16) o cambia el modo de ejecución (A5): se aplica la misma regla a la línea base repetida, sin elegir otros valores ni otras fracciones. Una corrección posterior al juez oficial del candidato no cambia su veredicto: se declara en el informe y se aplica en la versión siguiente. Las fracciones se eligieron tras comprobar, con una prueba cuyas soluciones aceptan los dos validadores, que los umbrales se pueden alcanzar: cumplirlos no demuestra por sí solo un resultado excepcional. El de libre/90° es el menos exigente, porque su E es una estimación y esa prueba la mejora con mucha más diferencia que en las demás variantes. Si antes de cerrar la v1 aparece una fuente para una variante de 90°, los gaps que permita calcular, también el de g2/90° frente a la Σ L_g de libre/90°, se informan sin umbral. Los umbrales de libre/90° y g2/90° siguen siendo frente a la suma de cotas de área de los 50 grupos (`gap_area` en el informe), y los nuevos se fijan en la versión siguiente.

**Diferencia con el conjunto de control (A9):** D_v = gap de área del control − gap de área de CLASS, en puntos, con las cifras del informe a 10 s. Puede crecer, respecto a la línea base, hasta 1/5 de lo que baja el gap de área de CLASS entre la línea base y el umbral: (B − T) / (5 · Σ cotas de área), en puntos con dos decimales redondeado hacia −∞. B y T son los de los 50 grupos (en libre/fija, la suma de los de (a) y (b)). No es un umbral de aprobado: si D_v pasa del máximo, se investiga antes de dar por bueno el resultado. Si cambian la semilla o el tamaño del conjunto de control (A9), se repite la línea base y se recalcula esta tabla con la misma regla; los umbrales no cambian por eso.

| Variante | D_v en la línea base | Crecimiento admitido | D_v máxima |
|---|---|---|---|
| libre/fija | 0,17 | 0,89 | 1,06 |
| libre/90° | 0,38 | 0,87 | 1,25 |
| g2/fija | 0,17 | 0,47 | 0,64 |
| g2/90° | 0,38 | 0,46 | 0,84 |

**Integridad de la medida:**

- Una instancia sin solución, con fallo del proceso, que excede su límite más el margen del ejecutor (en el juez rápido, con la única repetición de §2.5) o que usa más de un hilo o de un proceso (`judge/ejecutor/NOTAS.md`) cuenta como **solución inválida** (requisito duro). Nunca se excluye. Como el tiempo de CPU no ve todos los procesos del solver, Clippy prohíbe además crear hilos y procesos en el workspace del producto, salvo en los tests (`clippy.toml`), y lo comprueban el hook `Stop`, la CI y el `pre-receive`.
- El ejecutor falla con un error del juez, y la ejecución no es válida, si una instancia usa menos planchas que su cota de área, si un grupo suma menos que L_g, o si un grupo de tipo óptimo suma menos que U_g.
- El solver no puede contener datos específicos de instancias del benchmark (soluciones, semillas o parámetros por instancia ni identificación de instancias). El juez oficial lo comprueba con un **conjunto de control**: instancias generadas con los generadores de las clases 1–10 a partir de una semilla secreta. Esa semilla se guarda en un archivo del Mac de referencia, fuera del repositorio y sin montar en el contenedor de los agentes, y la lee el script del juez oficial. Se informa su gap frente a la cota de área, aparte (A9).
- La semilla del juez oficial la genera el propio juez al arrancar, de forma aleatoria, y queda en el informe para poder reproducir la ejecución.
- Ninguna de las dos semillas requiere intervención manual en cada ejecución.
- El modo de no regresión registra el tiempo de CPU por instancia. Junto a cada informe oficial del producto se da la comparación con la versión anterior (A17), sin umbral.

### 2.5 Modos de ejecución

| Modo | Uso | Condiciones |
|---|---|---|
| **Juez oficial** | Resultados publicables. | **10 s por instancia**, un hilo por instancia, una sola semilla para toda la ejecución (§2.4), en la máquina de referencia (§4.4) sin otra carga. El límite es de tiempo de reloj, medido por el ejecutor. También se informa el resultado a **1 s**. |
| **Juez rápido (`--fast`)** | Agentes, hook `Stop`, CI. | **Muestra fija por agente**: determinista, estratificada por clase y variante, y distinta entre agentes para que con el tiempo se cubran todas las instancias. Se define dentro de `judge/`, con **1 s por instancia**. Un caso que supera su límite más el margen se repite una sola vez, al final, y el informe lo dice; si vuelve a superarlo, o si les pasa a más del 1 % de los casos (con uno siempre admitido), es inválido. Ningún otro modo repite casos. Sin `AGENT_ID`, se usa la muestra 0. La CI ejecuta la unión de las muestras de todos los agentes activos. Al depender del tiempo, su gap es orientativo; las decisiones de aceptar o rechazar las toma la no regresión. Para evitar el sobreajuste a la muestra, el `pre-receive` y la CI ejecutan la no regresión sobre las 500 × 4 en cada push (A4b). |
| **No regresión** | Aceptar o rechazar cambios. | **Presupuesto fijo de iteraciones**, no de tiempo, con 3 semillas fijas: es determinista e independiente de la carga de la máquina. El tope de tiempo de CPU (A4a) es una comprobación aparte, con margen sobre la variación medida. |

### 2.6 Dónde se aplica el juez (con herramientas, no con texto)

- **Hook `Stop`** (cada turno de Claude):
  - Sin cambios en archivos `.rs`, `Cargo.toml` ni `Cargo.lock`: sale sin bloquear.
  - Con cambios: `cargo clippy -- -D warnings` y `cargo test`, que incluye el validador sobre instancias pequeñas.
  - Si los cambios tocan el solver: además, sobre la muestra `--fast`, el juez rápido y la validez con iteraciones fijas. No compara la calidad: con 40 pares, el azar pesa más que un cambio real.
  - Si algo falla, `exit 2` y Claude no puede terminar el turno.
- **Hook `PostToolUse`:** `cargo fmt` tras cada edición.
- **Bucle sin supervisión:** un hook **`pre-receive`** en el repositorio bare compartido ejecuta Clippy (`-D warnings`) sobre el commit nuevo, comprueba la no regresión de forma determinista sobre las 500 × 4 y **rechaza el push** si Clippy falla, si hay regresión (§2.4, nivel 4) o si una variante pasa del tope de CPU (A4a). Si entre los dos commits solo cambian archivos que no influyen en el resultado (lista cerrada en el propio hook), reutiliza el del anterior.
- **CI:** compilación (incluido `wasm32` para `core`), Clippy, tests, juez rápido y no regresión sobre las 500 × 4 frente al último commit subido antes a esa rama (en una PR, frente a su base). Recalcula los dos resultados con el juez del commit nuevo, sin usar la caché del `pre-receive` ni aplicar el tope de CPU (A4a).

---

## 3. La "tarea gigante" y su partición

**La tarea gigante es mejorar la calidad del solver**, es decir, bajar el gap. No se puede dividir en tests independientes: un cambio en la búsqueda afecta a todas las instancias a la vez, y "mejor" solo se ve en el agregado.

Se parte así:

1. **Fuera del alcance de los agentes del solver:** el validador y los valores de referencia (§2). Se construyen antes y se congelan.
2. **Capas en secuencia**, cada una con su juez:
   1. **Heurística constructiva** (línea base). Su juez es el 100 % de validez en las 4 variantes. Con sus resultados se han fijado los umbrales X, X₂ e Y (§2.4).
   2. **Búsqueda local o metaheurística** sobre la constructiva. Su juez es la mejora del gap con no regresión.
3. **Paralelización por tipo de corte:** cuando exista la base, un agente por tipo de corte (libre y guillotina de 2 etapas; la de 3 etapas llega en la v1.1), **dueño de su módulo**. Cada uno con su gap desglosado por clase y la **no regresión global** como freno.
4. **Dentro de cada tipo de corte**, se prioriza la **clase con peor gap**.

Cada fase pasa antes por las cinco preguntas de autonomía de Anthropic: qué es terminado, cómo se comprueba, qué puede tocar, qué lo detiene (`--max-turns`, `--max-budget-usd`) y dónde va el resultado (una PR que revisa Edu).

---

## 4. Restricciones del entorno

### 4.1 Dependencias externas: lista blanca cerrada

| Crate | Uso |
|---|---|
| `serde`, `serde_json` | Pedidos, soluciones, informes del juez y referencias en JSON. |
| `clap` | Argumentos de la CLI y del ejecutor del juez. |
| `rand`, `rand_chacha` | Aleatoriedad con un PRNG de semilla fija, reproducible en todas las plataformas. |
| `proptest` *(solo dev)* | Tests de propiedades. |

- Cualquier otro crate requiere la **aprobación de Edu** y una entrada en esta tabla.
- La lista blanca cubre las dependencias directas de todos los crates del workspace. La CI y el `pre-receive` fallan si `cargo metadata` muestra una dependencia directa fuera de la tabla.
- `Cargo.lock` se versiona, y la CI y el juez usan siempre `--locked`.
- **Prohibidos** los crates que resuelvan packing o nesting.
- La salida SVG se genera sin crates adicionales.
- En `core`, el generador aleatorio se crea siempre a partir de una semilla, nunca desde la entropía del sistema operativo. Así el resultado es reproducible y `core` compila para `wasm32` sin configuración extra.
- El paralelismo del juez (cuestión A5) usa los hilos de la librería estándar. `rayon` u otros crates requieren aprobación.
- El validador usa las mínimas dependencias posibles (idealmente solo `serde_json`).
- Los archivos `proptest-regressions` se versionan en el repositorio, para que un fallo encontrado una vez se vuelva a probar siempre.

### 4.2 Acceso a internet

- Todas las referencias y todos los checksums están **versionados en el repositorio**. Las instancias de 2DPackLib, que no son redistribuibles (A8), las descarga Edu fuera del contenedor con `judge/datos/descargar-class.sh` a `judge/datos/instancias/` (ignorada por git) o a la carpeta que indique `RETALL_CLASS`, y llegan en solo lectura al contenedor y al entorno del `pre-receive`. La CI las descarga con el mismo script en cada ejecución, y no las guarda en cachés ni en artefactos, tampoco dentro de los logs del juez (A10). El juez verifica sus checksums antes de cada ejecución y falla si falta alguno. Los agentes y el juez funcionan **sin red**.
- Las únicas excepciones son que `cargo` descargue crates de la lista blanca y que la CI descargue las instancias antes de ejecutar el juez.
- Si algún agente consulta fuentes externas, queda registrado en la bitácora.

### 4.3 Plataformas objetivo

- **macOS arm64:** compila, pasa los tests y ejecuta el juez. Es la única plataforma del juez oficial (§4.4).
- **`aarch64-unknown-linux-gnu` (contenedor de los agentes) y `x86_64-unknown-linux-gnu` (CI, `ubuntu-24.04`; cuestión A11, resuelta):** compila, pasa los tests y ejecuta el juez rápido y la no regresión. No se usa para el juez oficial.
- **`wasm32-unknown-unknown`:** solo el crate `core`, que debe compilar (lo comprueba la CI). La demo web ejecutable llega en la v1.1.

### 4.4 Máquina de referencia del juez oficial

| Campo | Valor |
|---|---|
| Equipo | Mac mini (Mac16,10) |
| Chip | Apple M4, 10 núcleos (4 de rendimiento + 6 de eficiencia) |
| Memoria | 16 GB |
| Sistema | macOS 26.2 |
| Toolchain | `rustc 1.100.1` stable (se fija con `rust-toolchain.toml`) |

Cada informe oficial registra estos datos junto con el commit evaluado.

### 4.5 Configuración de Claude Code (parte del experimento)

- Solo componentes oficiales: el plugin `rust-analyzer-lsp@claude-plugins-official`, hooks y reglas de permisos.
- El plugin de la comunidad **Superpowers se desactiva en este proyecto** desde `.claude/settings.json`, y la decisión queda documentada.
- Cualquier elemento no oficial que se use se marca como tal en el informe.

---

## 5. Objetivos y su verificación

| ID | Objetivo | Verificación concreta (juez) |
|---|---|---|
| **O1** | Toda solución producida es válida. | Validador sobre las 500 instancias × 4 variantes en el juez oficial: 100 % válidas. Además, `cargo test` con el validador sobre instancias pequeñas, y tests de propiedades (`proptest`) sobre pedidos aleatorios: sin solapes, dentro del área útil, rotaciones respetadas, kerf respetado y cortes guillotina válidos según la variante. |
| **O2** | Corte libre: calidad comparable con la literatura. | Juez oficial, para cada una de las dos variantes v (libre/fija y libre/90°): en libre/fija, gaps (a) y (b) ≤ **X_v** y métrica secundaria ≥ **Y_v**, cada uno con el umbral de su tipo de grupo; en libre/90°, gap frente a la cota de área ≤ **X_v**. Umbrales de §2.4, a 10 s y sobre el total de la variante. Informe por clase. |
| **O3** | Guillotina de 2 etapas. | Juez oficial: gap frente a cota relajada ≤ **X₂_v** por rotación, con los umbrales de §2.4, a 10 s y sobre el total de la variante. Los gaps (a) y (b) y la métrica secundaria de g2/fija se informan, sin umbral. |
| **O4** | Guillotina de 3 etapas. | Pasa a la v1.1. |
| **O5** | Ningún cambio empeora el resultado de una variante. | No regresión con presupuesto fijo de iteraciones. En el `pre-receive` y la CI, sobre las 500 × 4 en cada push (el `pre-receive`, salvo que reutilice el resultado anterior, §2.6). El hook `Stop` solo comprueba la validez de la muestra `--fast`. Si la CI detecta una regresión que el `pre-receive` aceptó, Edu crea el archivo `BLOQUEADO` en el repositorio compartido y para los bucles (`STOP`). Mientras exista, el `pre-receive` rechaza los commits de agentes. Edu lo borra cuando la regresión esté corregida o revertida y se sepa por qué pasó. |
| **O6** | Reproducibilidad. | Test: dos ejecuciones con la misma entrada, semilla y presupuesto de iteraciones producen soluciones idénticas byte a byte. El test se ejecuta en cada plataforma de §4.3 y la CI compara los hashes de las soluciones entre plataformas. |
| **O7** | Rotación por pieza respetada. | Validador (regla de `REGLAS.md`), más tests de propiedades con piezas de rotación fija. |
| **O8** | Kerf y márgenes respetados. | Validador, más los casos a mano de Edu en `judge/`. Los benchmarks no los cubren, así que el juez propio es el único juez. |
| **O9** | CLI utilizable. | Tests de integración: un pedido JSON produce una solución JSON válida según el validador, un SVG y el aprovechamiento. El lector del formato 2DPackLib importa las 500 instancias y el recuento de piezas coincide con la fuente. |
| **O10** | Salida SVG fiel. | Test: el SVG contiene exactamente una figura por pieza colocada, con las coordenadas de la solución. Además, revisión visual por muestreo de Edu. |
| **O11** | `core` portable a WASM. | La CI ejecuta `cargo build -p <core> --target wasm32-unknown-unknown`. |
| **O12** | Calidad de código. | La CI y el hook `Stop` aplican `clippy -D warnings`, los lints del workspace (`unsafe_code = "forbid"`, `unwrap_used`/`expect_used`) y `cargo test`, que incluye doctests. Lints `missing_docs` y `clippy::missing_errors_doc` como `deny` en los crates públicos. Revisión independiente (`/code-review` o subagente de solo lectura) del diff frente a esta spec: pasa si no informa de fallos de corrección ni de desviaciones de §1.4; sus hallazgos quedan en el informe de la versión. |
| **O13** | Rendimiento en tiempo. | El juez oficial informa los resultados a 10 s y a 1 s por instancia. Ningún proceso del solver excede su límite más un margen definido en el ejecutor. |
| **O14** | Experimento medible. | Cada sesión de trabajo deja una línea en la bitácora (§6). El informe se regenera a partir de ella. |

---

## 6. Bitácora del experimento

- **`experiment/sesiones.jsonl`**: una línea por sesión con fecha, fase o capa, modelo, nivel de esfuerzo, coste (USD a precio de lista, estimado por Claude Code; no es un cargo: `total_cost_usd` del JSON en toda sesión lanzada con `claude -p` y, si se continúa con `--resume`, su último valor, que ya incluye los turnos anteriores; en sesiones interactivas, la suma de `usage` de la transcripción y de las de sus subagentes, que están en archivos aparte, contando una vez cada `message.id`, con los mismos precios por token y más el precio de las búsquedas web, contrastada con `/usage`), tiempo, número de intervenciones humanas, métricas de §2.4 por variante (cada tipo de gap por separado) obtenidas con el modo de no regresión sobre un conjunto fijo común a todos los agentes (se anota el modo, el conjunto y el commit), estado de los tests y uso de fuentes no oficiales (si las hay).
- **Informe en Markdown** generado a partir del JSONL, con la evolución del gap, el coste acumulado y la autonomía de cada fase.

---

## 7. Formatos

- **Entrada:** pedido en **JSON propio**: unidad, plancha (dimensiones y márgenes), kerf, tipo de corte, y piezas (dimensiones, cantidad y si puede girar 90°). Además, un **lector del formato 2DPackLib** para las instancias de benchmark.
- **Salida:** solución en **JSON** (plancha y posición/rotación de cada pieza, más el aprovechamiento) y **SVG** (un dibujo por plancha). En guillotina, la solución incluye además el **árbol de corte** de cada plancha. Aprovechamiento = Σ área de las piezas / (planchas usadas × área útil de la plancha), expresado como **fracción exacta** (numerador y denominador enteros). El validador lo comprueba por multiplicación cruzada, sin coma flotante, y declara inválida la solución si no coincide. Cualquier porcentaje mostrado (CLI, SVG, informes) se deriva de esa fracción con un redondeo definido (cuestión A15).
- El esquema exacto de pedido y solución se define en `judge/FORMATO.md` antes del validador y se congela con `judge/`. El solver lo implementa; no puede redefinirlo.

---

## 8. Cuestiones abiertas

Se resuelven antes de la fase indicada.

| # | Cuestión | Antes de |
|---|---|---|
| A1 | ~~Semántica exacta del **kerf** en corte libre y en guillotina, y de los **márgenes**. La guillotina de 3 etapas ¿exacta o con recorte final (*trimming*)? Lo fija Edu en `judge/REGLAS.md`.~~ Resuelta para la v1 en `judge/REGLAS.md`: kerf según R14 y R16, márgenes según R12, y guillotina de 2 etapas con recorte según R19. La definición de la guillotina de 3 etapas se decidirá en la v1.1. | Validador |
| A2 | ~~Verificar qué **valores de referencia publica 2DPackLib** (o la literatura) para cada una de las 4 variantes, y anotar la cobertura real.~~ Resuelta: 2DPackLib no publica valores por instancia ni licencia. libre/fija y g2/fija tienen valores por grupo en las fuentes de §2.4, en los 50 grupos; la cobertura está en `judge/datos/FUENTES.md`. libre/90° y g2/90° siguen sin fuente (§2.4). | Importar datos |
| A3 | ~~Tamaño y composición de la **muestra `--fast` por agente**. Objetivo orientativo: que el hook `Stop` no supere ~1–2 minutos.~~ Resuelta: una instancia por clase y variante (40 pares); dos agentes que difieren módulo 50 no comparten ningún par (instancia, variante), y los agentes 0–49 cubren las 500 × 4 (fórmula en `judge/ejecutor/NOTAS.md`). El tiempo del hook `Stop` se mide en el piloto (bloque 6); si pasa de ~2 minutos, la muestra se reduce con aprobación de Edu. | Juez rápido |
| A4a | ~~**Presupuesto de iteraciones** de la no regresión: valor, qué cuenta como una iteración y cómo se impide mejorar solo por hacer más trabajo en cada una.~~ Resuelta: **2000 iteraciones por semilla**, con las semillas 1, 2 y 3, en las 4 variantes. **Una iteración** es cada paso de búsqueda que el solver descuenta de su presupuesto; al acabar cualquiera, puede parar y entregar una solución completa. Todo el trabajo de búsqueda posterior a la primera solución completa va dentro de alguna. Qué se hace en cada una lo decide el solver, y puede ser distinto en cada tipo de corte. **Tope de CPU:** sobre las 500 instancias y las 3 semillas, el solver no puede gastar más de **120 s de CPU por variante**. Es absoluto, para que el coste no suba poco a poco sin límite, y acota lo que se gana solo con más trabajo por iteración. Lo comprueba `judge/compare.sh`, también en el `pre-receive`; no se aplica a la muestra ni en la CI, que es otra máquina. **Mejora:** `compare.sh` la marca si la suma de una variante baja al menos 22 planchas, ⌈2·√6·s⌉, con s la desviación típica de esa suma entre semillas (4,41, medida con 26 semillas y el solver 42153a8). Se vuelve a medir si cambia mucho la búsqueda. Cambiar el presupuesto o las semillas hace incomparables los resultados anteriores: antes de subir el cambio hay que recalcular con el valor nuevo la caché del `pre-receive` del último commit aceptado (`judge/regression.sh` del juez nuevo, con el solver de ese commit en `RETALL_SOLVER`). Los valores se eligieron para que un push completo al repositorio compartido (Clippy, compilación del juez y no regresión sobre las 500 × 4, con el commit anterior ya en la caché) no pase de 10 minutos en el contenedor. Con las 4 variantes en el tope se calculan unos 9 minutos. El primer solver que itera (42153a8) gasta unos 29 s por variante. Si una búsqueda que mejora a igual CPU no cabe en el tope, decide Edu. | Primer solver que itere (capa 2), antes de trabajar con varios agentes |
| A4b | ~~Conjunto que comprueban el `pre-receive` y la CI (muestra `--fast` o las 500 × 4), y periodicidad de la no regresión completa para detectar sobreajuste a la muestra.~~ Resuelta: las 500 × 4 en los dos, en cada push, así que no hace falta otra ejecución periódica. El tiempo se mide al fijar A4a; si el push no cabe en el límite de A4a ni bajando el presupuesto, Edu vuelve a decidir el conjunto. Cerrada la capa 1 (§3), la CI no admite ninguna solución inválida, ni en la no regresión ni en el juez rápido (`CODIGO_MAX: 0` en `.github/workflows/ci.yml`). Si el juez rápido da falsas inválidas por tiempo en la máquina de la CI, se aplica solo a la no regresión. | Bucle sin supervisión |
| A5 | Ejecución del juez oficial. Resuelta para un solver que no agota su tiempo, como la línea base: en secuencia, con las 4 variantes en una sola ejecución. Con un solver que lo agote, las rondas de 10 s y 1 s cuestan 4 × 500 × 11 s ≈ **6,1 h**, más unas 0,6 h por cada instancia por grupo del conjunto de control (A9). Entonces hay que decidir si se mantiene la secuencia, se paraleliza (los núcleos de eficiencia del M4 son más lentos y eso afecta al límite por tiempo) o se ejecuta por variante. Los resultados que se comparan se obtienen con el mismo modo; si cambia, se repite la línea base. | Primer juez oficial de una capa cuyo solver agote el tiempo |
| A6 | ~~Umbrales por variante: X_v (gap frente a óptimo demostrado y frente a mejor conocida, por separado) e Y_v (% de grupos con Σ planchas ≤ U_g), para v ∈ {libre/fija, libre/90°}; X₂_v para guillotina de 2 etapas. X₃_v pasa a la v1.1. Se calibran con la línea base.~~ Resuelta: umbrales y regla de cálculo en §2.4, con el juez oficial de la línea base (commit e238756, informe en `experiment/oficial-linea-base.txt`). libre/90° no tiene fuente, así que su X_v es frente a la cota de área y no tiene Y_v. X₃_v pasa a la v1.1. | Capa 2 (búsqueda local) |
| A7 | Zonas defectuosas: ¿v1.1 o v2? | Cierre de la v1 |
| A8 | ~~**Licencias** de cada conjunto de instancias y de valores de referencia: ¿permiten redistribuirlos en un repositorio público? Los que no, se descargan por script con verificación de checksum.~~ Resuelta: 2DPackLib no declara licencia, así que sus instancias no se redistribuyen (§2.3). Los valores de referencia, solo números con su fuente, sí se versionan. | Importar datos |
| A9 | ~~**Conjunto de control oculto**: tamaño, y ruta y permisos del archivo de la semilla secreta y de las instancias que se generen con ella, fuera del alcance de los agentes, en el Mac de referencia.~~ Resuelta: 10 instancias por grupo (500), con los generadores de `judge/datos` (A16). La semilla está en `~/.retall-control/semilla` (carpeta 700, archivo 600), y los pedidos y logs, en `~/.retall-control/logs/`; nada de esa carpeta se monta en el contenedor ni entra en el repositorio, salvo una copia de `informe.txt` sin ninguna línea que contenga `ctl_` (los errores de los casos de control pueden llevar medidas de sus piezas) y sin el nombre del equipo. La crea Edu sin mostrar su valor, y Edu ejecuta el juez oficial. Si se filtra o se pierde, se crea otra y se repite la línea base. No tiene umbral de aprobado: §2.4 anota, por variante, la diferencia entre su gap de área y el de CLASS en la línea base y cuánto puede crecer. Si crece más, se investiga antes de dar por bueno el resultado. El tamaño se revisa con A5; uno menor es un prefijo del mismo conjunto. | Primer juez oficial |
| A10 | ~~Las instancias de 2DPackLib no son redistribuibles (A8): ¿cómo las obtiene la CI (runner propio, secreto cifrado o excluirlo de la CI y ejecutarlo solo en `pre-receive`)?~~ Resuelta: las descarga de 2DPackLib en cada ejecución con `judge/datos/descargar-class.sh`, que verifica los checksums, sin guardarlas en cachés ni en artefactos (§4.2). Si la descarga falla, la CI falla y se repite. | Bucle sin supervisión (con A4b) |
| A11 | ~~Triple de Linux de la CI.~~ Resuelta: `x86_64-unknown-linux-gnu` (§4.3). | Entorno (bloque 2) |
| A12 | ~~Rango máximo de las medidas (ancho del entero).~~ Resuelta en `judge/REGLAS.md`: MAXMED = 1 000 000 (R2 y R11). | Validador |
| A13 | ~~Otras reglas de dominio de C9 para la v1 (p. ej. pieza mínima cortable, veta), cada una con valor neutro.~~ Resuelta en `judge/REGLAS.md` (R23): la veta se representa con la rotación fija y no hay otras reglas de dominio en la v1. | Validador |
| A14 | ~~Medida única de coste para sesiones interactivas y para el bucle (p. ej. ejecutar también las interactivas con salida JSON o usar la telemetría oficial).~~ Resuelta: USD a precio de lista, según §6. En las dos vueltas del piloto, la suma de la transcripción coincide con el JSON en los cuatro tipos de token y en el coste. El formato de la transcripción es interno de Claude Code y puede cambiar: al actualizarlo, se repite esa comprobación con una sesión de `claude -p`. Sin verificar: la suma en sesiones con subagentes o búsquedas web, y que la transcripción incluya las peticiones auxiliares de una sesión interactiva; si difiere de `/usage`, se anotan las dos cifras. | Piloto (bloque 6) |
| A15 | ~~Redondeo de los porcentajes de aprovechamiento mostrados.~~ Resuelta: dos decimales truncando hacia abajo (`judge/FORMATO.md` §4). | Formato (`judge/FORMATO.md`) |
| A16 | Comparar con las versiones publicadas lo que se ha tomado de versiones abiertas: los valores de Côté, Haouari e Iori (*INFORMS J. Comput.* 33(3), 2021) y de Puchinger y Raidl (*EJOR* 183(3), 2007), y los generadores de las clases 1–10 con Berkey y Wang (1987) y Martello y Vigo (1998). Incluye la instancia 9 de la clase 3, n = 40, que el preprint de Côté et al. da por resuelta (7 planchas) solo en el texto (p. 20) y no en la tabla 3, y que el modelo de 2LBP es el que describe la tesis de Puchinger (pp. 50–51), que con kerf y márgenes 0 equivale a R15–R20 (deducción anotada en `judge/datos/FUENTES.md`). Cada diferencia la decide Edu y se corrige en `judge/datos/`. Las versiones publicadas son de pago y no se tienen; las consigue Edu. Mientras tanto, los umbrales de §2.4 se basan en las versiones abiertas. Los valores de g2/fija coinciden, en los 50 grupos, con la tabla 5.2 de la tesis de Puchinger (TU Wien), del mismo autor, que no sustituye a la versión publicada. Si una corrección cambia U_g, L_g o el tipo de un grupo, se repite el juez oficial de la línea base (su `crates/` con el `judge/` corregido, en una rama aparte) y se recalculan los umbrales con la regla de §2.4. Si al cerrar la v1 falta alguna versión, el informe lo declara como limitación. | Cierre de la v1 (antes de su juez oficial) |
| A17 | ~~Comparación del tiempo de CPU de la no regresión con la versión anterior en el informe oficial (§2.4): de dónde salen los dos resultados (caché del `pre-receive` o ejecución dentro del juez oficial) y cómo se muestran.~~ Resuelta: los dos salen de `judge/regression.sh` sobre las 500 × 4, ejecutado dos veces seguidas en la máquina de referencia, sin otra carga y con el juez del candidato: primero con el solver de la versión anterior (`RETALL_SOLVER`) y después con el del candidato. No se usa la caché del `pre-receive`, que puede venir de otra máquina. La versión anterior es el commit del último juez oficial del producto; la primera vez, la línea base (e238756). Se muestran los dos totales que da `judge/compare.sh` y su cociente, con dos decimales redondeado hacia +∞, junto al informe. Es informativo: el coste de una iteración lo define el solver (A4a). Las repeticiones de la auditoría del método no son versiones del producto y no llevan esta comparación. | Segundo juez oficial del producto |
| A18 | Que el juez oficial compare el resultado con los umbrales y con la D_v máxima de §2.4, e informe «cumple», «no cumple» o «investigar» por cada uno, sin cambiar el significado de sus códigos de salida. Lo escribe una sesión del juez sin acceso al solver, con aprobación de Edu. Pruebas: la línea base no cumple ningún umbral; un resultado con T planchas cumple y uno con T + 1 no; en la secundaria, con el número exacto de grupos cumple y con uno menos no; una D_v igual a la máxima no da «investigar» y una centésima más sí. Hasta entonces se compara a mano con el informe. | Cierre de la v1 (antes de su juez oficial) |
| A19 | **Sobrante aprovechable** (idea para la v1.1; no cambia ningún objetivo, regla ni métrica de la v1): a igual número de planchas, elegir la solución que deje el sobrante más aprovechable (un rectángulo grande, mejor en una sola plancha, en vez de varios huecos sueltos). Antes de programarla hay que decidir: (1) la medida exacta del sobrante, con enteros, y cómo se comparan varios huecos y varias planchas; (2) cómo cuentan el kerf y los márgenes, y desde qué tamaño es útil un sobrante; (3) si se mide igual en guillotina, donde hay que poder separarlo con los cortes permitidos, que en corte libre; (4) si entra en el juez (regla, métrica, umbral y formato) o solo se informa; (5) su efecto en la no regresión, que hoy solo suma planchas, y qué parte de las iteraciones y del tiempo puede gastar sin empeorar esa suma; (6) el desempate entre soluciones con la misma medida, para mantener el determinismo entre plataformas. | Revisión de esta spec para la v1.1 |
