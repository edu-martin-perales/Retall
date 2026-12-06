# judge/casos/ATAQUES.md — Rondas del atacante (bloque 3.6)

Cada línea de «Ataques» es un caso en que algún validador se equivoca según `judge/REGLAS.md` y `judge/FORMATO.md`. Los archivos están en `judge/casos/ataque-<n>.pedido.json` y `judge/casos/ataque-<n>.solucion.json`. Cada caso se comprobó ejecutando los dos validadores (`target/release`).

## Ronda 1 (2026-12-05)

### Ataques

- **ataque-1** — Correcto: código de salida **0** (par válido). Veredicto actualizado con el texto de FORMATO.md §5.5 que decide C3: «Una salida que se descarta sin error (redirigida a `/dev/null`, o un descriptor cerrado que el entorno sustituye por `/dev/null` antes de arrancar) no es un fallo: el código de salida es el de los casos». En esta ronda se tomó como correcto el código 2 (texto anterior de §5.5: «Si no se puede escribir la salida, el validador termina con código 2»); A y B daban **0**, se corrigieron para dar 2 y, con el texto nuevo, vuelven a dar **0**. Invocación: `validator-{a,b} ataque-1.pedido.json ataque-1.solucion.json >&-` (stdout cerrado). Con una tubería cerrada (EPIPE) los dos salen con 2, que sigue siendo lo correcto.

### Cuestiones (REGLAS.md y FORMATO.md no lo deciden)

- **C1 · Nombre del caso con rutas que acaban en `.` o `..`.** FORMATO.md §5.1 dice «el nombre del archivo de la solución sin directorio», sin definirlo para estas rutas. Los dos validadores usan `Path::file_name` de Rust y coinciden entre sí, pero el resultado no coincide con `basename` de POSIX: `sub/..` → error de uso (nombre `sub/..`), aunque `basename` da `..`, que cumple el patrón; `./.` → error de uso, aunque `basename` da `.`; `..` → caso `..` con `F`; `x.json/.` → caso `x` con `F` (`basename` daría `.`). Hay que decidir si el nombre es el `basename` POSIX, el último componente de Rust, o si estas rutas son error de uso.
- **C2 · Tiempo de ejecución del validador.** Ninguno de los dos documentos fija un límite de tiempo ni de complejidad. Con 100 000 piezas 1×1 en una sola columna (`plancha` 1×1 000 000, `kerf` 0, `x = 0`, `y = 10·i`, una plancha, `corte` libre; válido), A tarda 8,6 s y B 0,14 s: el barrido de R13/R14 de A es O(n²) cuando todas las huellas comparten `x`. El veredicto es correcto (VALID en los dos). Importa si `judge/fast.sh` o el `pre-receive` (bloque 5) llegan a validar soluciones de ese tamaño. No se guarda el par (unos 5 MB); se reconstruye con la descripción anterior.

### Probado sin éxito (los dos validadores aciertan y coinciden)

- JSON: escapes `\uD800`/`\uDC00` sin pareja, parejas invertidas, `\u0000`, U+FFFF, U+2028, DEL sin escapar, UTF-8 inválido (sobrelargo, sustituto codificado, > U+10FFFF, truncado, `0xFF`), BOM en pedido y solución, espacios no JSON (FF, VT, NBSP), basura tras la raíz, claves duplicadas tras desescapar, claves y valores escapados (`"formato"`, `"retall-pedido\/1"`, `"g2"`).
- Números: `-0` (también en `x` y `colocacion`), `-00`, `1E-0`, `-0e0`, `1.0`, `1e400`, límites de i64 y ±1, u64 máximo, enteros de 30 cifras.
- Profundidad: 32/33 niveles alcanzados con árboles de corte encadenados (profundidad de árbol 13–16) y con 100 000 niveles.
- Identificadores de 64 y 65 caracteres, `NUL` final, mayúsculas en `corte` y `giro`, variantes Unicode de `g2`.
- Tamaño: 100 000 planchas `g2` con raíz hoja y kerf 1 000 000; una franja con 99 999 hojas verticales.
- Diferencial aleatorio: 20 000 pares de pedidos pequeños con árboles `g2` perturbados (intervalos ±1, extremos de i64, orientaciones cambiadas, índices fuera de rango) y 18 000 mutaciones por bytes de los ejemplos de FORMATO.md: 0 desacuerdos.
- R16 con `desde`/`hasta` en ±(2^63 − 1), con kerf 1 000 000 (desbordaría `hasta + K` en i64), un solo hijo y `hijos` vacío; partición válida con kerf 999 998.
- CLI: rutas con `/` final, `.json.json`, `..`, `--` en cualquier posición. `--lista` sin LF final, con CRLF, solo con líneas vacías, con una línea de espacios, con un TAB final, con BOM o con un nombre de caso no UTF-8.

## Ronda 2 (2026-12-05)

### Ataques

