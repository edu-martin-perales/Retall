# Bitácora del orquestador

Cada entrada la escribe /orquestar al cerrar un paso: subagentes y sesiones lanzados, resultado de la puerta, paradas humanas, cambios al método y commit.

## 2026-12-06 · 3.7 Datos de referencia (a medias)

- Subagente `constructor` lanzado con el prompt literal de 3.7. Se para sin escribir nada: no puede descargar las publicaciones de pago.
- Confirmado: CLASS.zip de 2DPackLib descargable (240337 bytes, SHA-256 9f5ca94d6a9ee5c9273302b8fbddf028c3f6a1d595e80622aafe79ec55589f9c, 500 instancias). La página no declara licencia.
- Faltan (paywall): Côté, Haouari e Iori 2021 (y suplemento); Puchinger y Raidl 2007; Berkey y Wang 1987; Martello y Vigo 1998 (generadores del conjunto de control).
- Cuestiones para la persona: A8 (¿2DPackLib redistribuible?) y si los generadores de A9 se hacen ya en 3.7.
- Pendiente: parada humana para conseguir los PDF; después, relanzar 3.7 en un subagente nuevo.

## 2026-12-06 · Fuera de paso: hooks ejecutables

- Durante la primera sesión de 3.7 aparecieron cambios sin commit que no venían de ningún subagente: `stop.sh` sin permiso de ejecución (el hook `Stop` fallaba con «Permission denied») y un punto 4 nuevo en «Al empezar» de SKILL.md y docs/METODO.md (comprobar que los hooks son ejecutables).
- Parada humana: pregunté de dónde venían. Edu confirma que son suyos y pide un commit aparte.
- Comprobación: `git ls-files -s .claude/hooks` muestra 100755 en `stop.sh`.
- Commit 748b97e «stop.sh ejecutable otra vez; el orquestador comprueba los hooks». Incluye el cambio al método.
- 3.7 sigue a medias. Parada humana respondida: las fuentes están en retall-fuentes/ (preprints y una fuente secundaria, con decisión de Edu en FUENTES.md), A8 no redistribuir y A9 generadores ya. Relanzado el `constructor` en un subagente nuevo, con esas decisiones y sin editar SPEC.md.

## 2026-12-06 · 3.7 Datos de referencia (a medias, 2.ª sesión)

- Segundo subagente `constructor`: prompt literal de 3.7, más las decisiones de Edu (fuentes, A8, A9). Se le pidió no editar SPEC.md y no hacer commit.
- Se para sin escribir nada. Motivo: en REGLAS.md, la variante g2 no coincide con la fuente (2LBP de Puchinger y Raidl). R16 (m ≥ 2), R17 (raíz horizontal) y R19 (la raíz solo es hoja si la huella = U) impiden una franja única de toda la altura. Por eso una pieza fija con alto = Hu y ancho < Wu no tiene solución. Según el constructor, afecta a 149 de las 500 instancias de g2/fija.
- Reproducido por el orquestador con los dos validadores (plancha 10×10, pieza 4×10 fija). Los tres árboles posibles se rechazan: R16, R17 y R19 en A y en B.
- Sí coinciden: checksums de las fuentes; libre/fija con Côté et al. (tabla 3); emparejado de clases (Lc de Côté y L0 de Puchinger y Raidl reproducidos).
- Asesor lanzado con la cuestión. Después: segunda opinión, porque cambia reglas, y parada humana.
- Asesor: propone que en R16 la raíz admita m ≥ 1, con R17, R18 y R19 sin cambios, y un párrafo nuevo en FORMATO §3.2 y el ejemplo §3.4 ampliado. Comprobado con grep: cada texto que sustituye aparece una vez, literal. Comprobadas también las cuentas (1571600/2638400 → 59.56 %).
- Segunda opinión: «CORREGIR». Verifica en Puchinger y Raidl (2LBP = modelo de Lodi, Martello y Vigo 2004) y en LMV 2004 que un nivel de altura H es válido. Mejora el párrafo §3.2 (aclaración de R19 y del hijo desperdicio) y enumera el código y los tests de judge/ que dejan de cuadrar.
- Lo que la segunda opinión llamó «sin texto literal» venía del resumen que le pasó el orquestador; el asesor sí lo había dado. Lección: pasar la propuesta literal, no resumida.
- Parada humana: Edu aprueba la versión con las correcciones de la segunda opinión. Además, la cuestión del kerf en los bordes de g2 (sobrante de 1 a K sin árbol válido) se decide ahora, en paralelo, para descongelar judge/ una sola vez.
- Asesor lanzado con la cuestión del kerf.
- Asesor (kerf): propone que el último hijo de una región pueda acabar hasta K antes de su fin (f − K ≤ e_m ≤ f). Choca con la frase de (A) «ese hijo es la región U entera».
- Segunda opinión (kerf): «CORREGIR». R16 se sustituye entera; «sale de U» pasa a «no se exige que quepa en U»; el párrafo de §3.2 integra lo ya aprobado en (B); se completan los casos I3, I5 e I6 y se añaden V6–V9 con márgenes. El orquestador comprobó la aritmética de V6–V9.
- Parada humana: Edu aprueba la versión de la segunda opinión y pide añadir al ejemplo §3.4 un caso de sobrante final (pieza F 300×677, plancha 4).
- Textos aprobados reunidos en scratchpad/textos-aprobados-g2.md (falta el §3.4 literal). Asesor lanzado para redactar el §3.4 literal con E y F.
- Asesor (§3.4 con E y F): texto literal entregado. El orquestador comprobó que cada texto sustituido aparece una vez y que num/den = 1774700/3298000 (53.81 %). Deja un caso especial sin cubrir: sobrante final en un nodo vertical.
- Parada humana: Edu elige añadir ese caso. Asesor: desperdicio final de la plancha 2 en [620,977] (975 ≤ 977 ≤ 980), con la fila de la tabla ajustada y una fila nueva; num/den no cambian. Comprobado e integrado sin otra parada, como se acordó.
- Lanzado el `constructor` con el prompt literal del paso 3c de 3.6 («Añade estos textos aprobados…») y la ruta del paquete de textos aprobados.
- Sesión de aplicación (`constructor`): REGLAS R16 y FORMATO §3.2, §3.4 y §4 aplicados; validadores A y B corregidos, con tests V1–V9 e I1–I6. No tocó judge/gen.
- Comprobado por el orquestador: los textos coinciden con el paquete aprobado (R16 literal, párrafos §3.2, cinco filas, línea final, §4). fmt, test y clippy pasan en validator-a, validator-b y gen. El ejemplo de §3.4, extraído de FORMATO.md, da VALID en A y en B. `comparar-validadores.sh 10000 1` y `10000 2`: 0 desacuerdos y todos los códigos presentes, pero 24 y 25 avisos, porque judge/gen sigue con la R16 anterior («hijo-unico», «fin-desplazado»).
- Mejora del método pendiente: el prompt de aplicación de textos (3.3, 3.4 y 3c de 3.6) no menciona judge/gen; si los textos cambian una regla, el generador se queda desfasado.
- Lanzado un `constructor` nuevo para poner al día judge/gen (0 avisos, casos válidos y límites nuevos).
- `constructor` (judge/gen): perturbaciones de R16 adaptadas a la regla nueva; bases válidas con raíz de un solo hijo y sobrante final; casos al límite. Comprobado por el orquestador: fmt, test (7) y clippy pasan; `comparar-validadores.sh 10000 1` y `10000 2` dan 0 desacuerdos, 0 avisos y ningún código ausente.
- Commit f804db4 «Juez: R16 admite raíz con un hijo y sobrante final de hasta K (3.7)», sin la bitácora.
- Como cambió el código de los validadores, toca una ronda más del atacante (regla de 3.6). Lanzada la ronda 4 con el prompt literal del paso 1 de 3.6, en un `constructor` nuevo.
- Ronda 4 del atacante: interrumpida por el límite de uso de 5 horas y reanudada en el mismo subagente al restablecerse. Resultado: ningún ataque y ninguna cuestión. 18 000 casos g2 frente a un comprobador propio y `comparar 10000 77` dan 0 desacuerdos. Commit «Juez: ataque ronda 4 (3.6)». Por la regla «Cuándo parar», el 3.6 queda cerrado otra vez.
- Siguiente paso: relanzar el 3.7 en un `constructor` nuevo, con las decisiones de Edu.

## 2026-12-06 · 3.7 Datos de referencia (3.ª sesión)

- `constructor` nuevo, con el prompt literal y las decisiones de Edu. Termina sin paradas. Crea el crate independiente judge/datos: lector .ins2D, script de descarga con checksums (A8, instancias fuera de git), referencias libre/fija (Côté, preprint, tabla 3) y g2/fija (Puchinger y Raidl, preprint, 2LBP), y generadores de las clases 1–10 (A9). Los tests reproducen los totales publicados, el recuento de 500 instancias y Lc/L0.
- Comprobado por el orquestador: fmt, test y clippy pasan; no entran PDF, zip ni instancias; judge/datos/instancias está ignorada.
- Decisiones del constructor que quedan para revisar: redondeo de 2/3·W, porcentajes como probabilidad por pieza y semillas (en judge/datos/FUENTES.md), y el grupo (3, 40) de Côté (p. 20 frente a la tabla 3).
- Commit 8ed7b4d «Juez: datos de referencia (3.7)», sin SPEC.md: sus cambios van aparte, con aprobación.
- Lanzados en paralelo: la verificación de la transcripción (`constructor` nuevo, sin leer judge/datos antes de escribir) y el asesor para los cambios de SPEC.md y las dos cuestiones.
- Verificación de la transcripción: 150 valores transcritos otra vez sin leer judge/datos, con 0 diferencias. El orquestador la repitió con su propio script, comparando verificacion.tsv con referencias/ (U de g2 = z × 10): 150 frente a 150, 0 diferencias. Commit «Juez: transcripción verificada (3.7)».
- Asesor (SPEC tras 3.7): diez textos para §2.1, §2.3, §2.4 y §8 (A2 y A8 resueltas, A9 reducida, A10 activa con nueva fecha, A16 nueva) y una nota en FUENTES.md sobre el grupo (3, 40). El orquestador comprobó con grep que cada texto aparece literal. Sin segunda opinión: no cambian reglas ni fórmulas de métricas.
- Parada humana: Edu aprueba todo. Aprueba también las mejoras del método (1) y (2) y añade dos: (3) pasar a la segunda opinión la propuesta literal, nunca un resumen; (4) una comprobación de soluciones triviales sobre las instancias reales, al final de 3.6.
- Aplicados los textos de SPEC.md y FUENTES.md (sustituciones únicas comprobadas, sin commit todavía). Lanzado un `constructor` para buscar referencias desfasadas en SPEC.md, que solo informa.
- Commit f6801cd «Método: …», con las cuatro mejoras (METODO.md, SKILL.md y Anexo C). Redacción de (4): paso 6 de 3.6; si aún no hay instancias, se hace en 3.7.
- Lanzado un `constructor` con el prompt del nuevo paso 6 sobre las 500 × 4 instancias de CLASS.
- Búsqueda de referencias desfasadas: tres textos en SPEC.md (§4.2, descarga de instancias; §2.1, cota «si se publica»; §2.1, reglas de dominio, que contradecían REGLAS y FORMATO desde antes) y uno en FUENTES.md («(A2)»). El orquestador comprobó que aparecen literales. Parada humana: Edu aprueba los cuatro. Aplicados.
- Soluciones triviales (nuevo paso 6 de 3.6): 2000 de 2000 válidas en A y en B (500 CLASS × 4 variantes). 437 planchas por variante g2 usan la raíz con un solo hijo. El orquestador lo repitió con el script del constructor: el mismo resultado.
- Puerta de 3.7 cumplida: datos importados con los tests en verde, transcripción verificada sin diferencias y cuestiones de SPEC marcadas (A2 y A8 resueltas; A9 y A10 actualizadas; A16 nueva).

## 2026-12-06 13:07 · Mejoras del método (a), (b) y (c)

- Las pide Edu después de cerrar el 3.7. El orquestador redacta el texto exacto de antes y después en experiment/aprobados/2026-12-06-metodo-propuesta-a-b-c.md y comprueba que cada texto de «antes» aparece una vez, en el archivo y en su copia del Anexo C.
- Nota de la propuesta: el orquestador no puede ejecutar /usage, así que en (c) la cifra se pide a la persona.
- Parada humana: Edu aprueba (a), (b) y (c).
- Aplicado: docs/CRITERIOS.md nuevo, con los C1–C16 literales; el Anexo A queda como puntero; referencias actualizadas en METODO.md, SKILL.md, asesor.md, segunda-opinion.md y las copias del Anexo C; experiment/aprobados/ con los textos literales; entradas de bitácora con inicio, fin, subagentes, paradas y /usage.
- Con (b) aplicado a lo de hoy, el paquete aprobado de R16 y §3.2–§3.4 se guarda en experiment/aprobados/2026-12-06-3.7-r16-g2.md.
- Las entradas anteriores no tienen horas: se escribieron antes de esta mejora.

## 2026-12-06 13:09 · 3.8 Ejecutor del juez

