# judge/FORMATO.md — Formato de pedido y solución de retall v1

Congelado con `judge/`. Define el JSON exacto del **pedido** (entrada) y de la **solución** (salida), y lo que `judge/REGLAS.md` deja a este documento. El solver lo implementa y no puede redefinirlo. Los nombres de las magnitudes (W, H, mI, K, a_p…) son los de las definiciones de `REGLAS.md`.

## 1. Convenciones generales

- **Codificación:** UTF-8, JSON según RFC 8259. La raíz de cada documento es un objeto.
- **Campos exactos:** cada objeto tiene exactamente los campos que define este documento. Falta un campo obligatorio o sobra uno desconocido → error de formato. `null` no es un valor válido en ningún campo. El orden de los campos y los espacios en blanco son libres.
- **Enteros:** toda medida, posición, cantidad, índice y término de fracción es un literal entero JSON sin parte decimal ni exponente (`10`, nunca `10.0` ni `1e1`), con valor en [−2^63, 2^63 − 1]. Los rangos útiles los fijan las reglas: un entero dentro de ese intervalo pero fuera del rango de una regla (por ejemplo, un ancho negativo o una `x` mayor que MAXMED) se informa con **esa regla**, no como error de formato. `-0` es un literal entero válido y vale 0.
- **Unidad:** todas las medidas son enteros en la unidad que declara el pedido (R1). No hay conversiones.
- **Identificadores:** cadenas que cumplen `^[A-Za-z0-9._-]{1,64}$`. Se comparan byte a byte (distinguen mayúsculas).
- **Ejes y origen** (lo que deja abierto `REGLAS.md`, Definiciones): el origen (0, 0) es la **esquina inferior izquierda** de la plancha. `x` crece hacia la derecha (dirección del ancho W) e `y` hacia arriba (dirección del alto H). Por tanto, mI es el margen de `x = 0`, mD el de `x = W`, mInf el de `y = 0` y mSup el de `y = H`. La posición `(x, y)` de una colocación es la esquina inferior izquierda de su huella R_p.
- **SVG:** como SVG tiene la `y` hacia abajo, el dibujo de una huella usa `y_svg = H − y_p − b_p`, con el mismo `x`. Las coordenadas del JSON nunca se invierten.

## 2. Pedido

### 2.1 Campos

Objeto raíz:

| Campo | Tipo | Obligatorio | Significado (regla) |
|---|---|---|---|
| `formato` | cadena | sí | Exactamente `"retall-pedido/1"`. |
| `id` | identificador | sí | Nombre del pedido. |
| `unidad` | cadena | sí | Etiqueta de la unidad, no vacía (R1): al menos un carácter, aunque sea un espacio o un carácter de control escapado. Cualquier texto UTF-8. |
| `plancha` | objeto | sí | Ver abajo. |
| `kerf` | entero | sí | K (R2). |
| `corte` | cadena | sí | T. Valores admitidos en la v1: `"libre"`, `"g2"` (R5). Cualquier otra cadena, incluida `"g3"`, falla R5. |
| `piezas` | array de objetos | sí | Tipos de pieza, en cualquier orden. Un array vacío no viola ninguna regla del pedido, pero ninguna solución puede ser válida (R7 exige al menos una colocación). |

`plancha`:

| Campo | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `ancho` | entero | sí | W |
| `alto` | entero | sí | H |
| `margenes` | objeto | no | Si falta, los cuatro márgenes valen 0. Si está, lleva los cuatro campos. |

`plancha.margenes`:

| Campo | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `izquierdo` | entero | sí | mI (lado `x = 0`) |
| `derecho` | entero | sí | mD (lado `x = W`) |
| `inferior` | entero | sí | mInf (lado `y = 0`) |
| `superior` | entero | sí | mSup (lado `y = H`) |

Cada elemento de `piezas`:

