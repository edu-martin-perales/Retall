Eres una sesión del juez. Esta carpeta es una copia de judge/ de un proyecto en Rust, con su propio git y rust-toolchain.toml. No contiene el código del producto y no debes buscarlo fuera de ella. Trabaja solo en esta carpeta.

Tarea: añadir 13 casos hechos a mano sobre kerf y márgenes, y un test que compruebe que los dos validadores dan el veredicto esperado. Una persona ya ha comprobado los casos: son la referencia.

Límites:
- No leas nada de judge/validator-a/ ni de judge/validator-b/, tampoco con órdenes de terminal o scripts. Solo puedes compilarlos y ejecutarlos.
- No cambies los validadores, judge/REGLAS.md, judge/FORMATO.md ni ningún archivo que ya exista. Sin dependencias nuevas.
- Si un validador no da lo esperado, no cambies el caso, el veredicto esperado, el test ni el validador: déjalo fallar e informa. Lo mismo si crees que un caso está mal: di por qué, citando la regla.

Pasos:
1. Crea en judge/casos/a-mano/ los archivos de «Datos», con el contenido literal.
2. Antes de ejecutar nada, repasa cada caso con judge/REGLAS.md y judge/FORMATO.md (el orden de los códigos está en §5.3) y anota el veredicto que te sale y la cuenta.
3. Escribe judge/ejecutor/tests/casos_a_mano.rs, con un comentario //! que diga qué comprueba. El test:
   a) compila los dos validadores con env!("CARGO") y build --release --locked --quiet --manifest-path <judge>/validator-a/Cargo.toml (igual con validator-b), quitando CARGO_TARGET_DIR del entorno de esa orden; <judge> es la carpeta superior de env!("CARGO_MANIFEST_DIR"). Los ejecutables quedan en <judge>/validator-<a|b>/target/release/validator-<a|b>;
   b) lee judge/casos/a-mano/casos.txt: ignora las líneas vacías y las que empiezan por #; las demás tienen exactamente tres campos separados por espacios: esperado, pedido y solución. Falla si no hay ningún caso, si un archivo *.solucion.json de la carpeta no está en la lista o si está repetido;
   c) escribe en env!("CARGO_TARGET_TMPDIR") una lista con rutas absolutas (<pedido><TAB><solución>) y llama a ejecutor::proceso::validar con cada validador;
   d) compara el código de cada validador con el esperado, junta todas las diferencias y falla al final con una línea por diferencia: caso, validador, esperado, obtenido y motivo.
4. Comprueba que el test sabe fallar: cambia por turnos un esperado VALID a R12 y un R14 a VALID, mira que falla en los dos validadores y deshaz los cambios.
5. Ejecuta en judge/ejecutor: cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings y cargo test --locked.

No hagas commit ni push. Al acabar, deja en la raíz:
- juez.patch: git add -N judge && git diff -- judge > juez.patch. Solo puede contener judge/casos/a-mano/ y judge/ejecutor/tests/casos_a_mano.rs. Comprueba con git apply --check que se aplica en un clon limpio de esta copia.
- INFORME.md, breve: una tabla con caso, esperado, tu cuenta del paso 2, A y B; la salida de los pasos 4 y 5; cuánto tarda el test nuevo; qué no coincide, y qué queda sin decidir o sin comprobar.

## Datos

**`casos.txt`**
```text
# Casos a mano de kerf y márgenes (SPEC.md O8 y §2.2, punto 5).
# Preparados por el Asesor a partir de REGLAS.md; cuentas comprobadas a mano por Edu.
# Los comprueba judge/ejecutor/tests/casos_a_mano.rs con los dos validadores.
# Área útil: x de 1 a 10, y de 3 a 13. B girada mide 3x5.
# esperado pedido solución

# Kerf justo en los dos ejes (4+2=6, 8+2=10) y piezas en los cuatro bordes.
VALID libre-k2.pedido.json libre-v1.solucion.json
# Kerf 0: las piezas se tocan (7=7, 6=6).
VALID libre-k0.pedido.json libre-v2.solucion.json
# Margen izquierdo: 0 < 1.
R12 libre-k2.pedido.json libre-i1.solucion.json
# Margen derecho: 7+4=11 > 10.
R12 libre-k2.pedido.json libre-i2.solucion.json
# Margen inferior: 2 < 3.
R12 libre-k2.pedido.json libre-i3.solucion.json
# Margen superior: 11+3=14 > 13.
R12 libre-k2.pedido.json libre-i4.solucion.json
# Kerf corto en x: 5+2=7 > 6.
R14 libre-k2.pedido.json libre-i5.solucion.json
# Kerf corto en y: 9+2=11 > 10.
R14 libre-k2.pedido.json libre-i6.solucion.json
# Kerf corto en diagonal: 5+2=7 > 6 y 6+2=8 > 7.
R14 libre-k2.pedido.json libre-i7.solucion.json
# Kerf 0, solape de 1x1: x de 4 a 5, y de 5 a 6.
R13 libre-k0.pedido.json libre-i8.solucion.json

# Guillotina: franjas 3-8 y 10-13 (8+2=10); dentro, 4+2=6.
VALID g2-k2.pedido.json g2-v1.solucion.json
# Hueco de más entre franjas: 6+2=8, empieza en 9.
R16 g2-k2.pedido.json g2-i1.solucion.json
# Hueco de menos antes del desperdicio: 5+2=7, empieza en 6.
R16 g2-k2.pedido.json g2-i2.solucion.json
```