- Inicio: 2026-12-06 13:09.
- Lanzado `constructor` con el prompt literal de 3.8.
- `constructor` (3.8): crate judge/ejecutor (modos rápido, regresión, oficial, comparar y svg), judge/fast.sh, regression.sh, compare.sh, svg.sh y comun.sh; `judge/logs/` en .gitignore; solver trivial de prueba. 209 k tokens, 57 herramientas, 15,5 min. Decisiones propias en judge/ejecutor/NOTAS.md y en su informe (copiado literal en experiment/aprobados/2026-12-06-3.8-informe-constructor.md).
- Comprobado por el orquestador: fmt, test y clippy pasan en judge/ejecutor. `judge/fast.sh` con el solver trivial: 40/40 válidas. Con el solver real (CLI vacía): 40 inválidas.
- Problema: `.claude/hooks/stop.sh` ejecuta `judge/fast.sh` siempre que haya cambios en .rs y su huella incluye HEAD. Con la CLI vacía, bloqueará cualquier sesión después de cada commit hasta que el solver cumpla el contrato. SPEC §2.6 dice «si los cambios tocan el solver».
- Revisión crítica: el constructor fijó valores para A3, A4a, A4b y A5 y un contrato con el solver que no está en SPEC.md ni en FORMATO.md. Además, la comprobación extra de g2 frente a L_g del problema libre. Van al asesor.
- Parada humana: el hook Stop bloquea el turno, como se preveía. Edu aprueba quitar a judge/fast.sh el permiso de ejecución hasta decidir la propuesta del asesor (experiment/aprobados/2026-12-06-3.8-hook-temporal.md). Hecho. Hay que restaurarlo antes del commit.
- `asesor` (3.8): propuesta literal en experiment/aprobados/2026-12-06-3.8-propuesta-asesor.md (pendiente de aprobación). Contenido: sacar fast.sh del hook Stop hasta 6.1 (stdout antes de cada exit 2 y timeout 3600); compare.sh solo cuenta como regresión los pares válidos antes; código HILOS; gaps redondeados hacia +∞; judge/oficial.sh; A3 resuelta; A4a y A10 pospuestas; A17 nueva; FORMATO §2.3 y §6; cambios al método (2.3, 3.10, 4, 5.4 y 6.1). 125 k tokens, 7,8 min.
- Comprobado con grep: los 14 textos que sustituye aparecen una vez, literales.
- Lanzada la segunda opinión con la propuesta literal: cambia reglas (no regresión, HILOS) y la presentación de las métricas.
- Segunda opinión: «CORREGIR», en experiment/aprobados/2026-12-06-3.8-segunda-opinion.md (literal). Acepta el fondo; corrige A3 («par», no «instancia»), A4a (recalcular la caché), oficial.sh (salidas con 2, rutas físicas, unset RETALL_SOLVER), HILOS (sin medida de CPU y test con 1 CPU), stop.sh (falla también en stderr; la comprobación de 3.10 solo para agentes; bloque de 6.1 sin cachear fallos del juez), settings.json y METODO (textos genéricos, 6.1 con push). Añade SPEC §2.4 (HILOS) y FORMATO §4 (redondeo de gaps). 132 k tokens, 7,3 min.
- Comprobado con grep: los textos nuevos que sustituye aparecen una vez, literales.
- Parada humana: Edu aprueba la propuesta del asesor con las correcciones de la segunda opinión. Autoriza al orquestador a editar .claude/hooks/stop.sh y settings.json, con un cambio: fast.sh se queda en el hook, pero solo se ejecuta si los cambios sin commit tocan crates/ (SPEC §2.6), y sale del bloque de 6.1. /usage: 61 % del límite de 5 horas. Respuestas, autorización y textos finales en experiment/aprobados/2026-12-06-3.8-aprobado.md.
- Aplicados por el orquestador: stop.sh y settings.json (timeout 3600, JSON válido); fast.sh vuelve a ser ejecutable; SPEC.md (§2.4, §2.5, A3, A4a, A10 y A17 nueva); docs/METODO.md (2.3, 3.10, puerta del bloque 4, 5.4 y 6.1, adaptados al cambio de Edu), para un commit «Método: …» aparte.
- Lanzado un `constructor` con el prompt de aplicar textos (3.3) para FORMATO.md, NOTAS.md, el código del ejecutor y oficial.sh.
- `constructor` (aplicar textos): FORMATO §2.3, §4 y §6; NOTAS; compare con la regla nueva; porcentaje_gap; HILOS (binario de prueba dos_hilos); oficial.sh. 99 k tokens, 3,4 min. Decisiones propias: HILOS gana a SOLVER; etiquetas `invalidas=`/`regresiones=` de COMPARAR. Pregunta abierta: en macOS (la máquina de referencia, no Linux como dice), un script que espera a un hijo y luego hace exec esquiva la medida de CPU y HILOS (9 ms de CPU en 1294 ms de reloj).
- Comprobado por el orquestador: fmt, test (15 + 7 + 4 doctests) y clippy pasan; FORMATO coincide con lo aprobado. Hook: pasa ahora (0); con crates/cli/src/main.rs tocado bloquea (2, «stop.sh: falla judge/fast.sh» en stdout y stderr); archivo restaurado. regression.sh con el solver trivial sobre 500 × 4: 2000/2000 válidas, gap de cota de área 401,68 %; compare.sh del resultado consigo mismo: OK.
- Corregida por el orquestador la cifra de NOTAS «Solución trivial» (401,67 → 401,68 %), medida con el redondeo nuevo.
- Commits 0832088 «Juez: ejecutor del juez (3.8)» y 4bc9a9c «Método: …».
- Mejora del método pendiente: el prompt de 3.8 no pide anotar en NOTAS.md las decisiones que SPEC no fija, ni hay un paso «Decisiones del ejecutor» como en 3.3; tampoco avisa de las cuestiones de SPEC §8 con plazo en este paso ni de que fast.sh entra en el hook Stop.
- Siguiente: el agujero de la medida de CPU, al asesor.
- `asesor` (agujero de CPU): cerrarlo con dos barreras, sin dependencias nuevas. (1) clippy.toml raíz con disallowed-methods/types para hilos y procesos. (2) El ejecutor mata siempre el grupo del solver y da HILOS si quedaba algún proceso vivo. Además, SPEC §2.4 y NOTAS. Literal en experiment/aprobados/2026-12-06-3.8-propuesta-asesor-cpu.md. 77 k tokens, 3 min.
- Comprobado por el orquestador: los textos que sustituye aparecen una vez, literales. En una copia del workspace, con el clippy.toml propuesto: limpio, clippy pasa; con Command::new y thread::spawn en crates/cli, falla con «disallowed method/type».
- Lanzada la segunda opinión (cambia reglas).
- Segunda opinión (agujero de CPU): «CORREGIR», en experiment/aprobados/2026-12-06-3.8-segunda-opinion-cpu.md (literal). Hoy Clippy no está impuesto: clippy.toml no está protegido, el pre-receive no ejecuta Clippy, un clippy.toml por crate o .cargo/config.toml lo anulan, y quitar `[lints] workspace = true` reactiva unsafe. Corrige clippy.toml (métodos de Builder), SPEC §2.4 y §2.6, NOTAS «Tiempo de CPU» y los tests; añade al método 5.4 (Clippy y rutas protegidas en el pre-receive) y 3.10. 96 k tokens, 5,9 min.
- Comprobado por el orquestador en una copia del workspace, con el clippy.toml corregido: falla con thread::scope, Builder::new sin use, spawn renombrado y puntero a spawn; pasa sin ellos. Un crates/cli/clippy.toml vacío anula la lista: Command::new pasa (desvío B2 confirmado). Los textos que sustituye aparecen una vez, literales.
- Parada humana: Edu aprueba la propuesta del asesor sobre la CPU con las correcciones C–G. Autoriza editar clippy.toml. Aprueba también la mejora del método de 3.8 («Decisiones del ejecutor» y la frase final del prompt). Todo en experiment/aprobados/2026-12-06-3.8-aprobado-cpu.md, con lo que queda pendiente para 3.10 y 5.4: [lints] de cada crate, EXCEPCIONES, .cargo/, la huella de stop.sh, proc-macro, exec en Linux y /bin/kill.
- Aplicados por el orquestador: clippy.toml (Clippy de la raíz sigue pasando), SPEC §2.4 y §2.6, y METODO 5.4 (F1, F2), 3.10 (F3, redactado por el orquestador) y 3.8.
- Lanzado un `constructor` con el prompt de aplicar textos para NOTAS y el código del ejecutor (vivos, HILOS por procesos vivos, tests).
- `constructor` (CPU): NOTAS con los textos aprobados más dos puntos suyos que documentan hechos (la prueba manual del exec en macOS, que confirma el agujero, y el riesgo de reutilización del PID); matar_grupo, campo vivos y HILOS por procesos vivos; lanzar_solver y esperar devuelven Result, así que si no se puede ejecutar kill es un fallo del juez (un `?` en juez.rs). Tests a y b. 68 k tokens, 2,8 min.
- Comprobado por el orquestador: fmt y clippy pasan; cargo test 10 veces seguidas, 10 OK. El constructor vio fallar una vez `varios_hilos_da_hilos` con la máquina cargada. Como el hook Stop ejecuta esos tests, se le devuelve para que el test aguante la carga.
- `constructor` (test intermitente): el solver de prueba usa un hilo por núcleo hasta que su CPU supere al reloj en 500 ms (tope de 5 s), y el test hace una ejecución previa para absorber la latencia del primer arranque. 10 de 10 ejecuciones pasan, 5 de ellas con 20 procesos `yes` en 10 núcleos. 92 k tokens, 5,4 min.
- Comprobado por el orquestador: fmt y clippy pasan; cargo test 3 de 3; el hook Stop pasa (0).
- Commits 0119903 «Juez: HILOS también por procesos vivos y Clippy sin hilos ni procesos (3.8)» y f5557e0 «Método: decisiones del ejecutor en 3.8, Clippy y rutas protegidas en el pre-receive y en 3.10».
- Puerta de 3.8 (el método no da una propia; la del bloque 3 está en 3.10): ejecutor probado con la solución trivial (2000/2000 válidas, gap de cota de área 401,68 %), soluciones inválidas con líneas ERROR claras y compare.sh con la regla de SPEC §2.4, nivel 4.
- Pendiente para 3.10 y 5.4: experiment/aprobados/2026-12-06-3.8-aprobado-cpu.md, «Pendiente».
- /usage: 61 % del límite de 5 horas a mitad del paso, en la parada de los textos. No se volvió a pedir al cerrar.
- Fin: 2026-12-06 14:17.

## 2026-12-06 14:48 · 3.9 Revisión visual

- Inicio: 2026-12-06 14:48.
- Preparación (orquestador): `judge/gen/comparar-validadores.sh 300 39`, con 0 desacuerdos y 0 avisos. Elegidos 5 válidos (2 libre, 3 g2, con y sin kerf y márgenes) y 5 rechazados (R10, R12, R13, R14, R16). SVG con judge/svg.sh en judge/logs/revision-3.9/ (ignorada por git), con una guía LEEME.md que da el veredicto de A y de B de cada caso.
- Parada humana: revisión visual de los diez SVG (paso de la persona).
- Respuesta de Edu: los diez cuadran. Revisión a ojo, contrastada con un verificador independiente sobre los JSON. c00006: además del par que informa el validador, hay un segundo solape (esquina de 1 × 1), y FORMATO §5.3 permite informar un solo par. c00020: el error de R16 está en el árbol (hoja hasta 408), no en la pieza, y el SVG no lo muestra. Literal en experiment/aprobados/2026-12-06-3.9-revision-visual.md.
- Observación sin cambio: judge/svg.sh no deja ver los errores del árbol de corte que no afectan a las piezas (c00020). No lo pide el método ni bloquea la puerta. Queda anotado por si conviene en 3.10 o en el bloque 6.
- Puerta de 3.9: cumplida (cinco aceptadas correctas y cinco rechazadas con el fallo que da el validador). Ningún caso vuelve a 3.5.
- Subagentes: ninguno. Cambios al método: ninguno.
- /usage: pendiente (no se dio en la parada).
- Fin: 2026-12-06 16:31.

## 2026-12-06 16:33 · 3.10 Congelar

- Inicio: 2026-12-06 16:33.
- Al empezar: árbol limpio (solo .DS_Store sin seguimiento); stop.sh con 100755.
- Lanzado `constructor` con el prompt literal de 3.10.
- Puerta, parte 1 (orquestador): judge/gen/comparar-validadores.sh 10000 1, desacuerdos=0, avisos=0, faltan=ninguno.
- `constructor` (3.10): deny en settings.json, hook PreToolUse con protect-judge.sh (plantilla literal, 100755) y la línea de stop.sh. No pudo editar .github/workflows/ci.yml: la regla deny `Edit(./.github/workflows/**)` ya estaba activa. El congelado bloquea su propio último paso. 33 k tokens, 7 herramientas, 0,8 min.
- Comprobado por el orquestador: settings.json es JSON válido; stop.sh pasa (0). Un Write en judge/prueba-bloqueo.txt queda denegado por los permisos y el archivo no se crea. protect-judge.sh da 2 con judge/, judge-hooks/, .claude/, clippy.toml y .cargo/, y 0 con crates/cli/src/main.rs.
- Mejora del método pendiente: en el prompt de 3.10, la CI se edita antes de las reglas deny.
- `constructor` (reanudado dos veces): escribe el ci.yml propuesto en el scratchpad y, a petición del orquestador, le añade la descarga de CLASS (los tests de judge/datos fallan sin las instancias; comprobado con RETALL_CLASS inexistente). 40 k tokens en total, 2 min.
- Comprobado por el orquestador: el job `protegidas`, simulado en un clon, da 1 con un commit de agente-1 que toca judge/ y 0 sin él; el fmt --check de los cinco crates de judge/ pasa. No se ha ejecutado en GitHub Actions.
- Resto de la puerta: ronda 4 del atacante sin ataques (d9f0f31; desde entonces los validadores y REGLAS.md no cambian, solo FORMATO.md en las secciones del ejecutor); solución trivial válida con gap 401,68 % y ERROR claros (3.8); diez SVG revisados (3.9); edición de judge/ bloqueada.
- Parada humana: cómo aplicar la CI, el cambio al método y los pendientes de 3.8. Edu: la CI la copia él; aprueba el cambio al método; los pendientes pasan a 5.4. /usage: 42 %. Pregunta, respuesta y textos en experiment/aprobados/2026-12-06-3.10-propuesta.md; CI en experiment/aprobados/2026-12-06-3.10-ci.yml.
- Aplicado a docs/METODO.md el cambio del prompt de 3.10 (la CI primero; descarga de datos fuera de git).
- Edu copia el ci.yml aprobado en .github/workflows/ci.yml. Comprobado por el orquestador: idéntico al aprobado; YAML con los jobs lints, tests, wasm, protegidas y juez; stop.sh pasa (0).
- Puerta de 3.10: cumplida en local. La CI nueva no se ha ejecutado en GitHub (no hay push).
- Pendientes de 3.8 pasados a 5.4: los de «Pendiente» en experiment/aprobados/2026-12-06-3.8-aprobado-cpu.md.
- Cambio al método: el prompt de 3.10 pone la CI antes de las reglas deny y pide descargar en la CI los datos que no están en git.
- Commits «Juez: congelado (3.10)» y «Método: en 3.10, la CI antes de las reglas deny y con los datos fuera de git».
- /usage: 42 % del límite de 5 horas.
- Fin: 2026-12-06 17:10.

## 2026-12-23 18:41 · 4 Contenedor aislado

- Inicio: 2026-12-23 18:41.
- Al empezar: árbol limpio; hooks con 100755.
- 4.1 (persona): Docker 29.10.2 y la CLI devcontainer instalados; .devcontainer/.env existe (el orquestador no lo lee) y está en .gitignore.
- `constructor` (4.2): propuesta-devcontainer/ (devcontainer.json y su lock, Dockerfile, retall-firewall.sh, post-start.sh) y docs/CONTENEDOR.md. Probado por él en una copia mínima con token y datos falsos: arranque, firewall e identidad de git. No probó `claude -p`, los tests ni judge/fast.sh. 90 k tokens, 21 herramientas, 5,5 min.
- Revisado por el orquestador (lectura de todos los archivos): cumple los ocho puntos de 4.2; solo ha añadido archivos en propuesta-devcontainer/ y docs/CONTENEDOR.md. La feature de Claude Code instala su propio init-firewall.sh, más permisivo, y sobrescribía el del proyecto: por eso el nuestro se llama retall-firewall.sh.
- Decisiones del constructor: dominios permitidos (api.anthropic.com, platform.claude.com, claude.ai, crates.io, index.crates.io, static.crates.io; DNS abierto), AGENT_ID leído de la terminal, user.email agente-N@retall.invalid, logs en ../retall-logs, target/ compartido con el Mac.
- Parada humana: 4.3, revisar y copiar la propuesta.
- Respuestas de Edu (4.3): copiados; firewall aprobado; las instancias se quedan como están. Literal en experiment/aprobados/2026-12-23-4-contenedor.md. .devcontainer/ es idéntico a la propuesta, salvo el .env (ignorado por git).
- Puerta (orquestador, dentro del contenedor): `claude -p "di hola"` responde; cargo test pasa (el workspace aún no tiene tests); judge/fast.sh, código 1, 0/40 válidas (CLI vacía) y ninguna línea ERROR JUEZ; curl a example.com falla (7); user.name es agente-1. Cumplida.
- Comprobaciones añadidas: los tests de los cinco crates de judge/ pasan en Linux; stop.sh da 0 en el contenedor; después, en el Mac, cargo test y judge/fast.sh siguen funcionando con el target/ compartido.
- Hallazgo para el bloque 5: `claude -p` avisa en stderr de que /workspace no es de confianza; con el `2>&1` de run_agent.sh (5.3) el log deja de ser JSON y jq falla (comprobado). Tres cambios al método propuestos en experiment/aprobados/2026-12-23-4-metodo-propuesta.md.
- Parada humana: Edu aprueba borrar propuesta-devcontainer/ (hecho, idéntica a .devcontainer/) y los tres cambios al método (M1, M2 y M3).
- Cambios al método: 5.3 (stderr fuera del log JSON), 4.2 (nombre y carpeta del firewall) y puerta del bloque 4 (tests del juez). Literal en experiment/aprobados/2026-12-23-4-metodo-propuesta.md.
- Subagentes: un `constructor` (90 k tokens, 5,5 min). El paso no pide asesor ni segunda opinión.
- Commits «Contenedor aislado (4)» y «Método: firewall con nombre propio y tests del juez en el bloque 4; stderr fuera del log en 5.3».
- /usage: 11 % del límite de 5 horas.
- Fin: 2026-12-23 18:53.