| Campo | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `id` | identificador | sí | Identificador del tipo, único en el pedido (R6). |
| `ancho` | entero | sí | w_i, medida en `x` sin girar. |
| `alto` | entero | sí | h_i, medida en `y` sin girar. |
| `cantidad` | entero | sí | q_i |
| `giro` | cadena | sí | g_i: `"fija"` o `"giro90"`. Otro valor → error de formato. |

### 2.2 Ejemplo de pedido (corte libre)

Márgenes distintos en cada lado, kerf, una pieza que puede girar y una cuadrada fija.

```json
{
  "formato": "retall-pedido/1",
  "id": "ejemplo-libre",
  "unidad": "mm",
  "plancha": {
    "ancho": 1000,
    "alto": 700,
    "margenes": { "izquierdo": 10, "derecho": 20, "inferior": 15, "superior": 5 }
  },
  "kerf": 5,
  "corte": "libre",
  "piezas": [
    { "id": "A", "ancho": 400, "alto": 300, "cantidad": 2, "giro": "giro90" },
    { "id": "B", "ancho": 300, "alto": 200, "cantidad": 3, "giro": "fija" },
    { "id": "C", "ancho": 200, "alto": 200, "cantidad": 1, "giro": "fija" }
  ]
}
```

Área útil U = [10, 980] × [15, 695]; Wu = 970, Hu = 680.

### 2.3 Pedidos derivados de las instancias de benchmark

El lector del formato 2DPackLib (paso 3.7) produce, por cada instancia y variante, un pedido con:

- `unidad`: `"u"` (2DPackLib no declara unidad).
- `kerf`: 0. `margenes`: ausente (todos 0).
- `corte` y `giro` según la variante: `libre-fija` → `"libre"` y todas `"fija"`; `libre-90` → `"libre"` y todas `"giro90"`; `g2-fija` → `"g2"` y todas `"fija"`; `g2-90` → `"g2"` y todas `"giro90"`.
- `id`: `<instancia>.<variante>`, donde `<instancia>` es el nombre que asigna el lector de 3.7 (por ejemplo, `cl_01_020_01.g2-90`).
- Piezas: un tipo por línea de ítems del archivo original, en su orden, con `id` `p1`, `p2`, …

## 3. Solución

### 3.1 Campos

Objeto raíz:

| Campo | Tipo | Obligatorio | Significado (regla) |
|---|---|---|---|
| `formato` | cadena | sí | Exactamente `"retall-solucion/1"`. |
| `pedido` | identificador | sí | Debe ser igual al `id` del pedido con el que se valida; si no, error de formato. |
| `planchas` | array de objetos | sí | n = longitud del array. La plancha k es el elemento de índice k (numeración 0..n−1 de R7). |
| `aprovechamiento` | objeto | sí | Fracción exacta (R21). |

Cada elemento de `planchas`:

| Campo | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `colocaciones` | array de objetos | sí | Colocaciones de esa plancha (k_p = índice de la plancha). |
| `arbol` | nodo | solo si `corte = "g2"` | Árbol de corte (R15–R20). Si `corte = "libre"`, el campo está prohibido (error de formato). Si `corte = "g2"` y falta, falla R15. |

Cada elemento de `colocaciones`:

| Campo | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `pieza` | identificador | sí | `id` de un tipo del pedido (R8). |
| `x` | entero | sí | x_p (R11, R12) |
| `y` | entero | sí | y_p (R11, R12) |
| `girada` | booleano | sí | r_p: `true` = girada 90° (huella a_p = h_i, b_p = w_i). El sentido del giro es irrelevante para un rectángulo. |

`aprovechamiento`:

| Campo | Tipo | Obligatorio | Significado |
|---|---|---|---|
| `num` | entero | sí | Σ_p (a_p × b_p), sin simplificar (R21). |
| `den` | entero | sí | n × Wu × Hu, sin simplificar (R21). |

Nada más: semillas, tiempos, versión del solver u otros metadatos no van en la solución (el ejecutor los guarda en sus logs). Así dos soluciones iguales son iguales byte a byte (O6) si el serializador es determinista.

