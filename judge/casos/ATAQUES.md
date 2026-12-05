# judge/casos/ATAQUES.md — Rondas del atacante (bloque 3.6)

Cada línea de «Ataques» es un caso en que algún validador se equivoca según `judge/REGLAS.md` y `judge/FORMATO.md`. Los archivos están en `judge/casos/ataque-<n>.pedido.json` y `judge/casos/ataque-<n>.solucion.json`. Cada caso se comprobó ejecutando los dos validadores (`target/release`).

## Ronda 1 (2026-12-05)

### Ataques

- **ataque-1** — Correcto: código de salida **2** (FORMATO.md §5.5: «Si no se puede escribir la salida, el validador termina con código 2»). A: **0**. B: **0**. Invocación: `validator-{a,b} ataque-1.pedido.json ataque-1.solucion.json >&-` (stdout cerrado). La salida de Rust descarta en silencio las escrituras a un stdout cerrado (EBADF), así que ninguno de los dos ve el fallo: no escribe nada y sale con 0, que un llamador leería como «todos los casos válidos». El par es válido; lo que falla es el contrato de la CLI, no el veredicto. Con una tubería cerrada (EPIPE) los dos sí salen con 2.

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
