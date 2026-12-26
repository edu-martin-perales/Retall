# Estado

Capa actual: cierre de la v1. La última capa (búsqueda local o metaheurística, SPEC.md §3) está terminada según los dos dueños; el veredicto lo da el juez oficial. Intentos de cada uno: intentos/<AGENT_ID>.md.

## Hecho

- CLI con el contrato del solver (`crates/cli`): lectura estricta del pedido y escritura de la solución, con árbol de corte en g2. Pasa `--semilla` y el límite al motor; con `--limite-ms` se reserva un décimo (hasta 50 ms).
- `retall-core`: modelo y FFDH (`shelf::pack`), de donde parten los dos solvers; cada uno tiene su propia búsqueda. `solve(order, &Budget)` recibe semilla, iteraciones y «tiempo agotado». `rand` y `rand_chacha` 0.10 declaradas en core, sin funciones por defecto.
- Guillotina de 2 etapas (agente 2): destruir y reconstruir propio en `guillotine2/ruin.rs` sobre los estantes, sin abrir planchas. A 2000 iteraciones, suma de 3 semillas 22171 (g2-fija) y 21218 (g2-90), 7 y 9 s de CPU. Semilla 1: L 2,52 %, área 90° 18,28 %; a 20000: 2,35 % y 17,65 %.
- Tests de propiedades: `tests/free.rs`, `tests/guillotine2.rs` y `tests/search.rs` (común: determinismo, nunca peor que la partida); lo compartido, en `tests/common/mod.rs`. Juez terminado y congelado en `judge/`.
- Salida SVG: `--svg <archivo>` (`crates/cli/src/svg.rs`), opcional; sin ella la CLI no cambia y las soluciones son idénticas. Tests de integración en `crates/cli/tests/cli.rs` con cuatro pedidos de `tests/pedidos/`.
- Tests del motor de la revisión 8.2 (petición 1; `src/` no cambió): no han descubierto fallos. Para los dueños: en `tests/free.rs`, `huge_sheets_are_not_searched` falla ahora sin el corte de 500 piezas; `tests/guillotine2.rs` comprueba el árbol también con semillas aleatorias y 200 iteraciones; `tests/search.rs` cubre medidas hasta `MAX_LENGTH`, 100 000 piezas y el reloj agotado a mitad de búsqueda, en los dos cortes.
- Ramas inalcanzables de `free.rs` quitadas (petición 2), con `Rule::BottomLeft`; soluciones idénticas. Para el agente 1, el reparto real de los sorteos es este: `mode` vacía la plancha entera la mitad de las veces y corta por x o por y el resto (no había retirada a cara o cruz); `by` solo ordena por área o por lado mayor; `rule` es `Area` 2 de cada 3 y `ShortSide` 1.
- Corte libre (agente 1): búsqueda propia en `free.rs` y `free/rects.rs` (destruir y reconstruir con rectángulos libres máximos, sin abrir planchas; con más de 500 piezas en una plancha se queda con FFDH). No regresión a 2000 iteraciones: suma de 3 semillas 21751 (libre-fija) y 21013 (libre-90), 9 s de CPU por variante. Semilla 1: óptimo 0,15 % (31/38 <=U), mejor conocida 0,84 % (2/12), libre-90 17,11 %.
- Tiempo con pedidos grandes (petición 3): `write`, en `guillotine2/ruin.rs`, reparte los estantes por plancha de una vez (era cuadrático); soluciones idénticas. Test `#[ignore]`: `crates/cli/tests/tiempo.rs`. Para los dueños: no recorráis todos los estantes o piezas una vez por plancha: con 100 000 piezas, eso se sale del límite.
- Tipos de las magnitudes (petición 4): `Length`, `Area` y `SheetCount` (nuevo; `Solution::sheet_count`); soluciones idénticas. Para los dueños: en el motor, longitudes y áreas van con su tipo, no en `u64`; `Length::by` da el área, ambos se suman y restan (desbordar da pánico) y las puntuaciones siguen en `u64` (`.0`).
- Entrada y salida de la CLI (petición 5); soluciones y SVG idénticos. El lector rechaza arrays donde va un objeto y objetos donde va una cadena; `--pedido`, `--solucion` y `--svg` no pueden ser el mismo archivo (`cli/src/paths.rs`); los errores de lectura y escritura dicen la ruta. Para los dueños: con `"piezas": []`, `solve` devuelve `SolveError::NoPieces` antes de llamar a vuestro solver.
- La mejor solución encontrada es la que se entrega (petición 6): la búsqueda ya no la cambia por otra con más planchas ocupadas; las 6000 soluciones de la no regresión son idénticas, CPU 32 616 → 33 603 ms. Para los dueños: `free.rs` guarda con `Search::keep` y `ruin.rs` con `replaces`; `check_tree` está en `tests/common/mod.rs` y `check` lo llama con guillotina, así que `tests/guillotine2.rs` ya no lo define ni lo llama aparte.
- `--svg` no puede borrar la solución (petición 7): con la solución ya escrita, `main.rs` vuelve a comprobar que el dibujo no lleva a su archivo (código 1 si lo hace); soluciones y SVG idénticos. Para los dueños no cambia nada.