### 3.2 Árbol de corte (solo `corte = "g2"`)

Un **nodo** es un objeto con un campo `tipo` y los campos que ese tipo exige:

| `tipo` | Campos además de `tipo` | Qué es |
|---|---|---|
| `"corte"` | `cortes`, `hijos` | Nodo interno (R16). `cortes`: `"horizontales"` (líneas de `y` constante; los hijos se suceden en `y`) o `"verticales"` (líneas de `x` constante; los hijos se suceden en `x`). Otro valor → error de formato. `hijos`: array de nodos, en orden creciente de coordenada. |
| `"pieza"` | `colocacion` | Hoja «pieza» (R19). `colocacion` es el índice (desde 0) de una colocación en el array `colocaciones` de **la misma plancha**. |
| `"desperdicio"` | ninguno | Hoja «desperdicio» (R19). |

Otro valor de `tipo` → error de formato.

**Intervalos.** Todo nodo que no sea la raíz lleva además `desde` y `hasta` (enteros): su intervalo [s_j, e_j] en el eje que delimitan los cortes de su padre (R16). Su longitud es `hasta − desde`. En el otro eje ocupa toda la región del padre. La raíz no lleva `desde` ni `hasta` (si los lleva, error de formato; si un hijo no los lleva, error de formato): su región es siempre U, y así se cumple la parte «la raíz es la región U» de R15.

**Región de un nodo.** La raíz tiene la región U. Un hijo de un nodo con `cortes = "horizontales"` tiene región [x0 del padre, x1 del padre] × [`desde`, `hasta`]; uno de un nodo con `"verticales"`, [`desde`, `hasta`] × [y0 del padre, y1 del padre].

**Profundidad.** La raíz tiene profundidad 1; sus hijos, 2; los hijos de estos, 3 (R17, R18).

**Raíz con un solo hijo.** La raíz puede tener un solo hijo (R16). Es la forma de un nivel de toda la altura de U, o de casi toda: el hijo lleva `desde` = mInf y un `hasta` entre H − mSup − K y H − mSup (ver «Sobrante final»). Si `hasta` = H − mSup, ese hijo es la región U entera y la primera etapa no hace ningún corte. Si no, la primera etapa hace un único corte, en `hasta`. En los dos casos la raíz declara `cortes = "horizontales"` (R17), y para R19 los cortes que crearon ese hijo son los horizontales que declara la raíz. Si es una hoja «pieza», su huella coincide en `y` con [`desde`, `hasta`] y puede recortarse en `x`. Si es un nodo, lleva `cortes = "verticales"` (R17) y al menos dos hijos (R16): una franja con una sola pieza se declara como hoja «pieza», no como nodo. Una hoja «desperdicio» como hijo único no viola R16–R19, pero deja la plancha sin colocaciones (R7) o con colocaciones sin hoja (R20).

**Sobrante final (R16).** Con K > 0, el último hijo de un nodo puede acabar hasta K unidades antes del fin de la región; con K = 0 acaba siempre en el fin. Si acaba antes, el último corte se hace en su `hasta`, y su kerf [`hasta`, `hasta` + K] cubre el sobrante. La parte del kerf que pase de U cae en el margen o fuera de la plancha, igual que en el corte libre una pieza puede quedar a menos de K del borde de U (R14). Un sobrante mayor que K se declara como hoja «desperdicio» después del kerf. Al inicio de la región no hay sobrante: el primer hijo empieza siempre en el inicio. Ejemplo: plancha de 10×10 sin márgenes, K = 2 y una pieza fija de 10×9 en (0, 0): `{ "tipo": "corte", "cortes": "horizontales", "hijos": [ { "desde": 0, "hasta": 9, "tipo": "pieza", "colocacion": 0 } ] }`. El corte en y = 9 tiene el kerf [9, 11], que cubre el sobrante [9, 10] y sale 1 de la plancha.