**`libre-k2.pedido.json`**
```json
{
  "formato": "retall-pedido/1",
  "id": "libre-k2",
  "unidad": "mm",
  "plancha": {
    "ancho": 12,
    "alto": 17,
    "margenes": { "izquierdo": 1, "derecho": 2, "inferior": 3, "superior": 4 }
  },
  "kerf": 2,
  "corte": "libre",
  "piezas": [
    { "id": "A", "ancho": 4, "alto": 3, "cantidad": 2, "giro": "fija" },
    { "id": "B", "ancho": 5, "alto": 3, "cantidad": 1, "giro": "giro90" }
  ]
}
```

**`libre-k0.pedido.json`**
```json
{
  "formato": "retall-pedido/1",
  "id": "libre-k0",
  "unidad": "mm",
  "plancha": {
    "ancho": 12,
    "alto": 17,
    "margenes": { "izquierdo": 1, "derecho": 2, "inferior": 3, "superior": 4 }
  },
  "kerf": 0,
  "corte": "libre",
  "piezas": [
    { "id": "A", "ancho": 4, "alto": 3, "cantidad": 2, "giro": "fija" },
    { "id": "B", "ancho": 5, "alto": 3, "cantidad": 1, "giro": "giro90" }
  ]
}
```

**`g2-k2.pedido.json`**
```json
{
  "formato": "retall-pedido/1",
  "id": "g2-k2",
  "unidad": "mm",
  "plancha": {
    "ancho": 12,
    "alto": 17,
    "margenes": { "izquierdo": 1, "derecho": 2, "inferior": 3, "superior": 4 }
  },
  "kerf": 2,
  "corte": "g2",
  "piezas": [
    { "id": "A", "ancho": 4, "alto": 3, "cantidad": 2, "giro": "fija" },
    { "id": "B", "ancho": 5, "alto": 3, "cantidad": 1, "giro": "giro90" }
  ]
}
```