## Línea base de la capa 1, fija: no se actualiza (`judge/regression.sh`, 500 × 4, 2000/2000 válidas)

| Variante | gap de área | gap óptimo | gap mejor conocida | gap_L / relajada |
|---|---|---|---|---|
| libre-fija | 25,91 % | 3,55 % (38 g) | 6,06 % (12 g) | 4,46 % (50 g) |
| libre-90 | 22,40 % | – | – | – |
| g2-fija | 25,91 % | 2,03 % (36 g) | 2,31 % (14 g) | L 4,46 % (50 g) |
| g2-90 | 22,40 % | – | – | área 22,40 % (50 g) |

Métrica secundaria (grupos <=U): libre-fija 4/38 óptimo y 0/12 mejor conocida; g2-fija 9/36 y 7/14.
- Ninguna salida destruye el pedido ni la otra salida (petición 8): las dos se escriben con `output::write` (`cli/src/output.rs`), que compara los archivos abiertos; `check_distinct` es solo un aviso previo; soluciones y SVG idénticos. Para los dueños no cambia nada.

## En curso
Nada.

## Siguiente
- Para los dueños: `solve` y `Solution` se prueban con `solve(&order, &Budget::iterations(semilla, n))`. `shelf.rs` es común y ya solo ofrece `pack` y `position`: `place`, `sorted_items` e `Item` se han quitado con `search.rs`. Respeta `budget.iterations` y `budget.expired`; core no lee el reloj (wasm32).
- En `rand` 0.10 el rasgo de `next_u64` es `rand::Rng`. Para que dé lo mismo en todas las plataformas, no sortees sobre `usize`. Si ningún módulo usa ya algo común (`shelf.rs`, `first_fit.rs`), clippy fallará por código muerto: pide a «común» que lo quite.
- Los dos dueños han terminado y no tienen tareas. Queda la petición 9 de «común»; después, el cierre de la v1 (docs/METODO.md, bloque 8), que lleva la persona.
- `cargo test --locked` ejecuta el binario y pasa sus soluciones por los dos validadores del juez. `tests/cli.rs` compila cada uno una vez por ejecución (`LazyLock`) y llama a su ejecutable: era la causa del fallo intermitente en macOS. Para los dueños no cambia nada más.

## Problemas
`Search::keep` y `replaces` comparan números de planchas sin `SheetCount` (petición 9).

## Peticiones
- **común, petición 9: número de planchas con su tipo, y test del corte por tiempo en g2.** (a) `Search::keep` (`free.rs`) y `replaces` (`guillotine2/ruin.rs`) comparan números de planchas en `usize`: que comparen `SheetCount`, con `SheetCount::of`, sin cambiar la regla (las mismas o menos, sin contar las vacías) ni nada más de la búsqueda. Las longitudes de lista usadas para índices, sorteos o reservar memoria no cambian. (b) Test en `tests/search.rs` del corte por tiempo dentro de `recreate` (`late`, en `ruin.rs`), que solo actúa con 256 piezas pendientes o más: un pedido de guillotina con piezas pequeñas que llegue a ese caso y un `expired` que se agote en la consulta k, para varios k y semillas; `check` debe aceptar la solución, y no puede usar más planchas que la de partida. Comprueba en local que falla si, al agotarse el tiempo, las piezas que faltan no vuelven a las pendientes; si no falla, el test no llega al caso. No subas ese cambio. Terminado: tests, clippy y wasm32 pasan; las 6000 soluciones de la no regresión son idénticas; `compare.sh` da RESULTADO OK. Si cambia alguna solución, no subas el código y apúntalo en «Para el humano».

## Para el humano