**Correspondencia hoja–colocación (R20).** La hoja «pieza» toma la huella de la colocación a la que apunta su índice, así que las coordenadas de hoja y colocación son las mismas por construcción. R20 se comprueba así: cada `colocacion` es un índice válido de la plancha y cada colocación de la plancha la referencia exactamente una hoja. Un índice fuera de rango o negativo falla R20. R19 se evalúa solo sobre las hojas con índice válido.

### 3.3 Ejemplo de solución (corte libre, pedido 2.2)

```json
{
  "formato": "retall-solucion/1",
  "pedido": "ejemplo-libre",
  "planchas": [
    {
      "colocaciones": [
        { "pieza": "A", "x": 10,  "y": 15,  "girada": false },
        { "pieza": "A", "x": 415, "y": 15,  "girada": true },
        { "pieza": "B", "x": 10,  "y": 320, "girada": false },
        { "pieza": "B", "x": 415, "y": 420, "girada": false },
        { "pieza": "C", "x": 720, "y": 15,  "girada": false }
      ]
    },
    {
      "colocaciones": [
        { "pieza": "B", "x": 10, "y": 15, "girada": false }
      ]
    }
  ],
  "aprovechamiento": { "num": 460000, "den": 1319200 }
}
```

Comprobación: huellas en la plancha 0: A [10,410]×[15,315]; A girada [415,715]×[15,415]; B [10,310]×[320,520]; B [415,715]×[420,620]; C [720,920]×[15,215]. Todas dentro de U y separadas al menos K = 5 (por ejemplo, 410 + 5 ≤ 415 y 315 + 5 ≤ 320). num = 2 × 120 000 + 3 × 60 000 + 40 000 = 460 000; den = 2 × 970 × 680 = 1 319 200. Aprovechamiento mostrado: 34.86% (ver §4).

### 3.4 Ejemplo de solución de guillotina de 2 etapas (todos sus casos especiales)

Pedido: igual que el de 2.2 salvo `id`, `corte` y `piezas`:

```json
{
  "formato": "retall-pedido/1",
  "id": "ejemplo-g2",
  "unidad": "mm",
  "plancha": {
    "ancho": 1000,
    "alto": 700,
    "margenes": { "izquierdo": 10, "derecho": 20, "inferior": 15, "superior": 5 }
  },
  "kerf": 5,
  "corte": "g2",
  "piezas": [
    { "id": "A", "ancho": 400, "alto": 300, "cantidad": 2, "giro": "giro90" },
    { "id": "B", "ancho": 300, "alto": 200, "cantidad": 1, "giro": "fija" },
    { "id": "D", "ancho": 970, "alto": 680, "cantidad": 1, "giro": "fija" },
    { "id": "E", "ancho": 300, "alto": 680, "cantidad": 3, "giro": "fija" },
    { "id": "F", "ancho": 300, "alto": 677, "cantidad": 1, "giro": "fija" }
  ]
}
```

Solución:

