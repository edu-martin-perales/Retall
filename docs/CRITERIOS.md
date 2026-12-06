# Criterios C1–C16

Los aplican la skill `especificar-proyecto`, el Asesor y la segunda opinión en cada decisión. La skill lleva una copia literal en su `CRITERIOS.md`.

1. **C1 · Alcance mínimo.** La v1 es el subconjunto más pequeño con juez objetivo y valor real. El resto va a versiones posteriores o a «Fuera de alcance»; nada se descarta en silencio. *(Base: Anthropic, harnesses de larga duración)*
2. **C2 · Versiones, no fases.** `SPEC.md` habla de versiones (v1, v1.1, v2) para no confundirlas con los bloques del método.
3. **C3 · Solo alto nivel.** Objetivos y restricciones, nunca pasos de implementación. *(Base: Carlini; Anthropic, diseño de harness)*
4. **C4 · Juez en cuatro niveles.** Validez 100 % como requisito duro, métrica principal de capacidad, métrica secundaria y no regresión. Antes de fijar una métrica frente a referencias externas, se comprueba que las fuentes publican valores con la granularidad que exige (por instancia o por grupo), para qué variantes y con qué definición; si no, la métrica se redefine en ese momento. *(Base: Anthropic, evals)*
5. **C5 · Métricas sin puntos ciegos.** Los agregados se desglosan por clase. Cada referencia lleva su tipo (óptimo demostrado, mejor conocido, cota inferior) y su fuente, y cada tipo tiene su propia cifra; nunca se suman tipos distintos. Pregunta obligatoria: «¿cómo podría un agente mejorar la cifra sin mejorar el resultado real?». *(Base: Carlini)*
6. **C6 · Presupuesto y reproducibilidad.** Límite de tiempo o iteraciones por caso, hilos, semilla fija y máquina de referencia. La no regresión usa un presupuesto de iteraciones, que no depende de la carga de la máquina.
7. **C7 · Dos jueces.** Uno oficial y completo; otro rápido con una muestra fija por agente, distinta entre agentes; y la no regresión completa, periódica, para detectar el sobreajuste a la muestra. *(Base: Carlini)*
8. **C8 · Umbrales calibrados.** Se fijan después de medir una línea base sencilla; hasta entonces, son una cuestión abierta. *(Base: Anthropic, evals)*
9. **C9 · Realismo del dominio.** Pregunta obligatoria: «¿qué haría fallar en el mundo real una salida que el juez acepta?». Cada respuesta es una regla del validador, configurable y con un valor neutro por defecto si los benchmarks no la usan.
10. **C10 · Respuestas por versión.** Si la respuesta depende de la versión, se responde por versión.
11. **C11 · Juez independiente.** El validador lo escribe una sesión sin acceso a lo juzgado, lee solo la salida y no comparte código con ello. Se verifica con dos implementaciones, un atacante y revisión humana por muestreo. Las referencias salen de fuentes externas y las cotas las calcula el juez, nunca los agentes. *(Base: Carlini; Anthropic, evals)*
12. **C12 · Lo crítico se impone.** Toda regla sin excepciones (juez congelado, dependencias, no regresión) se aplica con hooks, reglas `deny`, CI o `pre-receive`, no solo por escrito. *(Base: Claude Code, buenas prácticas)*
13. **C13 · Modelo exacto.** Representación sin tolerancias cuando sea posible (enteros en una unidad declarada), tipos fuertes para cada magnitud y aritmética sin desbordamientos silenciosos. *(Base: Microsoft, guías de Rust para IA)*
14. **C14 · Dependencias.** Lista blanca cerrada, comprobada automáticamente. Prohibidas las que ya resuelven el problema central. Compatibles con todas las plataformas objetivo. Versiones fijadas con el archivo de bloqueo.
15. **C15 · Datos y red.** Datos versionados con fuente, licencia y checksum; los no redistribuibles, por script de descarga. Sin red salvo el registro de paquetes. Los agentes ven valores de referencia, nunca soluciones publicadas. *(Base: Carlini)*
16. **C16 · Plataformas y medición.** La plataforma del contenedor de agentes y de la CI también es objetivo; el juez oficial solo corre en la máquina de referencia. Cada sesión deja coste, tiempo y resultados en la bitácora.
