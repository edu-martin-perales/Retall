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
| **v1** | Piezas **rectangulares**. Problema de **bin packing 2D** (planchas idénticas de tamaño fijo; minimizar el número de planchas). Tres tipos de corte: **libre** (no guillotina), **guillotina de 2 etapas** y **guillotina de 3 etapas**. Rotación **por pieza**: fija o con giro de 90°. **Kerf** (ancho de corte) y **márgenes** de plancha. Entregables: crate librería, CLI y salida SVG. El crate `core` compila para `wasm32`. |
| **v1.1** | **Demo web WASM** (página estática). **Zonas defectuosas** en la plancha (o pasan a la v2). |
| **v2** | **Strip packing** (rollo de ancho fijo; minimizar el largo). **Piezas irregulares** (polígonos) con no-fit polygon. Rotación por pieza como **conjunto de ángulos permitidos** (0/90/180/270 u otros). Juez: conjuntos ESICUP. *La v2 tendrá su propia revisión de esta spec antes de empezar.* |

### 1.3 Qué NO es

- No es un ERP ni un software de gestión de pedidos. No incluye stock, costes ni planificación de máquinas.
- No genera código máquina (G-code, DXF para CNC). Su salida es el plan de corte (JSON + SVG).
- No hay **rotación libre continua** en ninguna versión.
- No hay knapsack 2D: siempre se colocan **todas** las piezas del pedido.
- No usa bibliotecas que ya resuelvan packing o nesting (por ejemplo `jagua-rs` o `sparrow`). Todo el motor es propio.
- No admite plataformas distintas de las de la §4.3. Windows no es objetivo, y Linux solo como entorno de desarrollo de los agentes y de la CI.

### 1.4 Restricciones del modelo

- **Medidas enteras** en una unidad fija (dimensiones, posiciones, kerf, márgenes). El pedido declara la unidad. Sin coma flotante en el modelo ni en el validador, para que la validación sea exacta y sin tolerancias. *(Se revisará para las irregulares de la v2.)*
- **Determinismo:** con la misma entrada, la misma semilla y el mismo presupuesto de iteraciones, el solver produce exactamente la misma solución.
- **Calidad del código:** `unsafe` prohibido (`forbid`), Clippy sin avisos (`-D warnings`), y `unwrap`/`expect` prohibidos fuera de los tests. La API pública sigue las Rust API Guidelines y las reglas AI de Microsoft: tipos fuertes, una sola ruta por elemento público, documentación con ejemplos ejecutables y tests no tautológicos.

---

## 2. El juez externo

El juez es lo que dice sin ambigüedad si cada objetivo se cumple. **Ni el validador ni los valores de referencia son trabajo de los agentes del solver.**

### 2.1 Componentes

| Componente | Qué es | Quién lo produce |
|---|---|---|
| **`judge/REGLAS.md`** | Definición formal de qué es una solución válida para cada tipo de corte, rotación, kerf y margen. | **Edu**, a mano. |
| **Validador** | Programa que recibe pedido y solución y responde *válida / inválida (motivo)*. | Sesiones separadas, **sin acceso al código del solver**, solo a partir de `REGLAS.md`. |
| **Valores de referencia** | Mejor solución conocida y mejor cota inferior de cada instancia y variante. | **Literatura publicada** (2DPackLib y los artículos que cita), con la fuente anotada. |
| **Cota de área** | ⌈área total de las piezas / área útil de la plancha⌉. | Calculada por el **juez**, nunca por los agentes. |
| **Ejecutor del juez** | Lanza el solver sobre las instancias, valida cada solución, calcula las métricas y escribe el informe. | Parte de `judge/`. |

### 2.2 Garantías de independencia del validador

1. Se construye **antes** que el solver, en un crate sin ninguna dependencia del solver.
2. Se verifica con **dos implementaciones independientes** del validador que deben coincidir en todos los casos.
3. Un **agente atacante** intenta construir soluciones inválidas que el validador acepte. Cada hallazgo se convierte en un caso de test.
4. **Revisión visual por muestreo** de soluciones (SVG) por parte de Edu.
5. Se incluyen **casos diseñados a mano** por Edu (válidos e inválidos), sobre todo para el kerf y los márgenes, que los benchmarks no cubren.
6. Después, la carpeta **`judge/` se congela**: cualquier cambio requiere la aprobación explícita de Edu en la PR. La congelación se impone con herramientas, no solo por escrito: una regla `deny` con `Edit(./judge/**)` en `.claude/settings.json`, un hook `PreToolUse` que bloquea (`exit 2`) cualquier ruta dentro de `judge/`, y la CI y el hook `pre-receive` rechazan cualquier commit de los agentes que modifique `judge/`.