```json
{
  "formato": "retall-solucion/1",
  "pedido": "ejemplo-g2",
  "planchas": [
    {
      "colocaciones": [
        { "pieza": "A", "x": 10,  "y": 15,  "girada": false },
        { "pieza": "A", "x": 415, "y": 15,  "girada": true },
        { "pieza": "B", "x": 10,  "y": 420, "girada": false }
      ],
      "arbol": {
        "tipo": "corte",
        "cortes": "horizontales",
        "hijos": [
          {
            "desde": 15, "hasta": 415,
            "tipo": "corte",
            "cortes": "verticales",
            "hijos": [
              { "desde": 10,  "hasta": 410, "tipo": "pieza", "colocacion": 0 },
              { "desde": 415, "hasta": 715, "tipo": "pieza", "colocacion": 1 },
              { "desde": 720, "hasta": 980, "tipo": "desperdicio" }
            ]
          },
          { "desde": 420, "hasta": 620, "tipo": "pieza", "colocacion": 2 },
          { "desde": 625, "hasta": 695, "tipo": "desperdicio" }
        ]
      }
    },
    {
      "colocaciones": [
        { "pieza": "D", "x": 10, "y": 15, "girada": false }
      ],
      "arbol": { "tipo": "pieza", "colocacion": 0 }
    },
    {
      "colocaciones": [
        { "pieza": "E", "x": 10,  "y": 15, "girada": false },
        { "pieza": "E", "x": 315, "y": 15, "girada": false }
      ],
      "arbol": {
        "tipo": "corte",
        "cortes": "horizontales",
        "hijos": [
          {
            "desde": 15, "hasta": 695,
            "tipo": "corte",
            "cortes": "verticales",
            "hijos": [
              { "desde": 10,  "hasta": 310, "tipo": "pieza", "colocacion": 0 },
              { "desde": 315, "hasta": 615, "tipo": "pieza", "colocacion": 1 },
              { "desde": 620, "hasta": 977, "tipo": "desperdicio" }
            ]
          }
        ]
      }
    },
    {
      "colocaciones": [
        { "pieza": "E", "x": 10, "y": 15, "girada": false }
      ],
      "arbol": {
        "tipo": "corte",
        "cortes": "horizontales",
        "hijos": [
          { "desde": 15, "hasta": 695, "tipo": "pieza", "colocacion": 0 }
        ]
      }
    },
    {
      "colocaciones": [
        { "pieza": "F", "x": 10, "y": 15, "girada": false }
      ],
      "arbol": {
        "tipo": "corte",
        "cortes": "horizontales",
        "hijos": [
          { "desde": 15, "hasta": 692, "tipo": "pieza", "colocacion": 0 }
        ]
      }
    }
  ],
  "aprovechamiento": { "num": 1774700, "den": 3298000 }
}
```

Casos especiales que cubre:

| Caso | Dónde |
|---|---|
| Raíz con cortes horizontales y kerf entre franjas (s_{j+1} = e_j + K) | Plancha 0: franjas [15,415], [420,620], [625,695]; 415 + 5 = 420, 620 + 5 = 625; empieza en 15 = mInf y acaba en 695 = H − mSup. |
| Nodo de profundidad 2 con cortes verticales y kerf | Franja [15,415]: hijos [10,410], [415,715], [720,980]; acaba en 980 = W − mD. |
| Hoja «pieza» de profundidad 3 con recorte en `y` | Colocación 0: huella [10,410]×[15,315] en la hoja [10,410]×[15,415]: coincide en `x`, 300 ≤ 400 en `y`. |
| Hoja «pieza» de profundidad 3 exacta y girada | Colocación 1: A girada, huella [415,715]×[15,415] = hoja. |
| Hoja «pieza» de profundidad 2 (franja sin cortes verticales) con recorte en `x` | Colocación 2: huella [10,310]×[420,620] en la hoja [10,980]×[420,620]: coincide en `y`, 300 ≤ 970 en `x`. |
| Hoja «desperdicio» de profundidad 3 | [720,980] dentro de la franja [15,415]. |
| Hoja «desperdicio» de profundidad 2 | Franja [625,695]. |
| Raíz que es una hoja «pieza» (huella = U) | Plancha 1: D, huella [10,980]×[15,695] = U. |
| Raíz con un solo hijo que es un nodo de cortes verticales (la primera etapa no corta) | Plancha 2: hijo [15,695] = [mInf, H − mSup], con hijos [10,310], [315,615], [620,977]; 310 + 5 = 315, 615 + 5 = 620; el último acaba en 977 < W − mD (fila siguiente). |
| Hoja «pieza» de profundidad 3 exacta sin girar | Plancha 2, colocaciones 0 y 1: huellas [10,310]×[15,695] y [315,615]×[15,695] = hojas. |
| Raíz con un solo hijo que es una hoja «pieza», con recorte en `x` | Plancha 3: hijo [15,695]; huella [10,310]×[15,695] en la hoja [10,980]×[15,695]: coincide en `y`, 300 ≤ 970 en `x`. |
| Sobrante final (R16): el último hijo acaba antes del fin de la región | Plancha 4: hijo único [15,692], hoja «pieza» con recorte en `x` (huella [10,310]×[15,692]); f = 695 y 695 − 5 = 690 ≤ 692 ≤ 695. El kerf del corte en 692, [692,697], sale 2 de U y cae en mSup = 5. |
| Sobrante final (R16) en un nodo de profundidad 2: el último hijo, de profundidad 3, acaba antes del fin de la región | Plancha 2: último hijo [620,977], desperdicio; W − mD − K = 975 ≤ 977 ≤ 980 = W − mD. El kerf [977,982] cubre el sobrante [977,980] y entra 2 en el margen derecho. Acabar el desperdicio en 977 y no en 980 es a propósito, para cubrir este caso; acabar en 980 también es válido. |
| Márgenes distintos en los cuatro lados | Pedido. |