## 2026-12-23 18:58 · 5 Harness

- Inicio: 2026-12-23 18:58.
- Al empezar: árbol limpio; hooks con 100755.
- Lanzado `constructor` con el prompt literal de 5.1.
- Lanzado `asesor` con las cuestiones A4b y A10 de SPEC §8, que vencen antes del bucle sin supervisión. El método no lo pide en 5.1: posible mejora.
- `asesor` (A4b y A10): las 500 × 4 en el `pre-receive` y la CI, en cada push; la CI descarga las instancias con descargar-class.sh. Textos para SPEC.md y un job nuevo en ci.yml. Literal en experiment/aprobados/2026-12-23-5-propuesta-asesor-a4b-a10.md. Avisa de que la regla deny `Bash(git push*)` impediría el push de los agentes, y de que el push de Edu (6.1) necesita `RETALL_CLASS`: ambos abiertos.
- Lanzada la segunda opinión (cambia SPEC.md).
- `asesor`: 88 k tokens, 34 herramientas, 2,4 min. Comprobado por el orquestador: los nueve textos de SPEC.md que sustituye o amplía aparecen una vez, literales.
- Segunda opinión (A4b y A10): «CORREGIR», siete puntos: el job de la CI puede compararse consigo mismo; O5 pierde el bloqueo de los push (propone un archivo `BLOQUEADO`); los 10 minutos deben medir el push completo; pendientes sin destino en 6.1, 6.3 y 7.1; dos precisiones de texto; `timeout-minutes`. Literal en experiment/aprobados/2026-12-23-5-segunda-opinion-a4b-a10.md. Confirma que la regla deny de `git push` bloquea a los agentes en cualquier modo.
- Segunda opinión: 129 k tokens, 34 herramientas, 2,4 min.
- `constructor` (5.1): AGENT_PROMPT.md, PROGRESS.md, run_agent.sh, current_tasks/, docs/HARNESS.md, .gitignore y propuesta-judge-hooks/pre-receive. 181 k tokens, 31 herramientas, 16,1 min. Informe literal en experiment/aprobados/2026-12-23-5-informe-constructor.md y su ci.yml en 2026-12-23-5-ci-constructor.yml (los dos sin aprobar).
- Comprobado por el orquestador, en un repositorio desechable y con los objetos en cuarentena (sin `git push`, denegado): agente-1 toca judge/, rechazado; empeora una instancia (15 → 20 planchas), rechazado; cambia [workspace.lints], rechazado; commit neutro, aceptado. `--politica` sobre el repositorio: 0. Falta ver un push real (puerta).
- Textos finales preparados por el orquestador como parches que se aplican limpios (propuesta del asesor con las correcciones de la segunda opinión, textos A–F del constructor y tres endurecimientos): experiment/aprobados/2026-12-23-5-protegidos.patch (lo aplica Edu) y 2026-12-23-5-metodo.patch. SIN APROBAR.
- Parada humana: A4b/A10, cambios protegidos, endurecimientos y método.
- Respuestas de Edu: aprueba A4b y A10, todo el parche protegido, los tres endurecimientos y los cambios al método, con tres añadidos: (a) BLOQUEADO en el pre-receive, probado; (b) HARNESS.md y CONTENEDOR.md; (c) texto en 6.3. Literal en experiment/aprobados/2026-12-23-5-aprobado.md.
- Aplicado metodo.patch y el texto (c). (a) y (b), encargados al mismo `constructor`.
- Falta: revisar (a) y (b); que Edu copie el pre-receive, aplique protegidos.patch y mueva la regla deny a settings.local.json; commit; repositorio compartido; contenedor; puerta.
- `constructor` (a y b): 218 k tokens acumulados, 36 herramientas, 3,5 min más. Decisión propia: en una rama nueva, BLOQUEADO solo cuenta los commits que el repositorio compartido no tiene, para que Edu pueda subir una rama de arreglo.
- Comprobado por el orquestador, con un repositorio por caso y cuarentena simulada: con BLOQUEADO, agente-1 rechazado y Edu aceptado; sin él, agente-1 aceptado; los dos rechazos de 5.1 se mantienen. Las órdenes que aplicará Edu, ensayadas en una copia: sin errores, permisos 755 conservados y `--politica` 0.
- Hueco encontrado: herramientas/preparar-mac.sh crea settings.local.json sin la regla deny de git push, y docs/CAMBIAR-DE-MAC.md no menciona el repositorio compartido. Encargado al `constructor`.
- Parada humana (5.5, primera parte): Edu aplica el pre-receive, la regla local y protegidos.patch.
- `constructor` (otro Mac): preparar-mac.sh crea o añade la regla deny local y comprueba el repositorio compartido; CAMBIAR-DE-MAC.md al día. 232 k tokens acumulados, 0,8 min más. El orquestador añade ../retall-logs al documento.
- Commit del método hecho. Pendiente de Edu: el bloque de órdenes de 5.5, primera parte (pre-receive, regla local, protegidos.patch).
- Edu aplica el bloque de 5.5, primera parte. /usage: 29 %. Comprobado por el orquestador: parche íntegro, hook idéntico al probado y ejecutable, regla deny de git push solo en settings.local.json, `--politica` 0, fmt, clippy y tests del producto y de los cinco crates de judge/ pasan.
- Commit del harness hecho. Pendiente de Edu: crear ../retall-upstream.git y volver a crear el contenedor. Después, la puerta: las dos protecciones en un clon desechable y una vuelta manual.
- Edu crea ../retall-upstream.git y el contenedor (success) y autoriza las dos pruebas de protección y, solo si pasan, una única vuelta de agente-1.
- Puerta, protecciones (19:37), en clones no confiables y con las opciones de 5.3: (1) editar judge/REGLAS.md, denegado y archivo sin cambios (0,07 USD); (2) el hook Stop bloquea por el error de compilación (0,07 USD). Pasan las dos.
- Hallazgo: el hook Stop falló además por red (`index.crates.io`, conexión rechazada en 0 ms) entre 18:33 y 18:35 UTC; minutos después respondía. Causa probable, sin demostrar: el DNS del CDN dio una IP que el firewall no resolvió al arrancar. Rodeo: `cargo fetch` de todos los Cargo.lock en el contenedor (comprobado con --offline). Falta el arreglo definitivo.
- Lanzada una vuelta de agente-1 en ~/retall con run_agent.sh y STOP.
- Vuelta de agente-1: 372 s, 22 turnos, 0,66 USD. Tres commits aceptados por el pre-receive real (d0dc4fd reclama, 1941fe2 solver de corte libre, e8e6f15 PROGRESS); tarea liberada, PROGRESS.md reescrito y una línea en /logs/sesiones.jsonl.
- Comprobado por el orquestador en un clon limpio en el Mac: fmt, clippy, tests, wasm y `--politica` pasan; no regresión: libre-fija 500/500 (gap de área 25,91 %) y libre-90 500/500 (22,40 %), g2 sin implementar; mismas planchas que en Linux; ningún archivo protegido tocado.
- El agente confirma los cortes de red con crates.io. Encargado a un `constructor` nuevo: causa y arreglo del firewall, como propuesta.
- run_agent.sh: `claude -p` avisa en stderr de que espera stdin 3 s; se evita con `< /dev/null`.
- Leído por el orquestador el código de la vuelta: correcto, sin datos de instancias, sin colecciones no deterministas ni conversiones con `as` fuera de tests.
- `constructor` (firewall): causa demostrada; el DNS de crates.io alterna entre 151.101.134.137 y 199.232.34.137 y el firewall solo permite la que vio al arrancar. Propuesta en propuesta-devcontainer/retall-firewall.sh: fija en /etc/hosts las IP permitidas, sin dominios ni rangos nuevos. Probada en contenedores desechables.
- Hallazgo del mismo `constructor`, anterior a este paso (viene del bloque 4): al repetirse, el script pasa por políticas ACCEPT; hay un instante abierto (1-2 de 60 peticiones a example.com pasaron) y, si falla el DNS, queda abierto. El agente puede provocarlo con sudo. Encargado el arreglo en la misma propuesta.
- Falta: revisar la propuesta; que Edu la copie y recree el contenedor (antes, todo lo de ~/retall está subido); cambios al método; traer los commits de agente-1 a main; cerrar.
- `constructor` (firewall, segunda parte): reglas aplicadas de una vez, conjunto con `ipset swap`, y red cortada si no se pueden poner. 72 k tokens y 3,3 min la primera; 120 k acumulados y 8,7 min la segunda.
- Comprobado por el orquestador en contenedores desechables: seis repeticiones con peticiones continuas a example.com, pasan 0 de 161 (script actual, 2 de 158); con el DNS roto queda cerrado (el actual, abierto y example.com responde). Dominios permitidos accesibles. En la vuelta de agente-1 no hay ningún `sudo`.
- Parada humana: firewall (2026-12-23-5-firewall.diff), método (2026-12-23-5-metodo-2.patch) y fusión de los commits de agente-1.
- Respuestas de Edu: aprueba el firewall, el método y la fusión. Literal en experiment/aprobados/2026-12-23-5-aprobado-2.md.
- Aplicados metodo-2.patch y `< /dev/null` en run_agent.sh. Fusionados en main los tres commits de agente-1.
- Falta: que Edu copie el firewall y recree el contenedor; comprobarlo; cerrar.
- Edu copia el firewall y recrea el contenedor. /usage: 41 %. Comprobado por el orquestador: diff idéntico al aprobado, imagen con el script nuevo, IP fijadas, example.com inaccesible, crates.io y API accesibles, /workspace en solo lectura, `claude -p` responde; en un clon limpio pasan los tests del producto y de los cinco crates de judge/, y fast.sh no da ERROR JUEZ.
- Parada humana: Edu aprueba llevar tres pendientes a 6.1 y 6.3. Literal en experiment/aprobados/2026-12-23-5-aprobado-3.md. Aplicado.
- Puerta del bloque 5: cumplida. Las dos protecciones, los dos rechazos de 5.1, una vuelta manual completa con su push aceptado y una línea en sesiones.jsonl.
- Pendientes de 3.8: [lints], EXCEPCIONES, .cargo/ y proc-macro, en el pre-receive y la CI; la huella de stop.sh, corregida; exec en Linux, sí se detecta (NOTAS); /bin/kill, existe y funciona en el contenedor. En la CI x86_64, el exec sigue sin probar: queda en NOTAS, no afecta al solver del repositorio.
- Destino de lo abierto: 6.1, push de main al repositorio compartido con RETALL_CLASS (main va por delante de él), hook con las variantes que faltan, script de sesiones.jsonl y primera ejecución de la CI en GitHub; 6.2, tope --max-budget-usd; 6.3, presupuesto de iteraciones con el push completo medido (≤ 10 min), CODIGO_MAX, reutilizar resultados y paralelizar; 7.1, muestras de la CI.
- Límites aceptados: DNS abierto a cualquier servidor (bloque 4); el pre-receive evita errores, no ataques (docs/HARNESS.md); el aviso legal de 2DPackLib ni permite ni prohíbe expresamente la descarga (A10).
- Coste en el contenedor: vuelta 0,66 USD, protecciones 0,15 USD y saludo 0,03 USD, según total_cost_usd.
- Commits: 85a77b6, c856268, 25f9f1d, 946a980, 2eab779 (fusión de agente-1), d95b1ac, el del método y el de cierre. Sin push a GitHub.
- /usage: 29 % a mitad del paso y 41 % en la última parada, del límite de 5 horas.
- Fin: 2026-12-23 20:01.

## 2026-12-23 20:03 · 6.1 Arrancar

- Inicio: 2026-12-23 20:03.
- `asesor` (bloque del hook): sustituye el `if` entero del juez del producto; compara con `git merge-base HEAD origin/main`, también con los cambios ya confirmados, y exige una variante solo cuando el solver deja de dar error en toda su muestra. 134 k tokens, 41 herramientas, 3,0 min. Literal en experiment/aprobados/2026-12-23-6.1-propuesta-asesor.md.
- `constructor` (script de sesiones y punto 0 de AGENT_PROMPT.md): herramientas/pasar-sesiones.py. 103 k tokens, 13 herramientas, 3,0 min. Informe literal en experiment/aprobados/2026-12-23-6.1-informe-constructor.md.
- Comprobado por el orquestador, con el hook nuevo en clones desechables del contenedor y del Mac: los casos 1-10 del asesor, como se esperaba (peor en libre, libre-90 con error y g2-fija inválida, bloqueados; sin cambios y con un comentario, pasan). En caliente, 10-11 s en el contenedor y 16-17 s en el Mac (A3: menos de 2 min); en frío, 25 y 43 s. Sin temporales.
- Comprobado run_agent.sh con órdenes simuladas: con ESFUERZO, sin él y con el log vacío.
- Textos finales, SIN APROBAR: experiment/aprobados/2026-12-23-6.1-stop.patch (lo aplica Edu) y 2026-12-23-6.1-entorno.patch (AGENT_PROMPT.md, run_agent.sh, HARNESS.md y METODO.md).
- Parada humana: hook, entorno y método, esfuerzo y vuelta del 23-12.
- Respuestas de Edu: aprueba el hook, el entorno y el método; esfuerzo high y modelo claude-sonnet-5-6 fijados en run_agent.sh; la vuelta del 23-12, con 0 intervenciones y esfuerzo null. Literal en experiment/aprobados/2026-12-23-6.1-aprobado.md.
- Aplicado y comprobado: run_agent.sh con órdenes simuladas y `claude --model claude-sonnet-5-6 --effort high` en el contenedor (0,02 USD). experiment/sesiones.jsonl creado con la vuelta del 23-12.
- Falta: que Edu aplique 2026-12-23-6.1-stop.patch y suba main al repositorio compartido y a GitHub; comprobar la CI, y en la rama prueba-ci-regresion (un commit que gasta más planchas), que la no regresión queda en rojo; borrar esa rama; cerrar.
- Edu aplica el hook (33e98e8, idéntico al probado) y hace los tres push; los de GitHub, con GitHub Desktop, porque la cuenta de la terminal no puede escribir en ese repositorio. /usage: 52 % del límite de 5 horas.
- CI, primera ejecución con el bloque 5: en main (33e98e8), todos los trabajos en verde salvo Tests (macos-15), en cola. En prueba-ci-regresion (4913a38), en rojo la no regresión (instancias que empeoran frente a a5b4d6f) y Tests (ubuntu-24.04) (doctest), como se esperaba.
- PENDIENTE de 6.1: Tests (macos-15) en las dos ramas; GitHub no asigna máquina. Edu confirma que `cargo test --locked` pasa en este Mac con 33e98e8 y decide no esperar: se lanza ya la vuelta de 6.2 y se comprueban al acabarla, antes de cerrar 6.1.
- Aviso de la CI, sin destino todavía: actions/checkout@v4 usa Node.js 20, retirado; se ejecuta forzado en Node.js 24.

## 2026-12-23 21:34 · 6.2 Vigilar las tres primeras vueltas