### 2.3 Instancias

- **Juez oficial de la v1:** las **500 instancias clásicas de bin packing 2D**, clases 1–10 (Berkey & Wang, clases 1–6; Martello & Vigo, clases 7–10), tomadas de **2DPackLib**.
- **Variantes evaluadas:** {rotación fija, rotación 90°} × {libre, guillotina 2 etapas, guillotina 3 etapas}, es decir, **6 variantes**.
- Instancias y valores de referencia **versionados en el repositorio**, con su fuente, su **licencia** y su checksum. Los conjuntos cuya licencia no permita redistribuirlos en un repositorio público se descargan por script con verificación de checksum y no se suben al repositorio (cuestión A8).
- Los agentes solo tienen acceso a los **valores** de referencia, nunca a las soluciones publicadas (cómo están colocadas las piezas).

### 2.4 Métricas (cuatro niveles)

1. **Requisito duro:** el **100 %** de las soluciones son válidas según el validador. Una sola solución inválida suspende la ejecución entera.
2. **Métrica principal:** **gap total** en número de planchas = (Σ planchas usadas − Σ referencia) / Σ referencia. La referencia es siempre la **mejor solución conocida** de cada instancia. Se informa en total y **desglosado por clase**. Aparte, y nunca sumado con el anterior, se informa el **gap frente a la mejor cota inferior publicada**. Cada valor de referencia indica su tipo (óptimo demostrado, mejor solución conocida o cota inferior) y su fuente.
3. **Métrica secundaria:** **% de instancias** en las que se iguala o mejora la mejor solución conocida. Las instancias con óptimo demostrado se cuentan por separado.
4. **No regresión:** ninguna instancia empeora (más planchas) respecto a la versión anterior.

**Caso especial de guillotina de 2 y 3 etapas**, para la que puede no haber referencia publicada en todas las instancias:

- **Gap oficial** (comparable con la literatura): solo cuenta las instancias con valor publicado **para esa variante**.
- **Gap frente a cota relajada** (métrica secundaria, para todas las instancias): frente a la mejor cota publicada del problema libre con la misma rotación o, si no la hay, frente a la cota de área. Es válido porque cualquier cota del problema menos restringido también lo es del más restringido.
- El informe **separa siempre** los dos tipos de gap.
- La no regresión se aplica a **las 500 instancias**.

**Umbrales:** los valores objetivo **X** (gap total máximo) e **Y** (% mínimo al óptimo) **no se fijan ahora**. Se fijarán, por variante, después de medir la heurística constructiva base (§3), y se añadirán a esta spec con la aprobación de Edu.

### 2.5 Modos de ejecución

| Modo | Uso | Condiciones |
|---|---|---|
| **Juez oficial** | Resultados publicables. | **10 s por instancia**, un hilo por instancia, semilla fija, en la máquina de referencia (§4.4) sin otra carga. También se informa el resultado a **1 s**. |
| **Juez rápido (`--fast`)** | Agentes, hook `Stop`, CI. | **Muestra fija por agente**: determinista, estratificada por clase y variante, y distinta entre agentes para que con el tiempo se cubran todas las instancias. Se define dentro de `judge/`, con **1 s por instancia**. Para evitar el sobreajuste a la muestra, la no regresión sobre las 500 instancias se ejecuta periódicamente (cuestión A4). |
| **No regresión** | Aceptar o rechazar cambios. | **Presupuesto fijo de iteraciones**, no de tiempo, con semilla fija: es determinista e independiente de la carga de la máquina. |

### 2.6 Dónde se aplica el juez (determinista)

- **Hook `Stop`** (cada turno de Claude):
  - Sin cambios en archivos `.rs`, `Cargo.toml` ni `Cargo.lock`: sale sin bloquear.
  - Con cambios: `cargo clippy -- -D warnings` y `cargo test`, que incluye el validador sobre instancias pequeñas.
  - Si los cambios tocan el solver: además, el juez rápido y la no regresión sobre la muestra `--fast`.
  - Si algo falla, `exit 2` y Claude no puede terminar el turno.