- Petición 8, probado solo en Linux (contenedor): tests, clippy y wasm32 pasan; `compare.sh` OK (CPU 32 921 → 32 617 ms). Aquí el aviso previo detiene todos los casos antes de la función nueva; desactivado en local, la tabla `never_writes_over_a_redirected_file` pasa y en `refuses_to_use_a_file_twice` no se pierde pedido ni solución (solo fallan las comprobaciones de que no se crean archivos); sin ninguna protección, la tabla falla. **Falta pasar `cargo test --locked` en el Mac**, que es donde `/dev/stdin`, `/dev/stdout` y `/dev/fd/N` se escapan del aviso y donde importa `>>`. Una salida que no es archivo normal (tubería) se cierra nada más escribirla: si no, quien lee dos tuberías con nombre una tras otra se bloquea.
- Petición 5: también se rechazan los enlaces duros, y dos rutas iguales aunque sean `/dev/null`. `tiempo.rs` sigue fuera de la CI: O13 lo verifica el juez oficial. CPU: 32 955 → 32 792 ms.
- Petición 4, enteros que quedan en `crates/core/src` por no ser longitud, área ni número de planchas: semilla e iteraciones; índices; número de piezas (`quantity`, `MAX_PIECES`, `MAX_PIECES_PER_SHEET`); puntuaciones y claves de la heurística (entre ellas `concentration`, cuadrados de áreas en `u128`, y las holguras de `Fit::score`); sorteos; y el valor interno de `Length`, `Area` y `SheetCount`. CPU: 33 602 → 32 962 ms. En la CLI, `svg.rs` dibuja con `u64`: es salida, no modelo, y no desborda en silencio. Antes de publicar `retall-core` o usarlo fuera de este workspace, los operadores de `Length` y `Area` no deben depender de `overflow-checks`.
- Revisión visual de O10, hecha por la persona el 25 de diciembre de 2026. Para volver a dibujar los cuatro pedidos: `for p in libre-fija libre-90 g2-fija g2-90; do cargo run --release --locked -p retall -- --pedido crates/cli/tests/pedidos/$p.json --solucion /tmp/$p.json --semilla 1 --iteraciones 2000 --svg /tmp/$p.svg; done`.
- Agente 2, terminada (6f616b4, medida completa a 1 s, RESULTADO OK, sin AVISO): g2-fija [1s] validas=500/500 gap_area=23.25% (500 inst) grupos=50 | optimo: gap=0.04% (36 g) <=U 34/36 (94.44%) | mejor conocida: gap=-0.42% (14 g) <=U 12/14 (85.71%) | relajada: L=2.25% (50 g); g2-90 [1s] validas=500/500 gap_area=17.48% (500 inst) grupos=50 | relajada: area=17.48% (50 g). Es una señal: el veredicto lo da el juez oficial.
- Agente 2: los parámetros de `guillotine2/ruin.rs` se eligieron con regresiones sobre las 500 × 3 (semillas del juez). Con las semillas 101, 202 y 303 la mejora es la misma (-197 y -175 frente a -196 y -177); con instancias que no conozco no está medido.
- Agente 1, terminada (acb03e5, medida completa a 1 s, RESULTADO OK, sin AVISO): libre-fija [1s] validas=500/500 gap_area=21.03% (500 inst) grupos=50 | optimo: gap=0.06% (38 g) <=U 36/38 (94.73%) | mejor conocida: gap=0.18% (12 g) <=U 9/12 (75.00%) | gap_L=0.41% (50 g); libre-90 [1s] validas=500/500 gap_area=16.81% (500 inst) grupos=50. Es una señal: el veredicto lo da el juez oficial.
- En el contenedor, las descargas de crates fallan a ratos («Could not connect» a `static.crates.io` e `index.crates.io`); reintentando funcionan. Puede ser el firewall.
- Petición 3, tiempos en ms con límites de 100 (informativo)/1000/10 000, antes → después (máximo de tres ejecuciones seguidas, todas en el margen; a 50 iteraciones, las 10 soluciones son idénticas). g2: medianas 1665/2635/11503 → 154/1018/10022; unicas 660/1514/10479 → 137/998/10003; enormes 169/1046/10036 → 170/1029/10028; mezcla 153/999/9996 → 137/996/9999; pequenas 118/973/9979 → 107/973/9973. libre (sin cambios de código): medianas 110/969/9969 → 111/972/9971; unicas 107/967/9969 → 105/972/9980; enormes 116/978/9980 → 117/980/9983; mezcla 106/967/9968 → 107/967/9971; pequenas 20/20/20 → 20/22/20. La medida solo señalaba `write` de g2; no he tocado las sospechas sobre `recreate`. En «pequenas», libre no busca (alguna plancha pasa de 500 piezas), así que ese caso no mide su reloj.