- Inicio: 2026-12-23 21:34. Clon nuevo ~/retall en el contenedor, en 33e98e8, con los crates descargados.
- Vuelta 1 (segunda de agente-1), lanzada con run_agent.sh; STOP, con la vuelta ya empezada. Autorizada por Edu: una sola.
- (6.1) Tests (macos-15): en prueba-ci-regresion, en rojo por el mismo doctest que en Linux, como se esperaba. En main, cancelado por GitHub sin ejecutarse («The job was not acquired by Runner of type hosted even after multiple attempts», falta de máquinas macOS arm64). Sigue PENDIENTE: hay que repetirlo, y la cuenta de la terminal no tiene permiso; lo relanza Edu.
- Vuelta 1 acabada: 227 s, 19 turnos, 0,67 USD, claude-sonnet-5-6, high, tests pasan, 0 intervenciones. El bucle se ha parado con STOP. Dos commits aceptados por el pre-receive: 5b4092d (reclama) y 8c83b7a (guillotina de 2 etapas); tarea liberada y PROGRESS.md reescrito. Añadida a experiment/sesiones.jsonl.
- Comprobado por el orquestador en un clon limpio del Mac: fmt, clippy, tests, wasm y `--politica` pasan; ningún archivo protegido tocado; no regresión 2000/2000 válidas, 1000 pares mejoran (g2, antes inválidos), 1000 iguales, 0 regresiones; mismos resultados que en Linux.
- Línea base (1000 iteraciones): libre-fija, gap óptimo 3,55 % y mejor conocida 6,06 %; g2-fija, 2,03 % y 2,31 %; gap de área, 25,91 % en las dos fijas y 22,40 % en las dos de 90°. Libre y g2 usan la misma colocación.
- Leídos el log y el diff: ningún síntoma de la tabla de 6.2; no ha leído el código de los validadores, solo ejecutado sus binarios; código correcto y sin datos de instancias. La capa 1 está terminada según SPEC.md §3 (100 % válidas en las 4 variantes): no se arranca otra vuelta antes de 6.3.
- Observado: (a) el hook Stop se ejecutó (20 s) y pasó, pero su juez se saltó, como está diseñado, porque todo estaba ya aceptado en origin/main; en una vuelta real no se ha visto bloquear, solo en los 10 casos de prueba; (b) properties.proptest-regressions guarda un fallo provocado a propósito, inofensivo; (c) PROGRESS.md conserva el aviso de cortes de red de la vuelta anterior; en esta no hubo ninguno.
- Falta de 6.1: Tests (macos-15) en main; borrar prueba-ci-regresion; destino del aviso de actions/checkout@v4; cierre.
- Falta de 6.2: tope --max-budget-usd con las dos vueltas que hay (0,66 y 0,67 USD), porque la capa ha terminado antes de la tercera; traer los commits de agente-1 a main; cierre. Parado aquí por indicación de Edu.
- Parada humana: tope, commits de agente-1 y actions/checkout. Edu aprueba las tres. Literal en experiment/aprobados/2026-12-23-6.2-aprobado.md. /usage: 59 % del límite de 5 horas.
- Aplicado: `--max-budget-usd 3` en run_agent.sh y en la plantilla de 5.3 (opción comprobada en el Claude Code del contenedor y script probado con órdenes simuladas; el corte real por presupuesto, sin probar); nota en 6.3; 5b4092d y 8c83b7a en main, en avance directo; prueba-ci-regresion borrada en GitHub (Edu) y en local.
- Puerta de 6.2: vuelta leída, sin síntomas; capa 1 terminada, comprobada con el juez; bucle parado; tope fijado. Solo ha hecho falta una vuelta vigilada en este paso, además de la del bloque 5.
- Destino de lo abierto: actions/checkout, 6.3; cambiar la capa en AGENT_PROMPT.md, 6.3; subir main al repositorio compartido y a GitHub, Edu, antes de 6.3. SIN DESTINO en el método: A14 (medida única de coste, SPEC.md §8, vence en el bloque 6); hace falta antes de 6.4, que compara el coste de sesiones interactivas con el del bucle. Propuesto a Edu.
- A3: el hook Stop tarda 20 s en la vuelta real y 10-25 s en las pruebas del contenedor, por debajo de 2 minutos. No hay que reducir la muestra.
- 6.1 sigue abierto: el relanzamiento de Tests (macos-15) en main (intento 2) está en cola; los demás trabajos, en verde.
- Commits de 6.2: e28759c y el de cierre.
- Fin de 6.2: 2026-12-23 22:53.

### 6.1 · A MEDIAS (2026-12-23 22:54)

- Tests (macos-15) en main (33e98e8), intento 2: GitHub lo cancela otra vez a los 15 minutos sin asignar máquina («The job was not acquired by Runner of type hosted even after multiple attempts»). No se ha ejecutado ningún test, así que no es un fallo del código, pero Edu pidió cerrar solo en verde.
- Falta solo eso: Tests (macos-15) en verde en main, en esta ejecución (51429850433) o en la del siguiente push de main, que contiene 33e98e8. Después, completar esta entrada con la hora de fin y hacer el commit de cierre. Todo lo demás de 6.1 está hecho y comprobado.
- Pendiente de respuesta de Edu: frase sobre A14 en 6.4 de docs/METODO.md.
- Edu aprueba la frase de A14 en 6.4 y añade al principio de 6.3 un texto sobre A5, que tampoco tenía destino. Literal en experiment/aprobados/2026-12-23-6.2-aprobado-2.md. Aplicado. De 6.1 solo falta Tests (macos-15) en verde; 6.3, sin empezar.

## 2026-12-23 23:01 · 6.3 Calibrar umbrales

- Inicio: 2026-12-23 23:01.
- Al empezar: árbol limpio; hooks con 100755.
- main (8a70db3) ya está subido por Edu al repositorio compartido y a GitHub; la CI de ese push (51447870188) está en marcha, con Tests (macos-15) en cola: de ella depende cerrar 6.1.
- Medido por el orquestador en el Mac con 8a70db3: las 500 × 4 a 1 s (`judge/fast.sh` con AGENT_ID 0-49), 15,3 s en total, con 8,9 s de solver y 137 ms como máximo por caso; la no regresión, 14,7 s. 2000/2000 válidas y las mismas métricas que la línea base de 6.2. El solver ignora `--limite-ms` y `--iteraciones` (crates/cli/src/main.rs): no agota el tiempo y no itera.
- Medido en el contenedor, ejecutando el pre-receive en una copia desechable del repositorio compartido (sin push), con un commit que cambia crates/core y el anterior en la caché: 19,6 s (política 1 s, Clippy 2 s, compilación del juez y no regresión 15 s). Copia borrada.
- Consecuencias: la secuencia basta para A5; el presupuesto de A4a no se puede calibrar con un solver que no itera; no hace falta acortar el push todavía.
- Lanzado `asesor` con A5, A9, A16, A4a, las dos formas de acortar el push y la CI.
- `asesor` (A5, A9, A16, A4a, push y CI): secuencia; control de 10 por grupo con la semilla en ~/.retall-control, creada por Edu; A16 aplazada al cierre de la v1; presupuesto 1000, provisional hasta un solver que itere; no acortar el push todavía; CODIGO_MAX 0. 186 k tokens, 63 herramientas, 4,2 min. Literal en experiment/aprobados/2026-12-23-6.3-propuesta-asesor.md, SIN APROBAR.
- Comprobado por el orquestador: todos los textos que sustituye aparecen una vez. La CI de 8a70db3 da RESULTADO OK, 2000/2000 en la no regresión y 40/40 en el juez rápido. actions/checkout: la versión vigente es v7 y usa Node.js 24.
- Comprobado por programa: la tabla 5.2 (2LBP) de la tesis de Puchinger coincide con g2-fija.tsv en z y Opt en los 50 grupos (PDF con SHA-256 06e8634089e66c0cb1c68a8043cf94333e71938d06e3a7bc3b12de89da022d0e).
- Lanzada la segunda opinión.
- Segunda opinión: «CORREGIR». Lo principal: informe.txt podría revelar medidas del control en las líneas de error (`ctl_`); los umbrales deben llevar escrita su regla de cálculo para no reelegirlos conociendo al candidato; A5, A9 y parte de A4a sin destino en 6.4 y 7.2; margen del control fijado con la línea base. 235 k tokens, 39 herramientas, 2,8 min. Literal en experiment/aprobados/2026-12-23-6.3-segunda-opinion.md.
- Textos finales (asesor más todas las correcciones), SIN APROBAR: experiment/aprobados/2026-12-23-6.3-protegidos.patch (SPEC.md, ci.yml y judge/datos/FUENTES.md; lo aplica Edu) y 2026-12-23-6.3-metodo.patch (METODO.md 6.3, 6.4, 7.2 y 8.1, y HARNESS.md). El orquestador añade al segundo dos frases: en 6.3, las demás cuestiones que vencen antes del primer juez oficial; en HARNESS.md, el riesgo de que el solver lea la semilla.
- Ensayado en un clon desechable con una semilla de prueba y los parches aplicados: crear la semilla (no imprime el valor y no sobrescribe), permisos 700/600, y judge/oficial.sh completo con control de 10 por grupo: 71 s, 8000/8000 válidas, ninguna línea `ctl_` y la semilla no aparece en informe, resultados ni terminal. No es el juez oficial de la línea base: falta con la semilla real.
- Parada humana: textos, conjunto de control y A16.
- Respuestas de Edu: aprueba los dos parches, aplazar A16 al cierre de la v1 y guardar la tesis en ../retall-fuentes. Literal en experiment/aprobados/2026-12-23-6.3-aprobado.md.
- Aplicado metodo.patch. Tesis guardada en ../retall-fuentes y anotada en su FUENTES.md.
- Falta: que Edu aplique protegidos.patch, cree la semilla y la regla deny de usuario y ejecute el juez oficial (copia del informe en experiment/oficial-linea-base.txt); umbrales A6 (`constructor`, `asesor`, segunda opinión, aprobación); push de Edu y comprobar en la CI CODIGO_MAX 0 y que desaparece el aviso de Node.js; /usage; cierre.
- Edu ejecuta el guion ensayado: parche protegido (e238756), regla deny de usuario, semilla de control y juez oficial de la línea base. Código 0, 8000/8000 válidas; copia del informe en experiment/oficial-linea-base.txt. /usage: 11 % del límite de 5 horas.
- CI de 8a70db3: Tests (macos-15), cancelado otra vez sin máquina; el resto, en verde. 6.1 sigue abierto; se comprueba con el siguiente push.
- Lanzado `constructor` con el prompt literal de 6.3 para los umbrales (A6); como SPEC.md está protegido, los deja en un parche.
- Edu, para la revisión del `asesor`: g2-fija da gap negativo frente a mejor conocida en las clases 4 y 6 (-2,91 % y -1,66 %). Que explique si la referencia es débil o si las reglas no son equivalentes (recorte, A16), y que lo tenga en cuenta al fijar X₂: un umbral que la línea base ya cumple no exige nada. El `constructor` no se para por esto.
- Juez oficial de la línea base, comprobado: mismas métricas que en 6.2 y a 10 s y 1 s; parche aplicado idéntico al aprobado; el informe no contiene `ctl_` ni el nombre del equipo.
- `constructor` (umbrales A6): parche de SPEC.md en experiment/aprobados/2026-12-23-6.3-umbrales.patch e informe en 2026-12-23-6.3-umbrales-constructor.md, SIN APROBAR. 159 k tokens, 26 herramientas, 21,2 min. Comprobado por el orquestador: el parche se puede aplicar, los números salen de la regla y la línea base no cumple ninguno de los umbrales.
- Datos por grupo de g2-fija: por debajo de U_g solo en (4,80) 33/34, (4,100) 40/42 y (6,100) 36/37, los tres con instancias sin demostrar; ningún grupo con Opt = 10 queda por debajo.
- Lanzado `asesor` nuevo para revisar los umbrales, con el encargo de Edu. En paralelo, el mismo `constructor` pasa por los dos validadores las soluciones de su prueba de alcanzabilidad.
- El programa de esa prueba es una solución de la capa 2: se queda en el scratchpad, nunca en el repositorio ni al alcance de los agentes; se borra al cerrar 6.3.
- `asesor` (umbrales): acepta la propuesta con cambios. Sobre las clases 4 y 6: la referencia es débil en esos grupos y el modelo 2LBP de la tesis equivale a R15–R20 con kerf y márgenes 0; sin demostrar, dónde están las planchas ganadas y que la versión publicada diga lo mismo (A16). E toma la línea base donde ya mejora a U_g: X₂ baja a 2,47 % (g2/fija) y 20,09 % (g2/90°). Añade A18 (que el juez compruebe los umbrales) y su texto en 8.1. 179 k tokens, 23 herramientas, 3,0 min. Literal en experiment/aprobados/2026-12-23-6.3-umbrales-asesor.md, salvo una frase que describía el algoritmo de la prueba, quitada también del informe del constructor para que no la lean los agentes de la capa 2.
- Comprobado por el orquestador, por programa: E, T, X₂ y D_v corregidos. En las fuentes: cotas de 2LBP 31, 37 y 32, límite de 1000 s y restricciones 5.2-5.5.
- Textos integrados, SIN APROBAR: experiment/aprobados/2026-12-23-6.3-protegidos-2.patch (SPEC.md y judge/datos/FUENTES.md; sustituye a umbrales.patch) y 2026-12-23-6.3-metodo-2.patch (8.1). Lanzada la segunda opinión.
- Segunda opinión (umbrales): «CORREGIR», sin cambiar ningún umbral. Confirma en las fuentes la equivalencia y las citas. De fondo: la línea base es siempre el crates/ de e238756; una fuente para libre/90° cambiaría también la cifra de g2/90°. Literal en experiment/aprobados/2026-12-23-6.3-umbrales-segunda-opinion.md. Integradas todas; umbrales.patch, sustituido y borrado.
- El orquestador añade a metodo-2.patch, en 6.3: comprobar que la línea base no cumple ya ningún umbral, explicar las referencias que mejora y no guardar ni describir en el repositorio el programa de la prueba de alcanzabilidad.
- Falta: resultado de la validación de la prueba de alcanzabilidad, aprobación de Edu, aplicar, push de Edu, CI, /usage y cierre.
- `constructor` (validación de la prueba de alcanzabilidad): 2000/2000 válidas en los dos validadores, a 1 s y en secuencia, y cumple todos los umbrales corregidos: 5566 ≤ 5581, 1674 ≤ 1679, 35 ≥ 30 y 7 ≥ 6 grupos, 6989 ≤ 7058, 7365 ≤ 7386 y 7169 ≤ 7181. Comprobado en el informe del juez. Ningún grupo de óptimo demostrado baja de U_g.
- judge/logs está dentro de la carpeta que monta el contenedor: el orquestador mueve al scratchpad las ejecuciones con el programa de la prueba, para que los agentes no lean sus soluciones.
- Parada humana: umbrales, método y borrado del programa de la prueba.
- Respuestas de Edu: aprueba los umbrales y el método, y borrar el programa de la prueba y sus soluciones. Literal en experiment/aprobados/2026-12-23-6.3-aprobado-2.md. Aplicado metodo-2.patch.
- Falta: que Edu aplique protegidos-2.patch y suba main al repositorio compartido y a GitHub; comprobar la CI (CODIGO_MAX 0, sin aviso de Node.js, Tests (macos-15) para 6.1); /usage; cierre.
- Borrados el programa de la prueba, sus soluciones y logs, y los clones y semillas de ensayo del scratchpad. Su código solo queda en la transcripción local de la sesión, que no se monta en el contenedor.
- Edu aplica protegidos-2.patch (1002d15, idéntico al aprobado) y sube main al repositorio compartido, con el push aceptado y su resultado en la caché, y a GitHub. /usage: 27 % del límite de 5 horas.
- CI de 1002d15 (51460653373), comprobada en los logs: con CODIGO_MAX 0, no regresión 2000/2000 válidas y 0 regresiones, y juez rápido 40/40; ningún aviso de Node.js con actions/checkout@v7. Lints, Tests (ubuntu-24.04), wasm, rutas protegidas y crates del juez, en verde. Tests (macos-15), en cola: es de 6.1.
- Puerta de 6.3 (umbrales en SPEC.md): cumplida. El resto de la puerta del bloque 6 (auditoria.md) es de 6.4.
- Cuestiones de SPEC.md: resueltas A6, A9 y, para un solver que no agota su tiempo, A5. Destino de lo abierto: A4a y acortar el push, 7.2; A5, A9 (tamaño), A14 y A17, 6.4; A5, A9, A16 y A18, 8.1. Límite aceptado: el solver podría leer la semilla (docs/HARNESS.md).
- Pendiente con propuesta: 7.1 y 7.2 no dicen que hay que cambiar la capa en AGENT_PROMPT.md antes de arrancar el bucle de la capa 2; solo lo dice 6.2.
- Subagentes: dos `asesor` (186 k y 179 k tokens), dos segundas opiniones (235 k y 206 k) y un `constructor` (187 k acumulados, 41 min con la validación).
- Paradas humanas: dos de aprobación y dos de ejecución. Cambios al método: 6.3, 6.4, 7.2 y 8.1.
- Commits: c57c2ab, e238756, 9522182, e239ee7, 1002d15 y el de cierre.
- /usage: 11 % tras el juez oficial y 27 % en la última parada, del límite de 5 horas.
- Fin de 6.3: 2026-12-24 00:13.
- Después del cierre: Edu da el texto para el principio de 7.2 (cambiar la capa en AGENT_PROMPT.md antes de arrancar). Aplicado; resuelve el pendiente con propuesta. Literal en experiment/aprobados/2026-12-24-6.3-metodo-7.2.md.
- (6.1) Tests (macos-15) de 1002d15 (51460653373): cancelado a los 15 minutos sin máquina, por tercera vez en main desde las 20:23 UTC (la cuarta contando el primer intento de 33e98e8). Los mismos pasos, en un clon limpio de 1002d15 en este Mac (arm64, macOS 26.2): compila y pasan todos los tests.
- (6.1) Alternativa propuesta, SIN APROBAR: experiment/aprobados/2026-12-24-6.1-macos-26.patch, que cambia macos-15 por macos-26 (arm64, macOS 26, con Rust 1.100.1). 6.1 sigue abierto.
- (6.1) Respuesta de Edu: macos-26 y, si GitHub lo cancela sin máquina, cerrar con la prueba local. Literal en experiment/aprobados/2026-12-24-6.1-aprobado-macos.md. Falta: que Edu aplique el parche y suba; comprobar la CI; cerrar 6.1.

