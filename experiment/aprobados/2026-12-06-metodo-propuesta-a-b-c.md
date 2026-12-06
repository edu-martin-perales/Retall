# Propuesta de mejoras del método (a), (b) y (c) — aprobada

Pedidas por Edu el 6/12/2026. Cada cambio se aplica en `docs/METODO.md` (texto vivo y copias literales del Anexo C) y en los archivos del proyecto que copian el Anexo C (`.claude/skills/orquestar/SKILL.md`, `.claude/agents/asesor.md`, `.claude/agents/segunda-opinion.md`).

## (a) Criterios en docs/CRITERIOS.md

**a0. Nuevo archivo `docs/CRITERIOS.md`:**

> `# Criterios C1–C16`
>
> Los aplican la skill `especificar-proyecto`, el Asesor y la segunda opinión en cada decisión. La skill lleva una copia literal en su `CRITERIOS.md`.
>
> (Los 16 criterios, copiados literalmente del Anexo A actual.)

**a1. METODO, Anexo A.** Sustituye la sección entera (desde «## Anexo A · Criterios C1–C16» hasta antes de «## Anexo B») por:

> ## Anexo A · Criterios C1–C16
>
> Están en `docs/CRITERIOS.md`, un archivo aparte que acompaña a este documento. Así el Asesor y la segunda opinión leen solo los criterios. La skill `especificar-proyecto` lleva una copia literal en su `CRITERIOS.md`.

**a2. METODO, «Convenciones de ejecución».**
- Antes: «Cuando cambie este documento, adjunta el nuevo export en el chat del Asesor. Si cambia el Anexo A, cópialo también en `CRITERIOS.md` de la skill (1.1).»
- Después: «Cuando cambie este documento, adjunta el nuevo export en el chat del Asesor. Si cambia `docs/CRITERIOS.md`, adjúntalo también y cópialo en `CRITERIOS.md` de la skill (1.1).»

**a3. METODO, «Antes de empezar».**
- Antes: «Exporta este documento a Markdown: es el archivo que adjuntarás al Asesor.»
- Después: «Exporta este documento a Markdown y guarda con él `docs/CRITERIOS.md`: son los dos archivos que adjuntarás al Asesor.»

**a4. METODO, bloque 0, paso 2.**
- Antes: «2. Adjunta este documento exportado en Markdown.»
- Después: «2. Adjunta este documento exportado en Markdown y `docs/CRITERIOS.md`.»

**a5. METODO, bloque 0, prompt del Asesor.**
- Antes: «aplicando los criterios C1–C16 del Anexo A,»
- Después: «aplicando los criterios C1–C16 de CRITERIOS.md,»

**a6. METODO, 1.1.**
- Antes: «- `CRITERIOS.md`: copia literal del Anexo A de este documento.»
- Después: «- `CRITERIOS.md`: copia literal de `docs/CRITERIOS.md`.»

**a7. METODO, 8.5, tabla.**
- Antes: «Un criterio nuevo en `CRITERIOS.md` de la skill y en el Anexo A»
- Después: «Un criterio nuevo en `docs/CRITERIOS.md` y en `CRITERIOS.md` de la skill»

**a8. METODO, «Modo orquestador», «Instalar», paso 1.** Añade al final del paso:
> Copia también `docs/CRITERIOS.md`.

**a9. SKILL, «Al empezar», punto 1** (también en la copia del Anexo C):
- Antes: «Lee docs/METODO.md («Cómo funciona», «Modo orquestador», el Anexo A y los pasos pedidos) y SPEC.md.»
- Después: «Lee docs/METODO.md («Cómo funciona», «Modo orquestador» y los pasos pedidos) y SPEC.md.»
- Motivo: el orquestador no aplica criterios; delega en el asesor.

**a10. asesor.md, punto 2** (también en la copia del Anexo C):
- Antes: «2. Lee el Anexo A de docs/METODO.md y aplica los criterios C1–C16, citándolos por número.»
- Después: «2. Lee docs/CRITERIOS.md y aplica los criterios C1–C16, citándolos por número. De docs/METODO.md lee solo lo que te indiquen.»

**a11. segunda-opinion.md, punto 2** (también en la copia del Anexo C):
- Antes: «los criterios C1–C16 del Anexo A de docs/METODO.md.»
- Después: «los criterios C1–C16 de docs/CRITERIOS.md.»

## (b) Lo aprobado, literal en experiment/, y un paso que se puede retomar

**b1. SKILL, «Paradas humanas».** Añade después de «Todo lo demás lo haces sin preguntar.»:

> Después de cada respuesta, guarda en `experiment/aprobados/<fecha>-<paso>-<tema>.md` la pregunta, la respuesta y el texto literal de lo aprobado (lo que se va a aplicar, no un resumen). Apunta en la bitácora su ruta y lo que falta del paso. Nunca dejes un texto aprobado solo en la conversación ni en una carpeta temporal: una sesión limpia (`/clear` y `/orquestar <paso>`) debe poder retomar el paso leyendo solo la bitácora y esos archivos.

**b2. SKILL, «Al empezar», punto 2.**
- Antes: «2. Lee el final de experiment/orquestador.md. Si un paso quedó «a medias», retómalo desde donde se quedó.»
- Después: «2. Lee el final de experiment/orquestador.md. Si un paso quedó «a medias», retómalo desde donde se quedó, con los textos de experiment/aprobados/ que cite la bitácora. No vuelvas a preguntar lo que ya está aprobado.»

**b3. SKILL, «Límite de uso o de contexto».**
- Antes: «Si llega el límite de uso o el contexto se llena, apunta el paso como «a medias» en el log, con lo que falta, y para.»
- Después: «Si llega el límite de uso o el contexto se llena, apunta el paso como «a medias» en la bitácora, con lo que falta y las rutas de lo aprobado en experiment/aprobados/, y para.»

**b4. METODO, «Modo orquestador», «Qué cambia…», viñeta «Bitácora».**
- Antes: «- **Bitácora.** Cada paso queda en `experiment/orquestador.md`, con tus intervenciones. Es un dato del experimento.»
- Después: «- **Bitácora.** Cada paso queda en `experiment/orquestador.md`, con tus intervenciones, y cada texto que apruebas, literal, en `experiment/aprobados/`. Es un dato del experimento y permite retomar un paso en una sesión limpia.»

**b5. METODO, «Modo orquestador», «Instalar», paso 2.**
- Antes: «2. Crea `experiment/orquestador.md`.»
- Después: «2. Crea `experiment/orquestador.md` y la carpeta `experiment/aprobados/`.»

## (c) Una entrada de bitácora completa por paso

**c1. SKILL, «Al empezar».** Añade un punto 5:

> 5. Al empezar cada paso, abre su entrada en experiment/orquestador.md con la hora de inicio (`date`).

**c2. SKILL, «Al cerrar cada paso», punto 3.**
- Antes: «3. Añade a experiment/orquestador.md una entrada `## <fecha y hora> · <paso>` con viñetas: subagentes y sesiones lanzados, resultado de la puerta, paradas humanas (qué preguntaste y qué te respondieron), cambios al método y commit.»
- Después: «3. Completa la entrada del paso en experiment/orquestador.md con viñetas: inicio y fin (`date`); cada subagente o sesión lanzados (tipo, para qué, resultado, y tokens y duración de su aviso de fin); cada parada humana (motivo, qué preguntaste, qué te respondieron y su ruta en experiment/aprobados/); resultado de la puerta; cambios al método; commits; y consumo de `/usage`. Tú no puedes ejecutar `/usage`: pide la cifra a la persona en la última parada del paso o, si no la hubo, en una pregunta propia. Si no la da, anota «pendiente».»

**Nota.** El resto de copias del Anexo C (SKILL, asesor y segunda-opinion) se actualizan con el mismo texto que los archivos del proyecto.

## Respuesta de Edu

Pregunta (6/12/2026): «¿Qué aplico?», con las opciones (a), (b) y (c), de selección múltiple. Respuesta: (a), (b) y (c), todas.