- **Hook `PostToolUse`:** `cargo fmt` tras cada edición.
- **Bucle sin supervisión:** un hook **`pre-receive`** en el repositorio bare compartido comprueba la no regresión de forma determinista y **rechaza el push** si alguna instancia empeora.
- **CI:** compilación (incluido `wasm32` para `core`), Clippy, tests y juez rápido.

---

## 3. La "tarea gigante" y su partición

**La tarea gigante es mejorar la calidad del solver**, es decir, bajar el gap. No se puede dividir en tests independientes: un cambio en la búsqueda afecta a todas las instancias a la vez, y "mejor" solo se ve en el agregado.

Se parte así:

1. **Fuera del alcance de los agentes del solver:** el validador y los valores de referencia (§2). Se construyen antes y se congelan.
2. **Capas en secuencia**, cada una con su juez:
   1. **Heurística constructiva** (línea base). Su juez es el 100 % de validez en las 6 variantes. Con sus resultados se fijan los umbrales X e Y.
   2. **Búsqueda local o metaheurística** sobre la constructiva. Su juez es la mejora del gap con no regresión.
3. **Paralelización por tipo de corte:** cuando exista la base, un agente por tipo de corte (libre, 2 etapas, 3 etapas), **dueño de su módulo**. Cada uno con su gap desglosado por clase y la **no regresión global** como freno.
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
- **Prohibidos** los crates que resuelvan packing o nesting.
- La salida SVG se genera sin crates adicionales.
- En `core`, el generador aleatorio se crea siempre a partir de una semilla, nunca desde la entropía del sistema operativo. Así el resultado es reproducible y `core` compila para `wasm32` sin configuración extra.
- El paralelismo del juez (cuestión A5) usa los hilos de la librería estándar. `rayon` u otros crates requieren aprobación.
- El validador usa las mínimas dependencias posibles (idealmente solo `serde_json`).
- Los archivos `proptest-regressions` se versionan en el repositorio, para que un fallo encontrado una vez se vuelva a probar siempre.

### 4.2 Acceso a internet

- Las instancias, las referencias y sus checksums están **versionados en el repositorio**. Los agentes y el juez funcionan **sin red**.
- La única excepción es que `cargo` descargue crates de la lista blanca.
- Si algún agente consulta fuentes externas, queda registrado en la bitácora.

### 4.3 Plataformas objetivo

- **macOS arm64:** compila, pasa los tests y ejecuta el juez. Es la única plataforma del juez oficial (§4.4).
- **Linux (contenedor de los agentes y CI):** compila y pasa los tests. No se usa para el juez oficial.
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
| **O1** | Toda solución producida es válida. | Validador sobre las 500 instancias × 6 variantes en el juez oficial: 100 % válidas. Además, `cargo test` con el validador sobre instancias pequeñas, y tests de propiedades (`proptest`) sobre pedidos aleatorios: sin solapes, dentro del área útil, rotaciones respetadas, kerf respetado y cortes guillotina válidos según la variante. |
| **O2** | Corte libre: calidad comparable con la literatura. | Juez oficial, variantes libre/fija y libre/90°: gap total ≤ **X** y % al óptimo ≥ **Y** (umbrales fijados tras la línea base). Informe por clase. |
| **O3** | Guillotina de 2 etapas. | Juez oficial: gap oficial (solo instancias con referencia publicada) ≤ X₂, más el gap frente a cota relajada informado en las 500. |
| **O4** | Guillotina de 3 etapas. | Igual que O3, con X₃. |
| **O5** | Ningún cambio empeora resultados. | No regresión con presupuesto fijo de iteraciones en las 500 instancias. Se aplica en el hook `Stop` (muestra `--fast`), en el hook `pre-receive` y en la CI. |
| **O6** | Reproducibilidad. | Test: dos ejecuciones con la misma entrada, semilla y presupuesto de iteraciones producen soluciones idénticas byte a byte. |
| **O7** | Rotación por pieza respetada. | Validador (regla de `REGLAS.md`), más tests de propiedades con piezas de rotación fija. |
| **O8** | Kerf y márgenes respetados. | Validador, más los casos a mano de Edu en `judge/`. Los benchmarks no los cubren, así que el juez propio es el único juez. |
| **O9** | CLI utilizable. | Tests de integración: un pedido JSON produce una solución JSON válida según el validador, un SVG y el aprovechamiento. El lector del formato 2DPackLib importa las 500 instancias y el recuento de piezas coincide con la fuente. |
| **O10** | Salida SVG fiel. | Test: el SVG contiene exactamente una figura por pieza colocada, con las coordenadas de la solución. Además, revisión visual por muestreo de Edu. |
| **O11** | `core` portable a WASM. | La CI ejecuta `cargo build -p <core> --target wasm32-unknown-unknown`. |
| **O12** | Calidad de código. | La CI y el hook `Stop` aplican `clippy -D warnings`, los lints del workspace (`unsafe_code = "forbid"`, `unwrap_used`/`expect_used`) y `cargo test`, que incluye doctests. Revisión independiente (`/code-review` o subagente de solo lectura) del diff frente a esta spec. |
| **O13** | Rendimiento en tiempo. | El juez oficial informa los resultados a 10 s y a 1 s por instancia. Ningún proceso del solver excede su límite más un margen definido en el ejecutor. |
| **O14** | Experimento medible. | Cada sesión de trabajo deja una línea en la bitácora (§6). El informe se regenera a partir de ella. |