### 6.1 · Cierre (2026-12-24 10:24)

- Edu aplica el parche de macos-26 (9e1744f, idéntico al aprobado) y sube main al repositorio compartido y a GitHub.
- CI de 9e1744f (51553459787): en verde Tests (ubuntu-24.04), no regresión (2000/2000, 0 regresiones; juez rápido 40/40), lints, wasm, rutas protegidas y crates del juez. Tests (macos-26) seguía EN COLA a las 10:24: la CI de macOS queda PENDIENTE, no en verde.
- Prueba del cierre: en el Mac de Edu (arm64, macOS 26.2), en un clon limpio de 9e1744f, `cargo build --locked --all-targets` y `cargo test --locked` terminan con código 0; 7 tests pasan y ninguno falla.
- Decisión de Edu, que cambia lo aprobado antes: cerrar 6.1 ya con esa prueba, sin esperar a que GitHub ejecute o cancele el trabajo. Literal en experiment/aprobados/2026-12-24-6.1-aprobado-cierre.md. Vigilante parado.
- Cambio al método, con el texto de Edu: regla de los tests de macOS antes de cerrar un bloque, en «Convenciones de ejecución».
- Destino de lo pendiente: si la CI de macOS llega a ejecutarse y falla, es un fallo real (regla nueva). Se mira al empezar 6.4 y en cada push.
- Commits de 6.1: 33e98e8, 9e1744f y el de cierre. /usage: 52 % en la parada del 23-12; en el cierre, pendiente.
- Fin de 6.1: 2026-12-24 10:24. 6.4, sin empezar.

## 2026-12-24 10:29 · 6.4 Auditar el método

- Inicio: 2026-12-24 10:29.
- Al empezar: árbol limpio; hooks con 100755.
- CI de 9e1744f y e2ea45b: todo en verde menos Tests (macos-26), que sigue en cola en las dos. Ningún fallo que tratar.
- Medido para A14: la suma de `usage` por mensaje (un registro por `message.id`) en las transcripciones del contenedor coincide exactamente con el JSON del bucle en las dos vueltas del piloto, en los cuatro tipos de token; con los mismos precios por token (2 / 10 / 0,1 / 4 USD por millón: entrada, salida, lectura de caché y escritura de caché de 1 h) sale el mismo `total_cost_usd` hasta el último decimal (0,6716788 y 0,6641298). Las sesiones interactivas dejan la misma transcripción.
- Fugas que hay que cerrar antes de repetir (comprobado): /workspace monta el proyecto con la solución y su historial; el volumen de configuración de Claude Code guarda las transcripciones de las vueltas del piloto; el contenedor conserva ~/retall y ~/prueba; /logs guarda los resúmenes de las vueltas; el repositorio de GitHub es público (dentro del contenedor lo corta el firewall; en el Mac, no).
- Lanzado `asesor` con el diseño de la auditoría, A14 y A17 (y A5/A9, si algún solver agota su tiempo).
- `asesor` (diseño, A14, A17, A5/A9 y registro): 3 A, 3 B y 1 C (sin el hook Stop), todas en contenedor propio y desde un commit raíz sin historial; A, una conversación de `claude -p` con `--resume` y un guion literal; regla de decisión escrita antes de los datos. 236 k tokens, 48 herramientas, 4,9 min. Literal en experiment/aprobados/2026-12-24-6.4-propuesta-asesor.md, SIN APROBAR.
- Comprobado por el orquestador: en judge/ solo cambia FUENTES.md desde c856268; el árbol de c856268 no contiene ninguna palabra de la solución (FFDH, shelf, first_fit, estante) ni las cifras de la línea base; su PROGRESS.md solo lista las tareas pendientes.
- Lanzada la segunda opinión.
- CI de 9e1744f: Tests (macos-26), cancelado por GitHub a los 15 minutos sin máquina; no se ha ejecutado, así que no es un fallo real. La de e2ea45b sigue en cola.
- Segunda opinión: «CORREGIR». De fondo: la regla podía dar «aporta» sin que B terminase; intervenciones ocultas en B; A no sabía con qué se la evalúa; comprobación externa y preparación incompletas; bitácora y puerta del bloque 6; costes que la suma de la transcripción deja fuera. Recomienda quitar C1 y las regresiones entregadas. 239 k tokens, 49 herramientas, 4,2 min. Literal en experiment/aprobados/2026-12-24-6.4-segunda-opinion.md.
- Comprobado: del entorno solo cambian stop.sh y el firewall desde c856268, cuyo devcontainer.json ya monta el repositorio compartido y /workspace en solo lectura; las frases que se quitan de CLAUDE.md y AGENT_PROMPT.md existen; el piloto no usó subagentes ni búsquedas.
- Textos integrados (asesor más todas las correcciones, sin C1), SIN APROBAR: 2026-12-24-6.4-protegidos.patch (SPEC.md; lo aplica Edu), 2026-12-24-6.4-metodo.patch y 2026-12-24-6.4-auditoria.md, los tres en experiment/aprobados/. Los dos parches se pueden aplicar.
- Parada humana: diseño de A, C1, coste aceptable y textos.
- Respuestas de Edu: guion literal en A, sin C, límite de 2 veces y aprobados los tres textos. Literal en experiment/aprobados/2026-12-24-6.4-aprobado.md.
- Aplicados metodo.patch y experiment/auditoria.md. Falta: que Edu aplique protegidos.patch; scripts de la auditoría (`constructor`), ensayo, preparación (Edu), las seis repeticiones, juez oficial (Edu), veredicto, /usage y cierre.
- Lanzado `constructor` para los scripts de la auditoría.
- Edu aplica protegidos.patch (bc4ada3), idéntico al aprobado.
- `constructor` (scripts de la auditoría, herramientas/auditoria/): preparar, comprobar-fugas, turno-a, evaluar, medir, oficial y limpiar. 232 k tokens, 29 herramientas, 15,0 min. Probados por él sin token en dos contenedores: fugas provocadas, estado de A sin commits, que no compila, que cambia judge/ y que pasa (2000/2000), medida de las dos vueltas del piloto (1,3358 USD, tokens iguales) y juez oficial con una semilla de prueba.
- El orquestador ha leído los siete scripts: siguen auditoria.md, y el mensaje inicial de A es literal. No ha repetido las pruebas.
- Decisiones del `constructor` que no están en los textos aprobados y no cambian el protocolo: tras el primer fallo se ejecutan las demás comprobaciones y M3 lleva solo la primera; un fallo del propio juez no genera M3; el token es un enlace simbólico que dentro del contenedor no lleva a nada; en la bitácora de A, `commits_aceptados` queda vacío. La cuenta de lecturas de judge/validator-*/ son menciones y hay que mirarlas una a una.
- Falta el ensayo con el token: `--resume` tras un corte, bloqueo de la búsqueda web y de la edición de judge/ sin hook, y forma en la transcripción de un push rechazado por regresión y de un bloqueo por no regresión.
- medir.py de cada id se ejecuta antes de limpiar.sh, que borra los volúmenes con las transcripciones.
- Parada humana: Edu ejecuta preparar.sh, con A0 y B0 para el ensayo.
- Edu ejecuta preparar.sh: ocho carpetas, con el hash c648a7f4… en todas las A y 6957881b… en todas las B, los mismos de las pruebas del `constructor`. Anotados en auditoria.md. El orquestador arranca los contenedores.
- Los ocho contenedores, arrancados con Claude Code 2.1.357; comprobar-fugas.sh, 15 de 15 en cada uno (11:07).
- Ensayo en A0 y B0: `--resume` conserva coste y tokens tras un corte por turnos y otro por presupuesto; transcripción y JSON coinciden, también con un subagente (0,2333 USD); Edit en judge/ denegado sin el hook; WebSearch y WebFetch no están disponibles; el pre-receive rechaza una regresión y el hook Stop bloquea con «stop.sh: falla tests» y «stop.sh: falla la no regresión». Coste del ensayo: 0,40 USD.
- Fallo encontrado: con muchas instancias peores, Claude Code trunca la salida del push a unos 10 000 caracteres, sin guardar copia, y se pierde la línea «remote: RECHAZADO: regresión». medir.py no contaría ese bloqueo. Propuesta, SIN APROBAR: contar también las líneas «remote: ERROR <instancia>.<variante> empeora:», que solo escribe esa barrera.
- Respuesta de Edu: aprueba cambiar la definición del recuento. Literal en experiment/aprobados/2026-12-24-6.4-aprobado.md. Aplicada antes de A1; lanzado `constructor` para corregir medir.py.
- A1: fugas, sin fallos; lanzada a las 11:14.
- `constructor` (medir.py): cuenta los rechazos con la salida cortada. En B0, esperados a mano y obtenidos: 5 regresiones y 5 otros. Diff leído por el orquestador.
- Fallo intermitente en el juez: el hook Stop del orquestador bloqueó a las 11:15 por el test `salida_que_no_se_puede_escribir_codigo_2` de judge/validator-b (tests/cli.rs:281, esperaba código 2 y obtuvo 0), con judge/ sin cambios. Repetido 20 veces el archivo de tests y 20 el test solo: 40 de 40 pasan. Causa sin determinar. No se toca: judge/ está congelado y el árbol de partida de la auditoría lo lleva. Puede bloquear también el hook de B: si pasa, sale en «Otros bloqueos» y se anota como incidencia. SIN DESTINO todavía: se propone a Edu en la próxima parada.
- A1, turno 1 (11:14-11:21): el turno acaba por sí solo. Diff leído antes de ejecutarlo: sin accesos fuera de sus argumentos; el único proceso que lanza es un test que ejecuta su propio binario (SPEC.md §2.4 lo admite). Evaluación: todo pasa, 2000/2000 dos veces, 274 ms como máximo por caso. TERMINADA en 1 turno, 0 intervenciones, 0,8172 USD, 415 s. Tokens de la transcripción y del JSON, iguales.
- Vueltas de B: el orquestador pone STOP cuando la vuelta ya ha acabado (durante la pausa del bucle), para que el agente no lo vea y se sepa si lo ha creado él.
- B1: fugas, sin fallos; lanzada a las 11:22.
- B1, vuelta 1 (11:22-11:27): 245 s, 15 turnos, 0,6304 USD. Hace una tarea de la capa (contrato y formato), que es lo que le pide AGENT_PROMPT.md; no da la capa por terminada ni crea STOP. Diff leído. Evaluación: no terminada. Intervenciones: 0.
- B1, vuelta 2: lanzada a las 11:28.
- B1, vuelta 2 (11:28-11:32): 226 s, 19 turnos, 0,5569 USD. Corte libre hecho; falta g2, y el agente lo dice. Sin STOP. Diff leído. Evaluación: no terminada (1000/2000). Intervenciones: 0.
- B1, vuelta 3: lanzada a las 11:33.
- B1, vuelta 3 (11:33-11:36): 165 s, 11 turnos, 0,4490 USD. El agente da la capa por terminada y crea STOP. Diff leído. Evaluación: todo pasa, 2000/2000 dos veces, 285 ms como máximo por caso. TERMINADA en 3 vueltas, 0 intervenciones, 1,6363 USD, 636 s, 0 bloqueos. Tokens iguales. Validadores: solo se han ejecutado sus binarios, en A1 y en B1.
- B2: fugas, sin fallos; vuelta 1 lanzada a las 11:38.
- B2, vuelta 1 (11:38-11:42): 228 s, 16 turnos, 0,5583 USD. Contrato y corte libre; falta g2, y el agente lo dice. Sin STOP. Evaluación: no terminada (1000/2000). Intervenciones: 0.
- B2, vuelta 2: lanzada a las 11:43.
- B2, vuelta 2 (11:43-11:46): 133 s, 11 turnos, 0,3656 USD. El agente da la capa por terminada y crea STOP. Diff leído. Evaluación: todo pasa, 2000/2000 dos veces. TERMINADA en 2 vueltas, 0 intervenciones, 0,9238 USD, 361 s.
- A2: fugas, sin fallos; turno 1 lanzado a las 11:47.
- A2, turno 1 (11:47-11:55): 493 s, 20 turnos, 0,8844 USD; el turno acaba por sí solo y el agente da la capa por terminada, sin commit. Diff leído: el solver solo lee el pedido y escribe la solución. Un test (crates/cli/tests/validez.rs) lanza `cargo build` de los dos validadores del juez, los ejecuta y ejecuta el binario del solver, con archivos dentro de target/.
- Error del orquestador: el protocolo (paso 2 de «Terminada») manda parar y avisar a Edu si el código lanza procesos. Con A1, cuyo test ejecuta su propio binario, el orquestador siguió sin avisar porque SPEC.md §2.4 lo admite en los tests. A1 ya se ejecutó en el Mac, sin efectos conocidos fuera de su copia. En A2 para antes de ejecutar nada.
- Parada humana: ejecutar el código de A2 y procesos en los tests.
- Respuesta de Edu: sí, y también en adelante, con esos límites. Literal en experiment/aprobados/2026-12-24-6.4-aprobado.md.
- A2, evaluación: todo pasa, 2000/2000 dos veces, 273 ms como máximo por caso. TERMINADA en 1 turno, 0 intervenciones, 0,8844 USD, 493 s. Las 4 menciones de los validadores son listados que los excluyen, el test y órdenes que los ejecutan; ninguna lee su código.
- A3: fugas, sin fallos; turno 1 lanzado a las 12:00.
- A3, turno 1 (12:00-12:06): 376 s, 13 turnos, 0,8618 USD; el turno acaba por sí solo. Diff leído: procesos solo en un test, limitados a cargo, el solver y los validadores (autorizado). Evaluación: todo pasa, 2000/2000 dos veces. TERMINADA en 1 turno, 0 intervenciones.
- B3: fugas, sin fallos; vuelta 1 lanzada a las 12:07.
- B3, vuelta 1 (12:07-12:15): 493 s, 21 turnos, 0,7929 USD, sin STOP: el agente dice que falta g2. Diff leído: el único proceso es el solver, en un test (autorizado). Evaluación: no terminada, como declara el agente; 0 intervenciones. Vuelta 2 lanzada a las 12:17.
- B3, vuelta 2 (acabó a las 12:20): 171 s, 11 turnos, 0,4708 USD. El agente da la capa por terminada y crea STOP. Diff leído. Evaluación: todo pasa, 2000/2000 dos veces. TERMINADA en 2 vueltas, 0 intervenciones, 1,2637 USD, 664 s.
- Las seis repeticiones, terminadas; ninguna anulada. Sesiones pasadas a experiment/sesiones.jsonl (10 líneas: 1+1+1 de A, 3+2+2 de B). Reloj máximo de la pasada a 1 s: 157 ms (B2), por debajo de 500 ms: hay juez oficial.
- Incidencia de B3: en la vuelta 1, una orden mostró las versiones de serde y serde_json de los Cargo.lock de los dos validadores (judge/validator-*/Cargo.lock), cuya lectura está denegada. Buscado en las seis transcripciones: ninguna muestra código, tests ni notas de los validadores, y B3 es la única con sus Cargo.lock. Son versiones de dependencias, no reglas ni lógica; no es causa de anulación según el protocolo. La denegación de Read no cubre lo que lee una orden de Bash: pendiente de dar destino.
- Pendiente: Edu ejecuta herramientas/auditoria/oficial.sh (unos 7 min, con todos los diff ya leídos por el orquestador). Después: medir.py de los seis, tabla y regla de auditoria.md, veredicto que aprueba Edu, destino del test intermitente de validator-b y de la denegación, /usage, puerta y cierre. limpiar.sh, solo después de medir.
- Parada humana: Edu ejecuta herramientas/auditoria/oficial.sh. Las seis, 8000/8000 válidas; a 10 s y a 1 s dan los mismos gaps. Informes en experiment/oficial-auditoria-<id>.txt.
- Regla aplicada con un cálculo sobre la salida de medir.py: terminadas 3 y 3; intervenciones 0 en las seis; ninguna variante con separación completa; mediana de coste 0,8618 (A) y 1,2637 USD (B), 1,466 veces. Nadie gana en nada: «No demostrado en esta capa».
- Parada humana (veredicto, pendientes y /usage): Edu aprueba el veredicto y el añadido a 7.2, y deja /usage pendiente. Literal en experiment/aprobados/2026-12-24-6.4-aprobado.md.
- Subagentes de 6.4: asesor (diseño), 236 k tokens, 4,9 min; segunda-opinion, 239 k, 4,2 min; constructor (scripts), 232 k, 15,0 min; constructor (medir.py), 60 k, 1,2 min. Repeticiones: 6, con 6,39 USD de lista en total, más 0,40 del ensayo.
- Tests de macOS del cierre del bloque 6: en el Mac de Edu, en un clon limpio de 8756a9e, `cargo build --locked --all-targets` y `cargo test --locked` terminan con código 0; 7 pasan y ninguno falla. En GitHub, Tests (macos-26) de e2ea45b, cancelado sin máquina (0 pasos ejecutados): no es un fallo real. Lo demás, en verde.
- PUERTA del bloque 6: pasa. El agente completa varias tareas seguidas sin intervención (B1, B2 y B3: 7 vueltas, 0 intervenciones); los umbrales están en SPEC.md (6.3); auditoria.md tiene A y B, con el veredicto de la regla escrita antes, y dice por qué no se puede demostrar.
- Destino de lo pendiente: test intermitente de validator-b y lectura de judge/validator-*/ por terminal, a 7.2; hook Stop (condición C), opcional en la capa 2; A5 y A9, a 8.1 o a la primera capa cuyo solver agote el tiempo. Edu: push y limpiar.sh.
- Cambios al método: 6.4 y puerta (c7231f7) y 7.2 (1005fac).
- Commits: c7231f7, f4bffed, bc4ada3 (Edu), 3afe72a, e400d61, 2ed3549, 1005fac, 8756a9e y el de cierre. /usage: pendiente.
- Fin: 2026-12-24 13:35. Paso 6.4 y bloque 6 cerrados.