- **ataque-2** — Correcto: código de salida **0** (par válido; FORMATO.md §5.5: el código 2 es solo para R22, error de uso o «si no se puede escribir la salida»). A: **2**. B: **2**. Invocación: `validator-{a,b} ataque-2.pedido.json ataque-2.solucion.json 1<>/dev/null` (stdout abierto sobre `/dev/null` en lectura y escritura, que es como lo abre `subprocess.DEVNULL` de Python). La salida se puede escribir (las escrituras en `/dev/null` tienen éxito), pero la corrección de ataque-1 trata «descriptor 1 = `/dev/null` y legible» como stdout cerrado, no escribe nada y sale con 2. Con una solución inválida (el mismo par con `num` + 1) los dos salen también con 2 en lugar de 1, así que un llamador que solo mira el código de salida no distingue válido, inválido y fallo del juez. Con `>/dev/null` (solo escritura) y con `1<>archivo` los dos aciertan.

### Cuestiones (REGLAS.md y FORMATO.md no lo deciden)

- **C3 · Stdout cerrado frente a stdout sobre `/dev/null` en lectura y escritura.** *Decidida en FORMATO.md §5.5: los dos casos dan el código de los casos; solo una escritura que devuelve error da 2.* Dentro del proceso no se distinguen: si el descriptor 1 llega cerrado, el runtime de Rust lo abre sobre `/dev/null` en lectura y escritura antes de `main`, igual que hace un llamador con `1<>/dev/null` o `subprocess.DEVNULL`. FORMATO.md §5.5 exige 2 en el primer caso (ataque-1) y 0/1 en el segundo (ataque-2), y ningún validador puede cumplir los dos. Hay que decidir cuál manda (por ejemplo, declarar la invocación con stdout cerrado fuera del contrato, o declarar `/dev/null` en lectura y escritura como «salida no escribible»).
- **C4 · Nombres de caso repetidos en una invocación.** *Decidida en FORMATO.md §5.5: es error de uso (nombres comparados byte a byte).* FORMATO.md §5.1 no prohíbe dos casos cuyo nombre coincide (`a/s.json` y `b/s.json`, o `s.json` dos veces). Los dos validadores los aceptan y escriben dos líneas con el mismo nombre, así que quien lea la salida por nombre (como `comparar-validadores.sh` o el ejecutor de 3.8) no puede saber a qué par corresponde cada veredicto. Hay que decidir si es error de uso o si el orden de las líneas es parte del contrato.

### Probado sin éxito (los dos validadores aciertan y coinciden)

- Oráculo independiente de R7–R21 (Python, comprobación de pares por fuerza bruta) frente a A y B en unos 17 600 pares de tres semillas: árboles `g2` aleatorios con recortes, piezas giradas, raíz hoja, hojas «desperdicio», varias planchas, márgenes y kerf de 0 a 5·10^5, medidas hasta MAXMED, y perturbaciones (intervalos ±1 y ±K, extremos de i64, orientación cambiada, hijos quitados o fusionados, índices de colocación fuera de rango, colocaciones duplicadas, `x`/`y` ±1 y en los extremos, `girada` cambiada, `num`/`den` ±1, piezas inexistentes, `arbol` ausente): 0 desacuerdos con el oráculo salvo enteros fuera de i64 que producía el propio generador (F correcto en los dos).
- R16/R17/R18 a profundidad 3 con particiones válidas e inválidas (un hijo, hijo vacío, orientación horizontal y vertical): R16 antes que R18, R17 solo en profundidades 1 y 2.
- Salida: `>/dev/null` (solo escritura), `1<>archivo` regular y `>&-` (entonces código 2; con el texto de §5.5 que decide C3 el correcto es el de los casos, ver ataque-1).

## Ronda 3 (2026-12-05)

### Ataques

Ninguno.

### Cuestiones (REGLAS.md y FORMATO.md no lo deciden)

- **C5 · Error al escribir en stderr.** *Decidida en FORMATO.md §5.5: los fallos al escribir en stderr no están regulados; el 101 de A y el 2 de B son admisibles.* FORMATO.md §5.5 dice qué hacer si falla una escritura en la salida (código 2), pero no habla de stderr, donde va el mensaje de un error de uso. Con stderr sobre una tubería cuyo lector ya cerró (EPIPE) y un error de uso (`validator-{a,b} --nada`), A sale con **101**: `eprintln!` entra en pánico al fallar la escritura. B sale con **2** (ignora el error de stderr). §5.5 dice que cualquier código distinto de 0, 1 y 2 es un fallo del validador, pero es una forma de invocarlo que el ejecutor seguramente no usará. Hay que decidir si un error al escribir en stderr da 2 o queda fuera del contrato. Reproducción: Python, `os.pipe()`, cerrar el extremo de lectura y pasar el de escritura como `stderr`.
- **C6 · «Una línea» y separadores de línea Unicode.** *Decidida en FORMATO.md §5.3: el motivo no lleva LF ni CR, las líneas se separan solo por LF y el lector no parte por otros caracteres; U+2028/U+2029 en el motivo son admisibles.* FORMATO.md §5.3 exige una sola línea por caso y deja el motivo como «texto libre de una línea», pero no define qué separa líneas. Los dos validadores sustituyen los caracteres de control (A por espacio, B por `?`), pero U+2028 y U+2029 no son caracteres de control y pasan tal cual. A copia en el motivo textos del documento (por ejemplo `pedido.formato es "…"`, el valor de `corte` o el nombre de un campo desconocido) y B copia las claves duplicadas o desconocidas. Con `"formato": "x VALID y"` en el pedido, A escribe `ERROR u2028 F pedido.formato es "x<U+2028>VALID y", …`. Si el ejecutor (3.8) divide la salida solo por LF, es una línea y no pasa nada. Si usa algo como `str.splitlines()` de Python, que también corta en U+2028, U+2029, U+0085, VT, FF y FS/GS/RS, aparece una línea falsa que empieza por `VALID y`. Hay que decidir si las líneas se separan solo por LF (y el lector lo cumple) o si el validador debe sustituir también U+2028/U+2029 en el motivo.