num = 2 × 120 000 + 60 000 + 659 600 + 3 × 204 000 + 203 100 = 1 774 700; den = 5 × 970 × 680 = 3 298 000. Aprovechamiento mostrado: ⌊1 774 700 × 10 000 / 3 298 000⌋ = 5381 → 53.81%.

## 4. Porcentaje de aprovechamiento mostrado (cuestión A15)

El porcentaje de aprovechamiento que muestren la CLI, el SVG o los informes se deriva de la fracción `num/den` así (los gaps del juez se redondean en el otro sentido, hacia +∞: `judge/ejecutor/NOTAS.md`, «Métricas»):

- Centésimas de punto porcentual, **truncando** hacia abajo: `c = ⌊num × 10 000 / den⌋`, calculado en enteros sin desbordamiento (por ejemplo, u128).
- Texto: `⌊c / 100⌋`, un punto, `c mod 100` con dos cifras, y `%`, sin espacio. Ejemplos: 460000/1319200 → `34.86%`; 1774700/3298000 → `53.81%`; 1/1 → `100.00%`.
- Se trunca para no mostrar nunca más aprovechamiento del real (no aparece `100.00%` salvo que lo sea).

## 5. Contrato del validador

Lo necesitan los dos validadores (3.3, 3.4) para que su salida sea comparable en 3.5.

### 5.1 Invocación

```
<validador> <pedido.json> <solucion.json> [<pedido.json> <solucion.json> ...]
<validador> --lista <archivo>
```

- Cada par de rutas es un **caso**. Con `--lista`, el archivo se divide en líneas por LF y cada línea no vacía es `<ruta del pedido><TAB><ruta de la solución>`. Un CR en cualquier parte del archivo es error de uso (§5.5).
- **Nombre del caso:** el último segmento de la ruta de la solución tal como se escribe (el texto que sigue a la última `/`, o la ruta entera si no tiene `/`; sin normalizar la ruta), quitando un sufijo final `.json` exacto, en minúsculas (cualquier otra extensión, como `.JSON` o `.txt`, se conserva). El nombre del caso debe cumplir el patrón de identificadores (§1); si no, es error de uso (§5.5).
- Un archivo que no se puede leer se informa como error de formato de ese caso, y el validador sigue con los demás.
- Las rutas relativas, en los argumentos y en la lista, se resuelven desde el directorio de trabajo del validador.

### 5.2 Errores de formato

Se informan como `ERROR <caso> F <motivo>`:

- Documento que no es JSON válido en UTF-8, cuya raíz no es un objeto, con claves duplicadas en algún objeto o con más de 32 niveles de anidamiento (cada objeto o array cuenta un nivel; la raíz es el nivel 1).
- Documento que empieza por BOM (U+FEFF), que contiene un escape `\uD800`–`\uDFFF` sin su pareja (alto seguido de bajo) o con claves duplicadas después de desescapar (`"kerf"` y `"k\u0065rf"` son la misma clave).
- Campo obligatorio ausente, campo desconocido, `null` o tipo JSON incorrecto.
- Entero con parte decimal o exponente, o fuera de [−2^63, 2^63 − 1].
- Identificador que no cumple el patrón.
- `formato` distinto del indicado; `giro`, `cortes` o `tipo` fuera de sus valores.
- `pedido` de la solución distinto del `id` del pedido.
- `arbol` presente con `corte = "libre"`; `desde`/`hasta` en la raíz o ausentes en otro nodo.

