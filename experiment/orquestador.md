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