### Probado sin éxito (los dos validadores aciertan y coinciden)

- Barrido de R13/R14 a escala: 400 pedidos `libre` con rejillas de hasta 3 600 piezas iguales, kerf 0, 1, 3 o 1 000, márgenes distintos y una pieza movida ±1 en `x` o `y` (solape de 1 unidad, kerf 1 unidad corto o fuera de U), frente a un oráculo propio: 0 desacuerdos (248 VALID, 92 R14, 54 R13, 4 R12, 2 R11).
- Nombres de caso `.json`, `..json`, `...json`, `x/.json` y `--x.json`: error de uso en los dos, sin líneas de caso (§5.1 y §5.5). `a.JSON` da el caso `a.JSON` y `-.json` el caso `-`.
- Revisión del código de A y B contra REGLAS.md y FORMATO.md: la normalización de `-0` de A (fuera de cadenas, sin tocar exponentes) no convierte un documento inválido en válido; el barrido por eventos de B (cierres antes que aperturas en la misma `x`, intervalos activos disjuntos) equivale a la definición de «separados con K»; R16–R20 se comprueban en todas las planchas en orden numérico en los dos; la solución no se lee si el pedido falla F o R1–R6.

## Ronda 4 (2026-12-06)

Primera ronda tras el cambio de R16 (raíz con un hijo y sobrante final de hasta K, commit f804db4).

### Ataques

Ninguno.

### Cuestiones (REGLAS.md y FORMATO.md no lo deciden)

Ninguna.

### Probado sin éxito (los dos validadores aciertan y coinciden)

- Oráculo independiente de R7–R20 (Python, por fuerza bruta, escrito a partir de REGLAS.md y FORMATO.md §3.2) frente a A y B en 18 000 pares `g2` de cuatro semillas: árboles aleatorios con raíz hoja, raíz con uno o varios hijos, sobrante final de 0 a K en la raíz y en profundidad 2, K de 0 a 40 (también mayor que Hu), márgenes, recortes y piezas giradas, y perturbaciones (`desde`/`hasta` ±1, ±K y ±(K+1), hijo quitado, orientación cambiada, `x`/`y` ±1, índice de colocación ±1): 0 desacuerdos (VALID, R11–R14, R16, R17, R19, R20).
- Casos a mano de R16 nuevo: raíz con un hijo «desperdicio» (R20); raíz con un hijo que es un nodo de un solo hijo (R16); raíz `verticales` con un hijo (R17); raíz sin hijos (R16); K = MAXMED con Hu = 10^6 y un hijo [0, 1] (VALID); K > Hu (VALID); `hasta` = 2^63 − 1 y `desde` = −2^63 en el hijo único (R16); sobrante K + 1 en profundidad 2 (R16); sobrante válido en profundidad 2 con hoja exacta (VALID) y con la huella hasta el fin de la región en una hoja que acaba antes (R19); hoja única de la raíz que acaba en f − 1 con una pieza de altura Hu (R19); nodo de profundidad 3 con una partición válida (R18) y con un solo hijo (R16, antes que R18).
- `judge/gen/comparar-validadores.sh 10000 77`: 0 desacuerdos, 0 avisos, todos los códigos presentes.
- JSON y Unicode en `unidad`: `\u0000`, parejas `😀` y `􏿿` (VALID); parejas invertidas, alto seguido de `A` o de `\\`, `\u000`, `\U0041` (F); U+1F600, U+2028 y U+0085 sin escapar (VALID); TAB sin escapar (F); DEL sin escapar (VALID); cadena vacía (R1). `-0` con espacios y TAB alrededor (VALID), `[-0]` y `-0E0` en `x` (F), `null` en `kerf` (F).
- CLI: `s.json` y `./s.json` en la misma invocación (error de uso por nombre repetido); directorio no UTF-8 con nombre válido (F por archivo ilegible, caso `u1`); nombre con LF final y ruta con `/` final (error de uso); pedido con nombre no UTF-8 (F).