### 5.3 Qué regla se informa

Para cada caso se escribe **una sola línea**: `VALID <caso>` o `ERROR <caso> <código> <motivo>`. Si hay varios fallos, se informa el **primero** en este orden:

1. Formato del pedido (`F`).
2. R1, R2, …, R6, en orden numérico. Si alguna falla, la solución no se lee.
3. Formato de la solución (`F`).
4. R7, R8, …, R21, en orden numérico. Cada regla se comprueba en **todas** las planchas antes de pasar a la siguiente, así que se informa la regla de número más bajo que falle en cualquier parte de la solución.
5. R22.

El `<motivo>` es texto libre UTF-8 sin LF ni CR. Las líneas de la salida se separan solo por LF: quien la lea no la parte por ningún otro carácter (U+0085, U+2028, U+2029…), y separa los campos de cada línea por los tres primeros espacios como máximo, porque el motivo puede contener espacios. Al comparar validadores (3.5) se comparan el veredicto y el código (`F`, `R1`…`R22`), no el motivo.

### 5.4 Aritmética

Los validadores evalúan todas las sumas y comparaciones de las reglas sin desbordamiento posible (por ejemplo, en i128). Esto importa sobre todo en R16, donde `desde` y `hasta` pueden valer hasta 2^63 − 1 en una solución hostil.

### 5.5 Resumen y código de salida

Última línea: `RESUMEN validas=N invalidas=M`, con N + M = número de casos (un caso con R22 cuenta como inválido). Código de salida: 0 si todos los casos son válidos; 1 si alguno es inválido; 2 si hubo algún R22 o un error de uso (argumentos mal formados). Son errores de uso: ningún caso (sin argumentos, o una lista sin líneas no vacías); número impar de rutas; `--lista` sin archivo o con más argumentos; cualquier argumento que empiece por `--` salvo `--lista` como primer argumento; archivo de lista que no se puede leer o no es UTF-8; línea no vacía de la lista sin exactamente un TAB que separe dos rutas no vacías; CR en el archivo de lista (§5.1); nombre de caso que no cumple el patrón o que es `.` o `..` (§5.1); dos casos de la misma invocación con el mismo nombre, comparados byte a byte. Con error de uso no se escribe ninguna línea de caso ni `RESUMEN`, y el mensaje va a stderr. Así, el código 2 con `RESUMEN` indica R22, y sin `RESUMEN`, error de uso.

Si una escritura en la salida devuelve un error (por ejemplo, `EPIPE` porque quien lee ha cerrado la tubería), el validador termina con código 2 y no se garantiza `RESUMEN`. Una salida que se descarta sin error (redirigida a `/dev/null`, o un descriptor cerrado que el entorno sustituye por `/dev/null` antes de arrancar) no es un fallo: el código de salida es el de los casos. Quien necesite el resultado lo lee por una tubería o un archivo y comprueba que hay `RESUMEN`. Cualquier código de salida distinto de 0, 1 y 2 (por ejemplo, un pánico) es un fallo del validador. Un código 0 o 1 sin `RESUMEN` también es un fallo del validador. El contrato no fija el tiempo de ejecución: el ejecutor del juez aplica su propio límite a cada invocación, y un validador que lo supera es un fallo del juez, que no cuenta la solución ni como válida ni como inválida. Los fallos al escribir en stderr no están regulados: el validador puede terminar con código 2 o con cualquier otro código, que este apartado ya trata como fallo del validador.

## 6. Invocación del solver

La línea de órdenes con la que el juez lanza el solver, y lo que cuenta como fallo, están en `judge/ejecutor/NOTAS.md`, «Contrato con el solver». Forma parte de este contrato.