---

## 6. Bitácora del experimento

- **`experiment/sesiones.jsonl`**: una línea por sesión con fecha, fase o capa, modelo, nivel de esfuerzo, coste (`total_cost_usd` del log JSON en el bucle sin supervisión; `/usage` en sesiones interactivas), tiempo, número de intervenciones humanas, gap total y por variante, % al óptimo, estado de los tests y uso de fuentes no oficiales (si las hay).
- **Informe en Markdown** generado a partir del JSONL, con la evolución del gap, el coste acumulado y la autonomía de cada fase.

---

## 7. Formatos

- **Entrada:** pedido en **JSON propio**: unidad, plancha (dimensiones y márgenes), kerf, tipo de corte, y piezas (dimensiones, cantidad y si puede girar 90°). Además, un **lector del formato 2DPackLib** para las instancias de benchmark.
- **Salida:** solución en **JSON** (plancha y posición/rotación de cada pieza, más el aprovechamiento) y **SVG** (un dibujo por plancha).
- El esquema exacto se define al comenzar la implementación y queda documentado en el crate.

---

## 8. Cuestiones abiertas

Se resuelven antes de la fase indicada.

| # | Cuestión | Antes de |
|---|---|---|
| A1 | Semántica exacta del **kerf** en corte libre y en guillotina, y de los **márgenes**. La guillotina de 3 etapas ¿exacta o con recorte final (*trimming*)? Lo fija Edu en `judge/REGLAS.md`. | Validador |
| A2 | Verificar qué **valores de referencia publica 2DPackLib** (o la literatura) para cada una de las 6 variantes, y anotar la cobertura real. | Importar datos |
| A3 | Tamaño y composición de la **muestra `--fast` por agente**. Objetivo orientativo: que el hook `Stop` no supere ~1–2 minutos. | Juez rápido |
| A4 | El hook `pre-receive` ¿comprueba la no regresión en la muestra `--fast` o en las 500 instancias? Y el **presupuesto de iteraciones** de referencia. Y cada cuánto se ejecuta la no regresión completa sobre las 500 instancias para detectar sobreajuste a la muestra. | Bucle sin supervisión |
| A5 | El juez oficial completo cuesta 6 variantes × 500 × 10 s ≈ **8,3 h** en secuencia. Decidir si se paraleliza (y cómo, dado que los núcleos de eficiencia del M4 son más lentos y eso afecta al límite por tiempo) o si se ejecuta por variante. | Primer juez oficial |
| A6 | Umbrales **X, Y, X₂, X₃** por variante. | Tras la línea base |
| A7 | Zonas defectuosas: ¿v1.1 o v2? | Cierre de la v1 |
| A8 | **Licencias** de cada conjunto de instancias y de valores de referencia: ¿permiten redistribuirlos en un repositorio público? Los que no, se descargan por script con verificación de checksum. | Importar datos |