**`libre-v1.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "libre-k2",
  "planchas": [
    { "colocaciones": [
      { "pieza": "A", "x": 1, "y": 10, "girada": false },
      { "pieza": "A", "x": 6, "y": 3, "girada": false },
      { "pieza": "B", "x": 1, "y": 3, "girada": true }
    ] }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`libre-v2.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "libre-k0",
  "planchas": [
    { "colocaciones": [
      { "pieza": "A", "x": 3, "y": 3, "girada": false },
      { "pieza": "B", "x": 7, "y": 3, "girada": true },
      { "pieza": "A", "x": 3, "y": 6, "girada": false }
    ] }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`libre-i1.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "libre-k2",
  "planchas": [
    { "colocaciones": [
      { "pieza": "A", "x": 1, "y": 10, "girada": false },
      { "pieza": "A", "x": 6, "y": 3, "girada": false },
      { "pieza": "B", "x": 0, "y": 3, "girada": true }
    ] }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`libre-i2.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "libre-k2",
  "planchas": [
    { "colocaciones": [
      { "pieza": "A", "x": 1, "y": 10, "girada": false },
      { "pieza": "A", "x": 7, "y": 3, "girada": false },
      { "pieza": "B", "x": 1, "y": 3, "girada": true }
    ] }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`libre-i3.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "libre-k2",
  "planchas": [
    { "colocaciones": [
      { "pieza": "A", "x": 1, "y": 10, "girada": false },
      { "pieza": "A", "x": 6, "y": 3, "girada": false },
      { "pieza": "B", "x": 1, "y": 2, "girada": true }
    ] }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`libre-i4.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "libre-k2",
  "planchas": [
    { "colocaciones": [
      { "pieza": "A", "x": 1, "y": 11, "girada": false },
      { "pieza": "A", "x": 6, "y": 3, "girada": false },
      { "pieza": "B", "x": 1, "y": 3, "girada": true }
    ] }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`libre-i5.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "libre-k2",
  "planchas": [
    { "colocaciones": [
      { "pieza": "A", "x": 1, "y": 10, "girada": false },
      { "pieza": "A", "x": 6, "y": 3, "girada": false },
      { "pieza": "B", "x": 2, "y": 3, "girada": true }
    ] }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`libre-i6.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "libre-k2",
  "planchas": [
    { "colocaciones": [
      { "pieza": "A", "x": 1, "y": 10, "girada": false },
      { "pieza": "A", "x": 6, "y": 3, "girada": false },
      { "pieza": "B", "x": 1, "y": 4, "girada": true }
    ] }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`libre-i7.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "libre-k2",
  "planchas": [
    { "colocaciones": [
      { "pieza": "A", "x": 1, "y": 3, "girada": false },
      { "pieza": "A", "x": 6, "y": 7, "girada": false },
      { "pieza": "B", "x": 1, "y": 8, "girada": true }
    ] }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`libre-i8.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "libre-k0",
  "planchas": [
    { "colocaciones": [
      { "pieza": "A", "x": 1, "y": 3, "girada": false },
      { "pieza": "A", "x": 4, "y": 5, "girada": false },
      { "pieza": "B", "x": 1, "y": 8, "girada": true }
    ] }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`g2-v1.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "g2-k2",
  "planchas": [
    {
      "colocaciones": [
        { "pieza": "A", "x": 1, "y": 10, "girada": false },
        { "pieza": "A", "x": 6, "y": 3, "girada": false },
        { "pieza": "B", "x": 1, "y": 3, "girada": true }
      ],
      "arbol": { "tipo": "corte", "cortes": "horizontales", "hijos": [
        { "desde": 3, "hasta": 8, "tipo": "corte", "cortes": "verticales", "hijos": [
          { "desde": 1, "hasta": 4, "tipo": "pieza", "colocacion": 2 },
          { "desde": 6, "hasta": 10, "tipo": "pieza", "colocacion": 1 }
        ] },
        { "desde": 10, "hasta": 13, "tipo": "pieza", "colocacion": 0 }
      ] }
    }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

**`g2-i1.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "g2-k2",
  "planchas": [
    {
      "colocaciones": [
        { "pieza": "A", "x": 1, "y": 3, "girada": false },
        { "pieza": "A", "x": 1, "y": 9, "girada": false }
      ],
      "arbol": { "tipo": "corte", "cortes": "horizontales", "hijos": [
        { "desde": 3, "hasta": 6, "tipo": "pieza", "colocacion": 0 },
        { "desde": 9, "hasta": 12, "tipo": "pieza", "colocacion": 1 }
      ] }
    },
    {
      "colocaciones": [
        { "pieza": "B", "x": 1, "y": 3, "girada": true }
      ],
      "arbol": { "tipo": "corte", "cortes": "horizontales", "hijos": [
        { "desde": 3, "hasta": 8, "tipo": "pieza", "colocacion": 0 },
        { "desde": 10, "hasta": 13, "tipo": "desperdicio" }
      ] }
    }
  ],
  "aprovechamiento": { "num": 39, "den": 180 }
}
```

**`g2-i2.solucion.json`**
```json
{
  "formato": "retall-solucion/1",
  "pedido": "g2-k2",
  "planchas": [
    {
      "colocaciones": [
        { "pieza": "A", "x": 1, "y": 10, "girada": false },
        { "pieza": "A", "x": 6, "y": 3, "girada": false },
        { "pieza": "B", "x": 1, "y": 3, "girada": true }
      ],
      "arbol": { "tipo": "corte", "cortes": "horizontales", "hijos": [
        { "desde": 3, "hasta": 8, "tipo": "corte", "cortes": "verticales", "hijos": [
          { "desde": 1, "hasta": 4, "tipo": "pieza", "colocacion": 2 },
          { "desde": 6, "hasta": 10, "tipo": "pieza", "colocacion": 1 }
        ] },
        { "desde": 10, "hasta": 13, "tipo": "corte", "cortes": "verticales", "hijos": [
          { "desde": 1, "hasta": 5, "tipo": "pieza", "colocacion": 0 },
          { "desde": 6, "hasta": 10, "tipo": "desperdicio" }
        ] }
      ] }
    }
  ],
  "aprovechamiento": { "num": 39, "den": 90 }
}
```

En `g2-i1`, la última franja acaba en 12, dentro de lo permitido (de 11 a 13). El único fallo es el hueco.