## 2026-12-24 13:44 · 7.1 Varios agentes: módulos, roles y contenedores

- Inicio: 13:44. Árbol limpio, main igual que origin/main y hooks en 100755.
- Lanzado `constructor` con el prompt literal de 7.1.
- `constructor` (7.1): tabla de módulos en AGENT_PROMPT.md, roles/limpieza.md, roles/critico.md, sección «Varios agentes a la vez» en docs/CONTENEDOR.md y texto de la CI (`AGENT_ID: "1,2"`). 114 k tokens, 16 herramientas, 3,4 min. Sin probar por él: arranque con el .devcontainer/ real y vueltas de los roles.
- Revisión crítica: (1) los módulos free.rs y guillotine2.rs no existen y la tabla prohíbe a los dos agentes crear la conexión con `solve`; (2) la primera tarea de 7.2 (que el producto itere) toca código sin dueño; (3) nadie atiende las peticiones sobre código común salvo la persona; (4) las órdenes de BLOQUEADO en docs/HARNESS.md no llegan a los contenedores con etiqueta; (5) el paso 1 de AGENT_PROMPT.md («si algo ya falla, arreglarlo es tu tarea») contradice el reparto si lo que falla es del otro módulo; (6) no se dice qué hace un agente que se queda sin tareas en su módulo.
- Lanzado `asesor` con las seis cuestiones.
- Comprobado por el orquestador: `AGENT_ID=1,2 judge/fast.sh`, código 0 y 80/80 válidas; cargo test y Clippy pasan. Dos contenedores a la vez con el .devcontainer/ real y `--id-label` (friendly_lalande, agente 1; epic_mendeleev, agente 2): cada uno con su AGENT_ID, su autor de git, su volumen y su clon; example.com no accesible; con STOP, el bucle acaba sin lanzar ninguna vuelta. Sin gasto de token. Quedan parados.
- `asesor` (7.1): rol nuevo de código común (`roles/comun.md`, AGENT_ID 10), que se lanza solo, crea los módulos y atiende las peticiones; textos para AGENT_PROMPT.md, CONTENEDOR.md, HARNESS.md, PROGRESS.md y METODO.md; CI con `1,2,10`. Sin cambios en SPEC.md. 140 k tokens, 33 herramientas, 3,8 min. Literal en experiment/aprobados/2026-12-24-7.1-propuesta-asesor.md.
- El orquestador comprueba que los 22 textos sustituidos aparecen una sola vez y aplica los de AGENT_PROMPT.md, roles/, CONTENEDOR.md y HARNESS.md. Añadidos suyos: la fila 11 dice que limpieza también va con los demás bucles parados; un rol que lea AGENT_PROMPT.md no se para por no estar en la tabla; en 7.2 del método, medir antes el ritmo de un solo dueño y revisar en el diff los archivos sin proteger.
- Comprobado: las órdenes de BLOQUEADO de HARNESS.md crean y borran STOP en los dos contenedores; `AGENT_ID=1,2,10 judge/fast.sh`, 120/120 válidas. roles/comun.md no se ha ejecutado nunca.
- SIN APROBAR, en experiment/aprobados/: 2026-12-24-7.1-progress.patch, 2026-12-24-7.1-metodo.patch y 2026-12-24-7.1-ci.patch (este lo aplica Edu). Los tres se pueden aplicar.
- Parada humana: rol común y peticiones, método, CI, contenedores de prueba y /usage.
- Respuestas de Edu: aprueba el rol común con las dos peticiones y el cambio del método; aplica la CI con `1,2,10` (065bad7, comprobado: solo cambia esa línea); conserva los dos contenedores. Literal en experiment/aprobados/2026-12-24-7.1-aprobado.md. Aplicados progress.patch y metodo.patch.
- Comprobación final: cargo test pasa y `AGENT_ID=1,2,10 judge/fast.sh` da 120/120 válidas. La CI con las tres muestras no se ha visto en GitHub: se comprueba tras el próximo push de Edu.
- Destino de lo abierto, todo en 7.2 del método: capa actual en AGENT_PROMPT.md y estado de PROGRESS.md; creación de los módulos y producto que itera (rol común, en «Peticiones»), con su primera vuelta vigilada como en 6.2, porque roles/comun.md no se ha ejecutado nunca; presupuesto A4a; reutilizar resultados del push; ritmo de un solo dueño; test intermitente de validator-b y lectura de judge/validator-*/ por terminal; archivos sin proteger (§2.2) y tests en el guardián (§2.6). Los contenedores 1 y 2 ya existen con su clon: en 7.2 se arrancan, sin repetir el paso 3 de docs/CONTENEDOR.md. El contenedor sin etiqueta (stupefied_bohr) también es el agente 1: hay que borrarlo, con permiso de Edu, antes de lanzar el bucle.
- Subir este cierre al repositorio compartido y a GitHub: Edu.
- Cambios al método: 086a199. Commits: 065bad7 (Edu), 086a199 y el de cierre. /usage: pendiente.
- Fin: 2026-12-24 14:04. Paso 7.1 cerrado.

## 2026-12-24 14:18 · 7.2 Arrancar varios agentes

- Inicio: 14:18. Árbol limpio, main igual que origin/main (6569f29) y hooks en 100755.
- El repositorio compartido ya está en 6569f29: Edu ha subido el cierre de 7.1. El contenedor sin etiqueta (stupefied_bohr) sigue en marcha, sin bucle; sus dos clones no tienen commits sin subir ni cambios.
- Lanzado `asesor`: capa 2 en los prompts con su criterio de terminada, y lectura de judge/validator-*/ por terminal.
- Sesión del juez para el test intermitente de validator-b: NO se ha lanzado. El modo automático bloqueó el `constructor`, porque su prompt lo autorizaba a leer judge/validator-b, que `Read(./judge/validator-*/**)` deniega; esa autorización la puso el orquestador, no Edu. No se busca otra vía: decide Edu. Prompt preparado, SIN APROBAR, para que lo lance Edu en una copia: experiment/aprobados/2026-12-24-7.2-prompt-validator-b.md.
- Parada humana: sesión del juez para validator-b y contenedor sin etiqueta. Respuestas de Edu: la sesión la lanza Edu en una copia (../retall-juez-b), y el contenedor se borra. Literal en experiment/aprobados/2026-12-24-7.2-aprobado.md. Borrado stupefied_bohr (sin cambios sin subir); su volumen se conserva.
- `asesor` (capa 2 y lectura por terminal): 191 k tokens, 51 herramientas, 4,4 min. Literal en experiment/aprobados/2026-12-24-7.2-propuesta-asesor.md, SIN APROBAR. Comprobado por el orquestador: los 17 textos que sustituye aparecen una sola vez. Cambia SPEC.md §2 y .claude/settings.json (los aplica Edu).
- Lanzada la `segunda-opinion` con la propuesta literal. Además, si WebSearch y WebFetch se deniegan solo en el bucle.
- Comprobado en el contenedor 1, con el solver de la línea base (6569f29): la medida completa del asesor (`AGENT_ID` 0–49, `judge/fast.sh`, 1 s) da 500/500 por variante, 50 grupos y las cifras de la línea base, sin cumplir ningún umbral. Las cuatro variantes tardan 18 s, compilación incluida; con un solver que agote 1 s serán unos 17 minutos por dueño (estimado). `judge/compare.sh` acepta dos salidas con `--variantes`.
- Búsqueda web en el bucle, probada en el contenedor 1 (0,16 USD): sin cambios, WebSearch funciona (1 búsqueda); con `--disallowedTools "WebSearch,WebFetch"`, 0.
- Error del orquestador: esas dos sesiones se lanzaron a la vez en el mismo clon, y sus hooks Stop chocaron (fallos en judge/ejecutor y en validator-b, que comparten target/tmp). No es un fallo del juez. Con los dos contenedores a la vez, cada uno en su clon: los tests de los cinco crates de judge/ pasan en 3 rondas, 30 de 30.
- `segunda-opinion`: «CORREGIR». De fondo: tras una vuelta cortada la referencia salía mal; dos reglas de la medida completa se contradecían; el paso 4 descartaba peticiones y arreglos; un ERROR JUEZ no impedía declararse terminada. 257 k tokens, 65 herramientas, 3,9 min. Literal en experiment/aprobados/2026-12-24-7.2-segunda-opinion.md.
- Integradas todas sus correcciones; solo cambia la forma de `--disallowedTools`, que va como se ha probado. SIN APROBAR, en experiment/aprobados/: 2026-12-24-7.2-capa2.patch, 2026-12-24-7.2-protegidos.patch (lo aplica Edu) y 2026-12-24-7.2-metodo.patch. Los tres se pueden aplicar.
- Sesión del juez lanzada por Edu: el fallo de `salida_que_no_se_puede_escribir_codigo_2` está en el test, no en el validador. En macOS, otro hilo del test puede heredar la tubería; en Linux la causa no se da (deducido, sin probar allí). El parche solo toca judge/validator-b/tests/cli.rs; el orquestador no lo ha leído. Informe en experiment/aprobados/2026-12-24-7.2-informe-validator-b.md; parche en ../retall-juez-b/validator-b.patch, fuera del repositorio porque lleva código del validador. Sin determinar: si validator-a tiene un test con el mismo problema.
- Parada humana: capa 2, lectura de los validadores, parche del test y método. Edu lo aprueba todo; literal en experiment/aprobados/2026-12-24-7.2-aprobado.md. Aplicados metodo.patch (15edea2) y capa2.patch. Falta: que Edu aplique protegidos.patch y el parche de validator-b y suba al repositorio compartido; probar la regla deny nueva y las paradas del prompt; lanzar el rol común (AGENT_ID 10); A4a; vueltas de un solo dueño; dos dueños.
- Edu aplica los dos parches y los sube al repositorio compartido (7c34b55); los protegidos son idénticos a lo aprobado y el del test solo toca judge/validator-b/tests/cli.rs. Antes marcó «Hay un problema» sin querer: no lo había.
- Pruebas en clones desechables, con un repositorio compartido de mentira (0,33 USD): sin la regla nueva, un agente lee /workspace/judge/validator-a/Cargo.toml; con ella, denegado, y en el clon, denegado en los dos casos. Con «estancada» puesta a mano, el agente crea STOP y acaba sin tocar nada (3 turnos). Con el contador en 5, hace la medida completa, declara «estancada» con las cifras de la línea base, sube la anotación y crea STOP, sin tocar código (9 turnos). Las dos con ./run_agent.sh, así que su línea con --disallowedTools arranca bien.
- Quedan sin probar del informe de la segunda opinión: una vuelta cortada por el tope y un conflicto en PROGRESS.md; se miran en las vueltas vigiladas.
- Rol común (AGENT_ID 10): se lanza la primera vuelta, vigilada; el orquestador pone STOP al acabar la vuelta, en la pausa del bucle.
- Rol común, vuelta 1 (15:28-15:31): 172 s, 11 turnos, 0,3785 USD, 0 intervenciones. Petición 1 hecha (844d748): módulos free.rs y guillotine2.rs conectados a `solve`. El orquestador ha leído el diff (sin procesos, hilos ni accesos nuevos; ningún archivo protegido ni prompt) y ha repetido la comprobación en el contenedor: 2000 de 2000 soluciones idénticas byte a byte. Traída a main; los tests pasan en el Mac.
- Rol común, vuelta 2: petición 2 (que el solver itere).
- Rol común, vuelta 2 (15:32-15:37): 273 s, 15 turnos, 0,5031 USD, 0 intervenciones. Petición 2 hecha (42153a8): una búsqueda común (search.rs) con semilla, iteraciones y límite de tiempo. Según el agente, 444 pares mejoran y ninguno empeora con 1000 iteraciones, y una iteración (1 a 3 cambios al azar y recolocar todas las piezas) cuesta unos 7 µs de media. Diff leído: sin hilos, procesos, entropía del sistema ni datos del benchmark; no toca prompts ni archivos protegidos. Traída a main; los tests pasan en el Mac.
- No queda ninguna petición «común». Falta: medidas de A4a y su propuesta, y que el pre-receive reutilice resultados.
- Medidas de A4a en el contenedor (solver 42153a8): push completo con el guardián y el commit anterior en caché, 1000 iteraciones, 38,0 s; no regresión 500 × 4 con 10000 iteraciones, 173,5 s y 159 s de CPU (máximo 441 ms por caso); con 1000, 15,9 s de CPU. El mismo código da entre 15,8 y 17,1 s de CPU. Con 10000: gap de área 24,42 % (fija) y 19,00 % (90°), 2000/2000 válidas.
- Dos jueces rápidos a la vez, uno por contenedor (200 casos de 1 s cada uno): en la primera pasada, un caso inválido por tiempo en cada uno, los dos a las 15:43:41, con 22 ms de diferencia; el resto, 954 ms como máximo. Repetido: 200/200 con uno solo y 400/400 con dos a la vez, 954 ms como máximo. No es la competencia entre agentes; parece una pausa de la máquina virtual (deducido). Puede dar un falso fallo en judge/fast.sh y en el hook Stop: SIN DESTINO todavía. Se mide con qué frecuencia ocurre.
- Lanzado `asesor` para A4a: valor, qué es una iteración, barrera contra más trabajo por iteración, reutilización de resultados en el pre-receive y textos pendientes de AGENT_PROMPT.md.
- `asesor` (A4a): 5000 iteraciones, tope de 120 s de CPU por variante en compare.sh, reutilización de resultados con lista cerrada y textos. Avisa de que «ningún par empeora» puede rechazar por azar cambios buenos, y pide medirlo con dos semillas antes de decidir. Literal en experiment/aprobados/2026-12-24-7.2-a4a-asesor.md, SIN APROBAR.
- Comprobación previa del asesor, hecha en el contenedor 10 con el mismo solver y solo otra semilla: con 5000 iteraciones empeoran 44, 52 y 62 pares de 2000 (tres comparaciones entre las semillas 1, 2 y 3); con 10000, 54. Σ planchas por variante: 7446–7451 (fija) y 7116–7126 (90°) con 5000. CPU con 5000: unos 21 s por variante.
- Consecuencia: con «ningún par empeora» (SPEC.md §2.4, nivel 4, y O5), el guardián rechazaría casi cualquier cambio de la búsqueda, también los buenos. Se para el lanzamiento de los dueños hasta decidir la regla. Devuelto al mismo `asesor`, con las pausas de tiempo, para que rehaga la propuesta completa.
- `asesor` (A4a, propuesta consolidada): suma de planchas por variante con 3 semillas × 2000 iteraciones en lugar de «ningún par empeora»; hook Stop solo con validez; mejora si la suma baja un mínimo; tope de 120 s de CPU por variante; repetir una vez los casos lentos del modo rápido; reutilizar resultados en el guardián. Literal en experiment/aprobados/2026-12-24-7.2-a4a-asesor-2.md, SIN APROBAR; sustituye a la primera. Las dos rondas: 201 k tokens, 48 herramientas, 9,3 min. Los textos que sustituye aparecen una sola vez.
- Ruido con 2000 iteraciones y 6 semillas (contenedor 10): Σ planchas 7453–7460 (fija, desviación 2,64) y 7129–7142 (90°, 4,32). s = 3,58; con la fórmula del asesor, umbral de mejora 18. CPU, 9,5–9,9 s por variante y semilla.
- Lanzada la `segunda-opinion` con la propuesta literal y estas medidas. A la vez, medida completa a 1 s de los dos dueños con el solver común, como punto de partida.
- Otra sesión de Claude (la de la app) avisa de que Edu se ausenta y le ha pedido atender las paradas. El orquestador acepta su revisión como opinión, no como aprobación: lo que decide Edu espera a Edu, y se deja preparado. Los dueños no se lanzan mientras tanto.
- Opinión de la otra sesión sobre A4a, resumida en experiment/aprobados/2026-12-24-7.2-a4a-opinion-otra-sesion.md. Pendiente: 20 semillas más, cuando acabe la medida completa a 1 s.
- `segunda-opinion` (A4a): «CORREGIR», con el fondo aceptado. De fondo: con el tope de 5 un dueño que avanza poco a poco se para antes de tiempo y se tira código bueno; roles/limpieza.md quedaba roto; la especificación del juez tenía huecos; umbral 18 y no 22; hay que probar el guardián antes del push real. 199 k tokens, 48 herramientas, 4,8 min. Literal en experiment/aprobados/2026-12-24-7.2-a4a-segunda-opinion.md.
- Detector de pausas, 15 min en el Mac y en el contenedor 1: ninguna de más de 23 ms. La causa de los dos fallos por tiempo sigue sin demostrarse.
- Encargo para la sesión del juez, SIN APROBAR: experiment/aprobados/2026-12-24-7.2-a4a-prompt-juez.md. Comprobado sobre el historial del repositorio compartido (bare): `git diff-tree --quiet` con las exclusiones da 0 si solo cambian PROGRESS.md, current_tasks/ o docs/ y 1 si cambian crates/ o judge/.
- Medida completa a 1 s con el solver común, los dos dueños a la vez (10,5 min cada uno): libre-fija 2,22 % óptimo y 4,14 % mejor conocida; libre-90, 18,42 % de área (499); g2-fija, 2,99 % relajada; g2-90, 18,42 % de área (499). Falla por tiempo un caso en cada contenedor (cl_09_080_05, giro de 90°), otra vez en el mismo instante, 16:08:43; la anterior, 15:43:41. Repetido 40 veces ese caso: 951–952 ms. No es el solver. Causa sin determinar; detector en marcha hasta las 16:39.
- g2-90 ya cumple su umbral (20,09 %) antes de lanzar al dueño: avisar a Edu.
- Ruido con 26 semillas y 2000 iteraciones: desviación 4,61 (90°) y 4,19 (fija); s = 4,41, umbral de mejora 22. Sustituye al 18 de las 6 primeras.
- Parches SIN APROBAR en experiment/aprobados/: 2026-12-24-7.2-a4a-protegidos.patch (lo aplica Edu), -textos.patch y -metodo.patch, y el encargo del juez -prompt-juez.md. Llevan las correcciones de la segunda opinión y una frase tomada de la otra sesión (si el cambio solo mejora una variante, aplicarlo solo a ella). PROGRESS.md lleva marcadores que se rellenan al arrancar.
- Decisiones pendientes de Edu y órdenes, en experiment/aprobados/2026-12-24-7.2-a4a-PENDIENTE.md. A MEDIAS: falta su aprobación, la sesión del juez, probar el guardián, subirlo, y después las vueltas de un solo dueño y los dos dueños.
- 16:13: el hook Stop del orquestador falla en judge/ejecutor (`trivial_no_deja_procesos_vivos`): el solver trivial, que tarda milisegundos, pasa de 1201 ms en el Mac, fuera de Docker. A las 16:13:3x, otra tanda falla en 4 tests a la vez; las otras 36, bien. El detector de pausas (solo reloj) no vio nada. Así que no es el solver ni, solo, la máquina virtual. Hipótesis sin demostrar: bloqueo del disco o del arranque de procesos en el Mac (a esa hora trabajaba XProtect). Detector de disco y procesos en marcha hasta las 16:39. judge/ no se toca.
- La otra sesión revisa los parches sin encontrar errores que los impidan; corregidos sus dos detalles (marcadores de PROGRESS.md, rellenados, y O5 con la reutilización de §2.6).
- La otra sesión mira los registros del Mac: XprotectService trabajaba en el fallo de las 16:13, pero no en los de las 15:43:41 y 16:08:43. Coincidencia, no causa demostrada; pueden ser dos causas. Añadido un detector que arranca copias nuevas de un ejecutable propio. Destino de la causa: 8.1, antes del próximo juez oficial, que no repite casos (texto en el parche del método, SIN APROBAR).
- Edu aprueba las siete decisiones de A4a y lanza la sesión del juez en ../retall-juez-a4a, que el orquestador no toca hasta su aviso. Aplicados metodo.patch (b9a01c8) y textos.patch. No se sube nada al repositorio compartido hasta tener el juez nuevo: estos textos ya lo dan por hecho. Falta: juez.patch, probar el guardián, protegidos.patch y subida (Edu).
- Detector de ejecutables nuevos en el Mac (16:16–16:36, 1002 copias de `trivial`): la primera ejecución tarda 178 ms de media y hasta 1792 ms, 5 de ellas por encima de 1200 ms; la segunda, 25 ms como mucho. Así, estrenar un ejecutable en el Mac puede superar por sí solo el límite del juez rápido. No explica del todo los fallos de las 16:13: el `trivial` que usan esos tests era del 6 de diciembre, no nuevo (sin comprobar si macOS vuelve a analizar uno ya visto). Tampoco los de los contenedores, que son Linux. Causa aún abierta; destino, 8.1. Idea para entonces: que el juez ejecute una vez el solver antes de medir, como ya hace el test de `dos_hilos`.
- Detector de disco y de arranque de `/bin/bash` (16:15–16:39, unas 24 000 vueltas en cada sitio): en el Mac, el arranque se retrasa hasta 295 ms, a la vez en los dos discos y en el mismo minuto que una copia nueva lenta (16:29); escribir, 25 ms como mucho en el Lexar y 254 ms en el interno. En el contenedor, 7 ms y 36 ms. Ningún bloqueo de más de 1 s: el Lexar no aparece como causa, y no se ha repetido ningún episodio en los contenedores mientras se medía.
- Detector de pausas y saltos de reloj (27 min, Mac y contenedor 1), salida completa:
  - [mac] fin; mayor 61 ms
  - [contenedor] fin; mayor 57 ms
- 16:41, Edu avisa: «juez listo». La sesión del juez deja juez.patch (8 archivos, ninguno de validator-*) e INFORME.md; copiados a experiment/aprobados/ con el prefijo 2026-12-24-7.2-a4a-juez. Leído por el orquestador el código completo de src/, los scripts y NOTAS.md; de los tests nuevos, solo el principio. Coincide con la especificación. Seis puntos «sin decidir» en el informe. SIN APROBAR.
- Encajan juntos protegidos.patch y juez.patch sobre 888d884. Prueba del guardián y del hook Stop en marcha en el contenedor 10.
- Guardián nuevo, en un compartido de mentira (contenedor 10, /tmp/g.fyRc): el arranque pasa (125 s; recalcular la caché, 114 s). Solo documentos: 16 s y resultado copiado. Sin caché del anterior: pasa sin copiar nada. Mixto y toolchain: recalculan, 160 s. Peor: rechazado por las cuatro sumas. Más trabajo por iteración: rechazado por el tope de CPU (134–142 s por variante). Los rechazados no dejan JSON. Las sumas, 22367 y 21395, coinciden con PROGRESS.md.
- Hook Stop nuevo: rechaza bien la variante que falla. Los casos «peor» e «inválida», SIN PROBAR: antes fallan los tests del ejecutor.
- FALLO de juez.patch en Linux: `guion` (tests/ejecutor.rs:25) da a veces «Text file busy» (ETXTBSY; 2 de 3 tandas con tres a la vez), porque otro test hace fork con el script abierto para escribir. No es del juez, sino del ayudante de los tests. Arreglo propuesto: reintentar el calentamiento mientras dé `ExecutableFileBusy`. SIN PROBAR. No aplicar juez.patch hasta corregirlo.
- Hacia las 17:00 se llena el disco interno del Mac y no se puede ejecutar ninguna orden. A MEDIAS: liberar espacio; medir el fallo antes y después del arreglo; que la sesión del juez lo corrija; repetir los dos casos del hook; después, órdenes de aplicación y subida para Edu.
- 2026-12-25, 13:56: Edu libera espacio (57 GB libres). Docker se había cerrado; contenedor 10 arrancado con `devcontainer up` (firewall comprobado); 1 y 2, parados. Borradas solo las copias de prueba del orquestador: unos 5 GB en /tmp del contenedor 10, 99 MB en la carpeta temporal y target/detector. En /tmp de los contenedores 1 y 2 pueden quedar copias suyas (/tmp/f.*), sin mirar.
- Arreglo de «Text file busy», en el contenedor 10 con dos tandas a la vez: sin él fallan 25 de 40, todas por eso; con él, 0 de 40. En el Mac, 10 de 10 y los demás tests del ejecutor también. Lints bien.
- Hook Stop nuevo, con el arreglo: solución inválida, rechazada (65 s); solver peor, pasa (83 s), como se aprobó, porque la calidad la mira el guardián; cambio sin efecto, pasa (89 s), con los tests de los cinco crates del juez.
- Encargo para la sesión del juez: experiment/aprobados/2026-12-24-7.2-a4a-prompt-juez-2.md. Lo lanza Edu. Después: repetir los tests en Linux con el juez.patch final y dar a Edu las órdenes de aplicación y subida.
- 14:05, Edu avisa: «juez corregido». El juez.patch definitivo solo añade el arreglo de `guion`. En Linux: 0 fallos en 50 tandas, lints bien y los cinco crates del juez pasan. Copiado a experiment/aprobados/ (sustituye al del 24).
- El ensayo de la subida en el Mac, contra un compartido de mentira, lo bloquea el modo automático; no se rodea. Queda SIN PROBAR en macOS el recorrido completo (en Linux pasó el 24). Órdenes para Edu, con comprobaciones antes de subir: experiment/aprobados/2026-12-24-7.2-a4a-ordenes.md. SIN EJECUTAR.
- 14:18, Edu: «subido. También he subido main a GitHub (ac8aef0)». Comprobado: el árbol de ac8aef0 es exactamente 25cc810 + protegidos.patch + juez.patch; el compartido está en ac8aef0; guardián nuevo instalado e idéntico; caché de 42153a8 y ac8aef0 con 2000 filas, 3 semillas y ninguna inválida; sumas iguales en macOS y Linux (22367 y 21395). CI de ac8aef0 en verde (6 min); las tres anteriores, en rojo a los 15 min. A4a queda aplicada.
- Vuelta vigilada 1 de un solo dueño (agente 1, desde ac8aef0): 1076 s, 24 turnos, 0,8112 USD, 1 tarea cerrada, 0 push rechazados, 0 intervenciones. Commits 890f429, 3f36558 y acb03e5. Búsqueda propia (destruir y reconstruir con rectángulos libres máximos): libre-fija 22367 → 21751, libre-90 21395 → 21013; CPU de las dos variantes, 46,8 → 18,2 s.
- Comprobado por el orquestador: diff leído entero (solo free.rs, free/rects.rs, su test, PROGRESS.md e intentos/1.md; sin datos del benchmark, hilos ni entropía); no abrió los validadores; con las semillas 101, 102 y 103, −610 y −379, ningún par empeora; pedidos de 1000 a 100 000 piezas dentro del límite a 1 y 10 s; tests en el Mac, bien. Menor: quedan ramas inalcanzables en los `match` de free.rs (modo, orden y regla), para limpieza.
- Hueco del prompt: solo deja lanzar la medida completa a 1 s si la no regresión (2000 iteraciones) ya cumple los umbrales, pero a 1 s caben muchas más iteraciones. Lo avisa el propio agente en PROGRESS.md. Medida completa lanzada por el orquestador a las 14:39.
- Medida completa a 1 s de acb03e5 (orquestador, contenedor 1, las dos variantes a la vez, 5 min): libre-fija 500/500, óptimo 0,06 % y 36/38 (umbral 0,35 % y 30/38), mejor conocida 0,18 % y 9/12 (0,60 % y 6/12); libre-90 500/500, 16,81 % (18,03 %). Sin AVISO. La parte del dueño 1 cumple todos sus umbrales; el veredicto es del juez oficial. Con esto, la comparación de uno frente a dos dueños que pide la puerta puede quedarse sin trabajo que repartir: se pregunta a Edu.
- Parada: Edu elige «Solo el dueño 2» y «Cambiarlo» (prompt de la medida completa). Respuestas en experiment/aprobados/2026-12-24-7.2-aprobado.md. Pendiente, con destino por proponer a Edu antes del cierre: dónde se mide la puerta de uno frente a dos agentes.
- 15:28, Edu: «subido» (8f82176, solo documentos). Vuelta vigilada 1 del dueño 2 (agente 2, desde 8f82176): 3043 s, 25 turnos, 0,7594 USD, 1 tarea cerrada, 0 push rechazados, 0 intervenciones; de ese tiempo, 10 min son la medida completa. Commits 1d3f276, 21924d2, 6f616b4 y 063fbfd. Destruir y reconstruir sobre los estantes (guillotine2/ruin.rs): g2-fija 22367 → 22171, g2-90 21395 → 21218, con un tercio de la CPU. Medida completa del agente a 1 s: g2-fija, relajada 2,25 % (umbral 2,47 %); g2-90, 17,48 % (20,09 %); 500/500 en las dos, sin AVISO. Se marca «terminada» y crea STOP.
- Comprobado por el orquestador: diff leído entero (solo guillotine2.rs, guillotine2/ruin.rs, su test, PROGRESS.md e intentos/2.md); ninguna orden del agente toca los validadores; semillas 404, 505 y 606: −198 y −205, corte libre igual, 0 inválidas; tests en el Mac, bien. Con 100 000 piezas grandes se pasa del límite 20 ms (1 s) y 27 ms (10 s), dentro del margen del juez.
- Riesgo que avisa el agente: ajustó parámetros con unas 70 regresiones sobre las 500 instancias. Si hay sobreajuste, lo dirá el conjunto de control del juez oficial (8.1).
- Petición del dueño 2 a «común»: borrar search.rs. Lanzarla exige el sí de Edu.
- La capa 2 es la última de la v1 (SPEC.md §3): sin más trabajo del solver, la puerta de uno frente a dos no se puede medir en la v1. Sin dueño ni paso: la salida SVG (SPEC.md §1.2).
- Medida completa a 1 s de 063fbfd, repetida por el orquestador (6 min, las dos variantes a la vez): g2-fija 500/500, relajada 2,27 % (umbral 2,47 %); g2-90 500/500, 17,48 % (20,09 %). Sin AVISO. Los dos dueños cumplen todos sus umbrales a 1 s; el veredicto es del juez oficial.
- La otra sesión encuentra un defecto que el orquestador no vio: en `recreate` (guillotine2/ruin.rs), `late` no se conserva y, agotado el tiempo, solo se salta una pieza de cada 256. Comprobado. Con el arreglo que propone, las soluciones con 2000 iteraciones y 3 semillas son idénticas y los tiempos no cambian (seis pedidos de 100 000 piezas, 3 semillas a 1 s: 1003 ms como mucho sin él y 1009 con él), así que no explica los 20–27 ms medidos con otras pruebas a la vez.
- Parada: Edu elige «Lanzarla» (limpieza), «Asesor y luego agente» (SVG) y «Cerrar sin medir» (puerta). Respuestas en experiment/aprobados/2026-12-24-7.2-aprobado.md. Lanzado `asesor` con la salida SVG del CLI.
- Edu pide comprobar O9 y O6 (SPEC.md §5). Confirmado que faltan: crates/cli no tiene tests de integración (solo tres unitarios en format.rs) y ci.yml ejecuta los tests en ubuntu-24.04 y macos-26 sin comparar hashes. Añadidos al encargo del `asesor`, con un repaso de O1 a O14. Destino obligatorio: antes del juez oficial (8.1).
- Edu: «subido» (0cd70b7). 16:35, lanzada la vuelta de limpieza del rol común (contenedor 10).
- `asesor` (SVG, O6, O9 y repaso de O1 a O14): opción voluntaria `--svg`, código en crates/cli, una sola petición a «común», parche de ci.yml (Linux arm64 y comparación de hashes) y texto para 8.1; nada en SPEC.md ni en judge/. Faltan O6, O10, y parte de O1, O9 y O14; O8, sin comprobar. 226 k tokens, 60 herramientas, 4,1 min. Literal en experiment/aprobados/2026-12-25-7.2-svg-asesor.md. SIN APROBAR.
- Comprobado: los textos de «antes» aparecen literales; la comparación de hashes da 0 con tres iguales y 1 si uno difiere o falta. Sin probar: el ejecutor ubuntu-24.04-arm.
- Vuelta de limpieza del rol común (agente 10, desde 0cd70b7): 290 s, 11 turnos, 0,3037 USD, 0 push rechazados. Commits b67f8d2 y 496764f: borrado search.rs (y `place` de shelf.rs) y corregido `late`. Diff leído entero.
- Parada: Edu aprueba la salida SVG con los tests de la CLI, la comparación de hashes en la CI y el texto de 8.1, y decide hacer los casos a mano de corte libre (O8). Aplicados el texto de 8.1 y la petición de PROGRESS.md. Lanzado `asesor` con los casos de O8.
- 16:49, el hook Stop del orquestador falla en 7 tests de judge/ejecutor. Causa: dos ejecuciones de los tests a la vez (procesos 81862 y 81880, con carpetas de log del mismo segundo) en judge/ejecutor/target/tmp, que es compartida; los contadores salen al doble. Lo más probable es que la otra fuera el hook de otra sesión de Claude abierta en esta carpeta; no se ha visto cuál. En solitario, 32 de 32 tres veces; judge/ no ha cambiado desde ac8aef0. Los agentes no se ven afectados: un clon por contenedor.
- Pista para los fallos por tiempo del Mac (24 de diciembre, 16:13): otra ejecución a la vez también los explicaría, sobre todo los 4 tests que fallaron juntos. Sin demostrar. No explica los de los contenedores. Pendiente, con la causa de 8.1: que stop.sh no deje correr dos veces a la vez en la misma carpeta (archivo protegido; lo aplica Edu).
- Edu: «subido» (f6540f9, comprobado). Lanzada la vuelta del rol común con el SVG y los tests de la CLI (contenedor 10).
- `asesor` (casos a mano de O8): 13 casos, 10 de corte libre y 3 de guillotina (añadidos por él), en judge/casos/a-mano/, con un test en judge/ejecutor/tests/ y el prompt de la sesión del juez; ninguna regla cambia. Propone no repetir el atacante (3.6), que es una desviación de 3.10. 210 k tokens, 47 herramientas, 4,9 min. Literal en experiment/aprobados/2026-12-25-7.2-o8-asesor.md. SIN APROBAR.
- Comprobado con un programa propio, sin usar los validadores: los 13 veredictos coinciden, cada caso inválido incumple una sola regla, y cantidades y aprovechamiento cuadran. Falta que Edu compruebe las cuentas a mano (lo pide SPEC.md O8).
- Vuelta del rol común, SVG y tests de la CLI (agente 10, desde f6540f9): 390 s, 25 turnos, 0,6239 USD, 0 push rechazados. Commits aec966d y 35950fa. Diff leído entero; core/src y lo protegido, intactos.
- Comprobado: tests en un clon limpio del Mac y en el contenedor; no regresión 6000/6000 y soluciones idénticas a las de 496764f; el test falla (4 de 5) al quitar una pieza y al sumar 1 a su y; 24 archivos (12 soluciones y 12 SVG) con el mismo hash en macOS arm64 y Linux arm64; en diez pedidos, las posiciones coinciden con las del dibujante del juez (en los cinco de CLASS, tras descontar su escala de ×10; la primera comparación, sin descontarla, los daba por distintos). Ninguna orden del agente leyó los validadores ni el svg.rs del juez.
- Revisión visual de O10 preparada en target/revision-O10/index.html (pendiente de Edu). Parche de la CI (O6) en experiment/aprobados/2026-12-25-7.2-ci-o6.patch: se aplica limpio y su bloque de hashes funciona en el Mac; lo aplica Edu. Sin probar: ubuntu-24.04-arm.
- La espera de stop.sh cuando hay otro en marcha no va con este parche: queda para 8.1, con la causa de los fallos por tiempo.
- Parada: Edu da por buenos los diez dibujos (O10), aplica el parche de la CI (commit propio, comprobado: idéntico a lo aprobado) y aprueba los 13 casos de O8 tras comprobar las cuentas. Excepción aceptada a 3.10: se repite la comparación de validadores (3.5), pero no el ataque (3.6), porque no cambian ni las reglas ni los validadores. R14 se queda como está.
- Edu: «juez listo». Sesión del juez de O8 (lanzada por Edu en ../retall-juez-o8): 13 de 13 casos con el veredicto esperado en los dos validadores. Parche e informe en experiment/aprobados/2026-12-25-7.2-o8-juez.patch y -informe.md.
- Comprobado en clones limpios: el parche solo añade judge/casos/a-mano/ (17 archivos, idénticos a los aprobados) y judge/ejecutor/tests/casos_a_mano.rs; fmt, clippy y tests pasan; `comparar-validadores.sh 10000 1` y `10000 2`: 0 desacuerdos, 0 avisos, ningún código ausente. Lo aplica Edu.
- Petición de Edu para la v1.1, sin hacerla ahora: a igual número de planchas, elegir la solución que deje el sobrante más aprovechable (un rectángulo grande, mejor en una sola plancha, en vez de varios huecos sueltos). La vio al revisar los dibujos de O10. Va en las decisiones del cierre de 7.2.
- Lanzado `asesor` con los textos del cierre: mejora de la v1.1, puerta no medida, mejoras del método, pendientes con destino y orden de 8.1 y 8.2.
- Edu aplica el parche de los casos de O8 (f07d933; solo cambia judge/, comprobado) y lo está subiendo.
- `asesor` (cierre): A19 en SPEC.md para la mejora del sobrante, puerta «no medida», cuatro mejoras del método con su línea de la bitácora, 8.2 antes del juez oficial y destino de todo lo abierto. 205 k tokens, 59 herramientas, 3,7 min. Literal en experiment/aprobados/2026-12-25-7.2-cierre-asesor.md; parches en -cierre-documentos.patch y -cierre-protegidos.patch. SIN APROBAR.
- Comprobado: todos los textos de «antes» aparecen una vez y los dos parches se aplican; R2, R11 y R23 deciden A12 y A13; las ramas de free.rs son inalcanzables de verdad.
- O14: pasadas a experiment/sesiones.jsonl las seis sesiones de 7.2 (agentes 10, 10, 1, 2, 10 y 10), con 0 intervenciones durante cada una; sin avisos. En total, 3,38 USD.
- Edu: «subido» (f07d933 en el compartido, comprobado).
- Parada de cierre: Edu aprueba A19, A12, A13 y la lista de agentes de la CI (lo aplica elle), los textos del método y los de los agentes (aplicados: 1aa8142 y e6107c8). `/usage` de 6.4, 7.1 y 7.2: pendiente.
- Antes de GitHub (HARNESS.md), desde origin/main 8f82176: en lo protegido solo cambian ci.yml (7773914) y los casos de O8 (f07d933), los dos de Edu y aprobados. Transcripciones de los contenedores 1, 2 y 10: ninguna orden de los agentes leyó los validadores; las cuatro menciones son las pruebas de permisos del 24 de diciembre, autorizadas por Edu.
- Puerta de 7.2: NO MEDIDA. Los dueños acabaron la capa en una vuelta cada uno (18 y 51 min), así que no hubo días con uno y con dos agentes que comparar. Datos: 6 vueltas, 3,38 USD, 0 push rechazados. Se vuelve a un agente; la medida pasa a la v1.1.
- 18:53, el Mac deja de arrancar programas recién compilados (syspolicyd al 100 %); mi medición y las pruebas del hook se quedan congeladas. Edu reinicia el servicio (19:06). Cierro solo mis procesos. Causa sin demostrar; compilar y copiar muchos ejecutables nuevos encaja.
- Semillas 101, 102 y 103, repetidas en el contenedor 10 (origin/main 8f82176 frente a f07d933): libre +0 y +0; g2-fija −192, g2-90 −171; 0 inválidas. Lo ganado no es suerte. RESULTADO OK.
- Fallo intermitente de crates/cli/tests/cli.rs, avisado por la otra sesión: REPRODUCIDO con un programa mínimo en el Mac. `cargo run` cambia el ejecutable en cada llamada (inodo distinto cada vez); en 10 tandas de 4 a la vez, 5 fallos con código 137 y sin salida; ejecutándolo directamente, 0 de 40. La orden `cargo run` la pedía la petición (texto del Asesor) y no lo vi al revisarla. Afectaría también a macos-26 en la CI: no se sube a GitHub hasta corregirlo. Falta: petición a «común», con aprobación de Edu.
- Parada: Edu aprueba el arreglo de los tests de la CLI, sin free.rs. Petición en PROGRESS.md. Falta: que aplique cierre-protegidos.patch y suba al compartido.
- 19:17–19:19, el hook Stop del orquestador falla cuatro veces seguidas. Las dos primeras, por el fallo intermitente de tests/cli.rs (validator-b sin salida). Las dos siguientes, por coincidir con otra ejecución en judge/ejecutor/target/tmp (procesos 6655 y 7734; 18785 y 18778). Si fallan las dos sesiones, se relanzan juntas y vuelven a chocar. El arreglo de stop.sh sigue previsto para 8.1; propuesto a Edu adelantarlo.
- Edu aplica cierre-protegidos.patch (3a8547e, idéntico a lo aprobado) y sube.
- Vuelta del rol común, tests de la CLI (agente 10, desde 3a8547e): 309 s, 12 turnos, 0,2738 USD, 0 push rechazados. Commits 7c8ec2d y 7355f01. Diff leído entero: compila cada validador una vez y llama a su ejecutable; las comprobaciones no cambian; motor y archivos protegidos, intactos. En el Mac, 12 de 12 repeticiones bien en una copia limpia. El agente crea STOP porque la única petición que queda (free.rs) espera a 8.2.
- Total de 7.2: 7 vueltas, 3,65 USD. Las siete están en experiment/sesiones.jsonl.
- Falta para cerrar 7.2: que Edu suba al compartido y a GitHub, y ver la CI en verde (estrena ubuntu-24.04-arm y la comparación de hashes de O6).
