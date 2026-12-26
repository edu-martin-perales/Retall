# Método de desarrollo con equipos de agentes (estilo Carlini)

Dec 4, 2026 · @Edu

Método para construir software con agentes de IA que trabajan solos, medidos por un juez objetivo. Se ejecuta bloque a bloque: cada bloque dice **quién** actúa, **qué pegar**, **qué produce** y qué **puerta** hay que pasar para seguir. Sirve para cualquier proyecto con un juez objetivo (tests, benchmarks u oráculo).

## Cómo funciona

**Roles**

| Rol | Quién | Qué hace |
| --- | --- | --- |
| Tú | Persona | Decide, aprueba y pasa las puertas. Nada más. |
| Asesor | Cualquier chat de IA (Claude, etc.) con el prompt del bloque 0 | Resuelve dudas, recomienda en cada decisión y revisa documentos. |
| Constructor | Claude Code en la terminal (CLI), sesión interactiva. En la app de escritorio el LSP puede no encontrar las herramientas del lenguaje | Construye el entorno, el juez y el harness. |
| Agentes | Claude Code en bucle (`claude -p`) dentro de un contenedor | Desarrollan el producto sin supervisión. |

**Archivos que llevan el estado.** Ninguna sesión recuerda nada; todo vive en el repositorio.

| Archivo | Contenido | Lo escribe |
| --- | --- | --- |
| `SPEC.md` | Qué se construye y cómo se juzga | Constructor (entrevista), lo apruebas tú |
| `judge/` | Reglas, validadores, datos de referencia y ejecutor del juez | Constructor en sesiones aisladas; luego se congela |
| `CLAUDE.md` | Comandos y convenciones | Constructor |
| `AGENT_PROMPT.md` | Instrucciones de cada vuelta del bucle | Constructor |
| `PROGRESS.md`, `current_tasks/` | Estado del trabajo y tareas reclamadas | Agentes |
| `experiment/sesiones.jsonl` | Bitácora: coste, tiempo, resultados | Automática |

**Mapa de bloques**

| Bloque | Ejecuta | Produce | Puerta |
| --- | --- | --- | --- |
| 0 · Asesor | Tú, una vez | Chat asesor listo | Responde con el formato pedido |
| 1 · Especificar | Constructor + Asesor | `SPEC.md` aprobado | Revisión independiente sin huecos |
| 2 · Entorno | Constructor | Hooks, lints, plugin, `CLAUDE.md` | El hook `Stop` bloquea un error |
| 3 · Juez | Constructor en sesiones aisladas | `judge/` verificado y congelado | 0 desacuerdos, atacante sin éxito |
| 4 · Contenedor | Constructor | `.devcontainer/` | `claude -p` responde dentro |
| 5 · Harness | Constructor | Bucle, prompt, `pre-receive`, bitácora | Una vuelta manual completa |
| 6 · Piloto | Tú + 1 agente | Datos frente a línea base | Varias tareas sin intervención |
| 7 · Paralelo | 2–3 agentes | Ritmo mayor sin regresiones | Más tareas, mismas regresiones |
| 8 · Cierre | Tú + Constructor | Informe de versión y método mejorado | Juez oficial cumple `SPEC.md` |

**Regla de uso.** Si en cualquier bloque no sabes qué responder o qué significa algo, copia la pregunta literal (con sus opciones) en el chat del Asesor. No respondas a ciegas.

**Convenciones de ejecución.**

- Bloques `bash`: en la terminal normal (el indicador acaba en `%`). Bloques `text`: se pegan en Claude Code (el indicador es `❯`) o en el chat del Asesor, según diga el paso.
- Un prompt por mensaje. Espera su respuesta y revisa el diff antes de enviar el siguiente.
- Cada paso numerado empieza en una sesión nueva de Claude Code (`/exit` y `claude`, o `/clear`).
- Tras cualquier cambio en `SPEC.md`, pide: *«busca en SPEC.md referencias que este cambio haya dejado desfasadas o contradictorias y corrígelas»*.
- Cada cambio de este documento se vuelve a exportar a `docs/METODO.md` del proyecto, con un commit.
- Cuando cambie este documento, adjunta el nuevo export en el chat del Asesor. Si cambia `docs/CRITERIOS.md`, adjúntalo también y cópialo en `CRITERIOS.md` de la skill (1.1).
- Al cerrar un paso, marca como resueltas en `SPEC.md` las cuestiones abiertas cuyo «antes de» sea ese paso, con dónde quedan resueltas.
- Antes de cerrar un bloque, los tests de macOS se pasan en el Mac de Edu, en un clon limpio del commit que se cierra, y se anota el resultado. No se espera a que GitHub asigne una máquina macOS; pero si su CI llega a ejecutarse y falla, se trata como un fallo real.
- Si Claude Code te propone un siguiente paso o un comando distinto del método, sigue el método. Si dudas, pégale ambas cosas al Asesor.
- Para seguir el proyecto en otro ordenador: todo el estado vive en git salvo los datos y las fuentes no redistribuibles y la configuración local. Deja un script de preparación y una guía en el repositorio (en `retall`: `herramientas/preparar-mac.sh` y `docs/CAMBIAR-DE-MAC.md`) y no trabajes en dos ordenadores a la vez.

**Antes de empezar.** Exporta este documento a Markdown y guarda con él `docs/CRITERIOS.md`: son los dos archivos que adjuntarás al Asesor.

## Modo orquestador

Opcional, desde cualquier paso posterior al bloque 2. Un Claude Code «orquestador» hace por ti el trabajo de mensajero entre el Asesor y el Constructor. Lanza cada prompt del método en un subagente nuevo, o en `claude -p` cuando el paso exige otra carpeta. Además ejecuta las comprobaciones, hace los commits y solo te para para lo que es tuyo.

**Qué sigue en tus manos.**

- Aprobar cambios en `SPEC.md`, las reglas, el formato o las métricas.
- Los pasos que el método te asigna: revisión visual, token, conseguir un artículo.
- Lo irreversible: push, borrar fuera de `target/`, instalar software.
- Cada cambio al método.

El orquestador te lo pregunta en la misma terminal.

**Instalar (una vez por proyecto).**

1. Copia en el proyecto los cuatro archivos del Anexo C: `.claude/skills/orquestar/SKILL.md`, `.claude/agents/asesor.md`, `.claude/agents/segunda-opinion.md` y `.claude/agents/constructor.md`. Copia también `docs/CRITERIOS.md`.
2. Crea `experiment/orquestador.md` y la carpeta `experiment/aprobados/`.
3. Añade a `.claude/settings.json` estas claves, sumándolas a las listas que ya tenga.
4. Haz commit.

```json
"env": { "BASH_DEFAULT_TIMEOUT_MS": "600000", "BASH_MAX_TIMEOUT_MS": "3600000" },
"permissions": {
  "allow": ["Bash(cargo *)", "Bash(git status*)", "Bash(git diff*)", "Bash(git log*)", "Bash(git show*)", "Bash(git add *)", "Bash(git commit *)", "Bash(judge/*)"]
}
```

Pon `"permissions": { "deny": ["Bash(git push*)"] }` en `.claude/settings.local.json`, que no está en git: las reglas deny valen también con `--dangerously-skip-permissions`, y en `settings.json` impedirían a los agentes del bloque 5 subir su trabajo.

**Arrancar.** En la terminal, en la carpeta del proyecto:

```bash
claude --permission-mode auto
```

Y en Claude Code, con el paso o el rango que toque:

```text
/orquestar 3.7-3.10
```

Si se para por el límite de uso, vuelve a lanzar la misma orden más tarde: retoma desde la bitácora.

**Qué cambia respecto al modo manual.**

- **Asesor y segunda opinión.** Son subagentes con contexto propio que leen los documentos del repositorio. El Asesor externo del bloque 0 queda para cuando quieras una opinión fuera de Claude Code.
- **Sesiones.** Cada «sesión nueva» del método es un subagente nuevo. Los pasos que exigen otra carpeta, como el 3.4, usan `claude -p` en ella. No tengas dos sesiones a la vez en la misma carpeta o el mismo clon: sus hooks `Stop` comparten los temporales de los tests y dan fallos falsos.
- **Bitácora.** Cada paso queda en `experiment/orquestador.md`, con tus intervenciones, y cada texto que apruebas, literal, en `experiment/aprobados/`. Es un dato del experimento y permite retomar un paso en una sesión limpia.
- **Mejora del método.** El orquestador propone el cambio exacto y, si lo apruebas, lo aplica a `docs/METODO.md`. Desde que uses este modo, la versión viva del método es `docs/METODO.md` del proyecto.

## Bloque 0 · Asesor

**Ejecuta:** tú, una vez por proyecto. **Produce:** un chat que sustituye a un experto que te acompañe.

1. Abre un chat nuevo en cualquier IA. Si puede buscar en la web, actívalo.
2. Adjunta este documento exportado en Markdown y `docs/CRITERIOS.md`.
3. Pega el texto siguiente, rellenando la primera línea.

```text
Proyecto: <nombre y una frase de qué es>. Lenguaje: <lenguaje>.

Actúa como asesor del método adjunto ("Método de desarrollo con agentes"). Yo lo ejecuto bloque a bloque con Claude Code; tú no programas: me ayudas a decidir y revisas.

Reglas:
1. Fuentes: usa solo información de primer nivel (documentación oficial de Claude Code, del lenguaje y de sus herramientas; artículos de ingeniería de Anthropic; guías oficiales como las de Microsoft para Rust). Si puedes buscar, verifica antes de afirmar. Marca cada afirmación como [Oficial], [Deducción] o [Adaptación]. Si no lo sabes, dilo.
2. Decisiones: cuando te pegue una pregunta con opciones, recomienda una (o una combinación, o una respuesta por versión) aplicando los criterios C1–C16 de CRITERIOS.md, cítalos por número, señala trampas que las opciones no mencionen y dame el texto literal para pegar.
3. Revisiones: cuando te pegue un documento o un log, revísalo contra el bloque en el que estoy y contra los criterios. Lista los problemas de más a menos grave, cada uno con la corrección exacta.
4. Límites: no diseñes la implementación. Protege la independencia del juez: nada de lo que juzga puede escribirlo, leerlo o modificarlo quien es juzgado. Avisa antes de cualquier paso irreversible.
5. Honestidad: no prometas resultados. Si una pieza del método no está verificada o no encaja con mi caso, dilo y propón cómo comprobarlo.
6. Formato: primero la recomendación; después el porqué en 5 viñetas como máximo; después el texto literal para pegar. Sin introducciones ni resúmenes.

Responde "Listo" y la lista de bloques del método.
```

**Puerta:** responde "Listo" y enumera los bloques 0 a 8.

**Uso posterior.** Cada vez, empieza el mensaje con `Bloque N:` y pega la pregunta, el documento o el log tal cual.

**Segunda opinión.** Cuando una respuesta del Asesor cambie `SPEC.md`, las métricas o las reglas del juez, no la apruebes con una sola opinión. Abre otro chat nuevo con el prompt de este bloque y el documento, y pégale la propuesta:

```text
Bloque N: otro asesor propone lo siguiente. Revísalo como si no lo hubieras escrito tú: verifica las afirmaciones marcadas como [Oficial], busca contradicciones con SPEC.md y con los criterios, y señala lo que aceptarías, lo que corregirías (con el texto exacto) y lo que falta por verificar.
<pega la propuesta y, si la cambia, SPEC.md>
```

Si los dos asesores coinciden, aprueba. Si discrepan, pega la crítica en el primer chat y pídele que la responda; decides tú con las dos respuestas delante.

## Bloque 1 · Especificar

**Ejecuta:** Constructor, con el Asesor para las dudas. **Produce:** `SPEC.md` aprobado y en git.

**1.1 · Instalar la skill (una sola vez, sirve para todos tus proyectos).** Crea `~/.claude/skills/especificar-proyecto/` con dos archivos:

- `CRITERIOS.md`: copia literal de `docs/CRITERIOS.md`.
- `SKILL.md`:

```markdown
---
name: especificar-proyecto
description: Entrevista al usuario y escribe SPEC.md aplicando los criterios del método.
disable-model-invocation: true
---
Objetivo: escribir SPEC.md, la definición de terminado del proyecto. No escribas código.

1. Lee CRITERIOS.md (en la carpeta de esta skill) y el contexto que te indique el usuario.
2. Entrevístale con preguntas de opción múltiple, por temas y en este orden: alcance y
   versiones; juez (validez, referencias, métricas, umbrales); presupuesto y
   reproducibilidad; modelo de datos y unidades; dependencias; red y datos; plataformas;
   tarea gigante; aplicación del juez (hooks, pre-receive, CI); bitácora.
3. En cada pregunta marca una opción recomendada y justifícala citando los criterios
   (C1-C16). Si la respuesta depende de la versión, ofrece una respuesta por versión.
4. Escribe SPEC.md con estas secciones: 1 objetivos, versiones, fuera de alcance y
   restricciones del modelo; 2 juez; 3 tarea gigante y partición; 4 entorno; 5 tabla
   objetivo -> verificación; 6 bitácora; 7 formatos; 8 cuestiones abiertas, cada una
   con "antes de".
5. Termina con la lista de cuestiones abiertas y los conflictos entre criterios que
   hayas resuelto y cómo.
```

**1.2 · Preparar el proyecto.** En la terminal:

```bash
mkdir -p <ruta>/<proyecto>/docs && cd <ruta>/<proyecto>
git init
cp <ruta-del-export>/METODO.md docs/METODO.md   # este documento exportado a Markdown
# copia también tu documento de contexto como contexto.md, si lo tienes
claude
```

**1.3 · Lanzar la entrevista.** En Claude Code:

```text
/especificar-proyecto El contexto del proyecto está en @contexto.md
```

Si no tienes contexto escrito, sustituye la línea por dos o tres frases sobre qué quieres construir y para quién.

**1.4 · Responder.** Si la opción recomendada te convence, márcala. Si dudas, copia la pregunta con sus opciones al Asesor (`Bloque 1:` + la pregunta) y pega lo que te devuelva.

**1.5 · Revisión independiente.** Cuando exista `SPEC.md`, en la misma sesión:

```text
Usa un subagente de solo lectura para revisar SPEC.md contra ~/.claude/skills/especificar-proyecto/CRITERIOS.md. Debe informar solo de huecos o contradicciones que impidan juzgar el proyecto de forma objetiva y reproducible, cada uno con la corrección exacta, y omitir el estilo. Después aplica las correcciones y enséñame el diff.
```

**1.6 · Segunda opinión.** Pega `SPEC.md` al Asesor con `Bloque 1: revisa este SPEC.md`. Lo que señale, pásaselo al Constructor tal cual.

**1.7 · Guardar.** `git add SPEC.md && git commit -m "SPEC v1"`

**Puerta:** la revisión de 1.5 no encuentra huecos, cada objetivo de `SPEC.md` tiene su verificación concreta, cada cuestión abierta tiene su "antes de" y `SPEC.md` está en git.

## Bloque 2 · Entorno de Claude Code

**Ejecuta:** tú (tres comandos) y el Constructor. **Produce:** repositorio con lints, hooks, plugin LSP, `CLAUDE.md` y CI. Las plantillas son para Rust; con otro lenguaje, pídele al Asesor su equivalente oficial.

**2.1 · Tú, en la terminal y en Claude Code:**

```bash
rustup component add rust-analyzer clippy rustfmt rust-src
```

```text
/plugin install rust-analyzer-lsp@claude-plugins-official
/plugin
```

En `/plugin`, apunta los plugins instalados que no sean de `claude-plugins-official`: se desactivarán en este proyecto.

**2.2 · Constructor.** Pega esto, añadiendo los plugins apuntados:

```text
Sigue el bloque 2 de @docs/METODO.md usando SPEC.md. No implementes lógica del producto.
1. Crea el workspace y los crates vacíos que define SPEC.md.
2. Lints: [workspace.lints] con unsafe_code = "forbid", clippy::all como warn (priority -1), unwrap_used y expect_used como warn; [lints] workspace = true en cada crate; clippy.toml con allow-unwrap-in-tests y allow-expect-in-tests.
3. Copia las plantillas de 2.3 en .claude/settings.json y .claude/hooks/stop.sh (ejecutable). Desactiva estos plugins de la comunidad en enabledPlugins: <lista>.
4. CLAUDE.md de menos de 30 líneas: solo comandos para compilar, probar y pasar lints, con --locked, convenciones de SPEC.md que no se deduzcan del código y la lista de lo que los agentes no deben tocar (judge/, judge-hooks/, SPEC.md, .claude/, CI, contenedor, toolchain y las secciones de lints y perfiles de Cargo.toml).
5. CI según SPEC.md (formato, clippy -D warnings, tests y los targets que pida).
6. .gitignore con target/ (sin barra inicial, para que cubra también los crates del juez) y .claude/settings.local.json.
Al terminar, ejecuta clippy y los tests y enséñame la salida.
```

**2.3 · Plantillas.**

`.claude/settings.json`:

```json
{
  "enabledPlugins": { "<plugin>@<marketplace>": false },
  "permissions": { "deny": ["Read(./.env)", "Read(./.env.*)"] },
  "hooks": {
    "PostToolUse": [
      { "matcher": "Edit|Write",
        "hooks": [{ "type": "command", "command": "cd \"$CLAUDE_PROJECT_DIR\" && cargo fmt --all 2>/dev/null; for m in judge/*/Cargo.toml; do [ -f \"$m\" ] && cargo fmt --manifest-path \"$m\" 2>/dev/null; done; exit 0" }] }
    ],
    "Stop": [
      { "hooks": [{ "type": "command", "command": "\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/stop.sh", "timeout": 3600 }] }
    ]
  }
}
```

`.claude/hooks/stop.sh` (solo verifica cuando hay cambios de Rust que aún no ha verificado; si algo falla, escribe una línea en stdout y en stderr y sale con `exit 2`, y Claude no puede terminar. Si el hook supera su `timeout` (600 s por defecto) o sale con 2 con stdout vacío y «No such file» o «can't open» en stderr, Claude Code no bloquea: por eso el `timeout` alto y la función `falla`):

```bash
#!/bin/bash
# Cada fallo escribe una línea en stdout y en stderr antes de exit 2: con stdout
# vacío y "No such file" o "can't open" en stderr, Claude Code no bloquea el Stop.
falla() { echo "stop.sh: falla $1" >&2; echo "stop.sh: falla $1 (detalle en stderr)"; exit 2; }
cd "$(git rev-parse --show-toplevel)" || exit 0
[ -f Cargo.toml ] || exit 0
fp=$( { git rev-parse HEAD 2>/dev/null
        git diff HEAD -- '*.rs' '*Cargo.toml' '*Cargo.lock'
        git ls-files -o --exclude-standard -z -- '*.rs' | xargs -0 cat 2>/dev/null
      } | git hash-object --stdin )
[ "$fp" = "$(cat .git/stop-ok 2>/dev/null)" ] && exit 0
cargo clippy --locked --all-targets --quiet -- -D warnings 1>&2 || falla clippy
cargo test --locked --quiet 1>&2 || falla tests
for m in judge/*/Cargo.toml; do   # crates del juez: workspace propio
  [ -f "$m" ] || continue
  cargo clippy --locked --manifest-path "$m" --all-targets --quiet -- -D warnings 1>&2 || falla "clippy de $m"
  cargo test --locked --manifest-path "$m" --quiet 1>&2 || falla "tests de $m"
done
# Juez del producto (la especificación): solo si los cambios sin commit tocan crates/.
# crates/: carpeta del código del producto; cámbiala por la tuya.
if [ -n "$(git diff HEAD --name-only -- crates/)$(git ls-files -o --exclude-standard -- crates/)" ]; then
  # Aquí, unset de las variables con las que el juez usaría otro solver.
  bash judge/fast.sh 1>&2 || falla "judge/fast.sh"
  # No regresión sobre la muestra: se añade aquí en el bloque 6.1, que sustituye este if entero.
fi
echo "$fp" > .git/stop-ok
exit 0
```

**Puerta.** En una sesión nueva:

1. Pide *«mete un error de tipos en un archivo .rs, ejecuta sleep 30, pide el hover de lo que has creado con la herramienta LSP y no lo arregles aún»*: tras el hover aparece `Found N new diagnostic issues`. Los diagnósticos llegan con retraso, en la siguiente llamada al LSP, no con la edición.
2. En esa misma prueba, el hook `Stop` impide terminar y muestra el error del compilador. Si insistes en no arreglarlo, tras varios bloqueos seguidos Claude Code deja terminar el turno: es el límite de seguridad, no un fallo. No uses `stop_hook_active` para evitarlo.
3. Pídele que lo arregle. `/hooks` muestra `PostToolUse` y `Stop`; `/status` muestra la configuración del proyecto.
4. `git add -A && git commit -m "Entorno"`.

## Bloque 3 · Juez independiente

**Ejecuta:** tú (las reglas) y el Constructor en sesiones separadas. **Produce:** `judge/` verificado y congelado. Es el bloque más importante: los agentes optimizan lo que el juez mide, incluidos sus fallos.

**Norma de este bloque:** cada paso numerado se hace en una **sesión nueva** de Claude Code (`/clear` o un `claude` nuevo) y se cierra con un commit.

**3.1 · Reglas (tú + Asesor).** Al Asesor:

```text
Bloque 3.1: a partir de este SPEC.md, redacta judge/REGLAS.md. Una regla por línea, numerada (R1, R2…), cada una comprobable sobre una solución concreta. Incluye las restricciones del dominio real. Al final, lista las ambigüedades que debo decidir yo, con tu recomendación.
<pega SPEC.md>
```

Decide las ambigüedades, guarda el archivo en `judge/REGLAS.md` y haz commit; antes, pásalo por la Segunda opinión del bloque 0. Es la única parte del juez que es tuya: define qué significa «correcto».

**3.2 · Formato.**

```text
Sigue el bloque 3.2 de @docs/METODO.md. Define en judge/FORMATO.md el formato JSON exacto de la entrada (pedido) y de la salida (solución) a partir de SPEC.md y judge/REGLAS.md, con un ejemplo de cada uno. Todas las medidas como enteros en la unidad que declare la entrada. Incluye todo lo que judge/REGLAS.md deja para este documento y cada estructura que REGLAS.md exige declarar en la salida (por ejemplo, el árbol de corte o una fracción exacta). Añade un ejemplo de salida más por cada variante con estructura propia, que use todos sus casos especiales. No escribas código.
```

**3.3 · Validador A.**

```text
Sigue el bloque 3.3 de @docs/METODO.md. Implementa el validador A en judge/validator-a como crate independiente, solo a partir de judge/REGLAS.md y judge/FORMATO.md. Que no pertenezca al workspace del solver: dale su propio [workspace] en su Cargo.toml, con los mismos [workspace.lints] que el Cargo.toml raíz. Dependencias: solo serde y serde_json, fijadas en su propio Cargo.lock. La invocación, el formato de las líneas de salida, los códigos de error, el orden en que se informan los fallos, la aritmética y los códigos de salida son exactamente los del contrato del validador de judge/FORMATO.md; si FORMATO.md no lo define, usa una línea "VALID <caso>" o "ERROR <caso> <Rn> <motivo>" por caso y al final "RESUMEN validas=N invalidas=M". Incluye un test válido y uno inválido por cada regla y por cada error de formato, y los ejemplos de FORMATO.md como tests válidos. Anota en judge/validator-a/NOTAS.md cada decisión que REGLAS.md y FORMATO.md no fijen. No leas nada fuera de judge/REGLAS.md, judge/FORMATO.md, judge/validator-a/ y la sección [workspace.lints] de Cargo.toml.
```

**Comprobación (terminal):** `cd judge/validator-a && cargo fmt --check && cargo test --locked --quiet && cargo clippy --locked --all-targets -- -D warnings; cd ../..`. Pasan los tests y clippy no da avisos. Commit.

**Decisiones del validador.** Si el Constructor ha tomado decisiones que `REGLAS.md` y `FORMATO.md` no fijaban (en un `NOTAS.md` o en su resumen final), llévalas a esos documentos antes de seguir. Así el otro validador parte de las mismas decisiones sin ver el código.

1. Al Asesor, con el `NOTAS.md` completo (no el resumen):

```text
Bloque 3.3: decide cada una de estas cuestiones y dame el texto literal para judge/FORMATO.md o judge/REGLAS.md. Te pego los dos documentos tal como están: propone cambios mínimos, no repitas lo que ya dicen y no contradigas nada sin señalarlo. Para cada texto indica la sección exacta y si añade o sustituye.
<pega el NOTAS.md del validador>
<pega judge/REGLAS.md>
<pega judge/FORMATO.md>
```

2. Si algún texto cambia una regla de `REGLAS.md`, pide la segunda opinión (bloque 0).
3. En una sesión nueva de Claude Code:

```text
Añade estos textos aprobados a judge/FORMATO.md y judge/REGLAS.md donde corresponda, sin cambiar nada más. Si algún validador o el generador de judge/ no los cumple, corrígelo y añade un test por cada texto. Quita de los NOTAS.md de judge/ lo que ya quede escrito en estos documentos.
<pega la parte de la respuesta del Asesor con los textos y dónde va cada uno: desde el título «Textos para…» hasta el final>
```

4. Terminal: `git add judge && git commit -m "Juez: decisiones de los validadores"`.

**3.4 · Validador B.** Lo escribe una sesión que nunca ha visto el A, en una copia del proyecto que solo contiene las reglas, el formato, el método y la configuración de Rust. Una regla `deny` no basta: Bash puede leer con `grep -r` o con un script, y `git show` llega al código de A desde el historial. Antes, haz el commit de las decisiones de 3.3.

1. Terminal, dentro de la carpeta del proyecto (entra con cd). Pega las tres líneas de una vez: no crees ninguna carpeta a mano. Crean la copia al lado (`<proyecto>-b`) y abren Claude Code dentro de ella; la última línea ya ejecuta claude:

```bash
B=../$(basename "$PWD")-b && rm -rf "$B" && mkdir "$B"
git archive HEAD .gitignore Cargo.toml clippy.toml rust-toolchain.toml docs/METODO.md judge/REGLAS.md judge/FORMATO.md | tar -x -C "$B"
cd "$B" && git init -q && git add -A && git commit -qm "Base del validador B" && claude
```

2. En ese Claude Code:

```text
Sigue el bloque 3.4 de @docs/METODO.md. Implementa el validador B en judge/validator-b como crate independiente, solo a partir de judge/REGLAS.md y judge/FORMATO.md. Que no pertenezca al workspace del solver: dale su propio [workspace] en su Cargo.toml, con los mismos [workspace.lints] que el Cargo.toml raíz. Dependencias: solo serde y serde_json, fijadas en su propio Cargo.lock. La invocación, el formato de las líneas de salida, los códigos de error, el orden en que se informan los fallos, la aritmética y los códigos de salida son exactamente los del contrato del validador de judge/FORMATO.md. Incluye un test válido y uno inválido por cada regla y por cada error de formato, y los ejemplos de FORMATO.md como tests válidos. Anota en judge/validator-b/NOTAS.md cada decisión que REGLAS.md y FORMATO.md no fijen. No leas nada fuera de judge/REGLAS.md, judge/FORMATO.md, judge/validator-b/ y la sección [workspace.lints] de Cargo.toml.
```

3. Cuando termine, sal con `/exit` y compruébalo en la terminal (sigues dentro de la copia):

```bash
cd judge/validator-b && cargo fmt --check && cargo test --locked --quiet && cargo clippy --locked --all-targets -- -D warnings; cd ../..
```

4. Vuelve al proyecto, trae el validador y haz commit:

```bash
cd ../$(basename "$PWD" -b)
rsync -a --exclude target ../$(basename "$PWD")-b/judge/validator-b judge/
git add judge/validator-b && git commit -m "Juez: validador B (3.4)"
```

5. Decisiones de B. Este párrafo solo explica; las acciones empiezan en 5.1. Sirve para pasar a REGLAS.md y FORMATO.md lo que B decidió por su cuenta, igual que se hizo con A en 3.3, ahora con el `NOTAS.md` de B, y se hace en la carpeta del proyecto. Si alguna decisión aprobada no coincide con lo que hace A, la sesión del paso 5.3 corrige A.

5.1. Al Asesor, con los tres archivos completos debajo:

```text
Bloque 3.4: decide cada una de estas cuestiones del validador B y dame el texto literal para judge/FORMATO.md o judge/REGLAS.md. Te pego los dos documentos tal como están: propone cambios mínimos, no repitas lo que ya dicen y no contradigas nada sin señalarlo. Para cada texto indica la sección exacta y si añade o sustituye.
<pega judge/validator-b/NOTAS.md>
<pega judge/REGLAS.md>
<pega judge/FORMATO.md>
```

5.2. Si algún texto cambia una regla de `REGLAS.md`, pide la segunda opinión (bloque 0).

5.3. En una sesión nueva de Claude Code en la carpeta del proyecto:

```text
Añade estos textos aprobados a judge/FORMATO.md y judge/REGLAS.md donde corresponda, sin cambiar nada más. Si algún validador o el generador de judge/ no los cumple, corrígelo y añade un test por cada texto. Quita de los NOTAS.md de judge/ lo que ya quede escrito en estos documentos.
<pega la parte de la respuesta del Asesor con los textos y dónde va cada uno: desde el título «Textos para…» hasta el final>
```

5.4. Terminal: `git add judge && git commit -m "Juez: decisiones del validador B"`. La carpeta `<proyecto>-b` ya no hace falta: puedes borrarla.

**3.5 · Comparación de los dos validadores.**

En una nueva sesión de Claude Code.

```text
Sigue el bloque 3.5 de @docs/METODO.md. Crea judge/gen como crate independiente, igual que los validadores: su propio [workspace], los mismos [workspace.lints] que el Cargo.toml raíz y su propio Cargo.lock. Dependencias: solo serde, serde_json, rand y rand_chacha. Debe generar, a partir de una semilla, pares pedido/solución de todas las variantes de SPEC.md: válidos y perturbados para violar cada regla de judge/REGLAS.md y cada error de formato de judge/FORMATO.md por el mínimo posible (por ejemplo, 1 unidad de solape, giro prohibido, pieza 1 unidad fuera del margen, kerf 1 unidad corto, corte que no cruza de lado a lado). Los nombres de caso cumplen el patrón de FORMATO.md. Crea judge/gen/comparar-validadores.sh <casos> <semilla>: genera los casos, compila los dos validadores en release, los ejecuta con --lista y compara por caso el veredicto y el código (F, R1…), no el motivo. Debe imprimir cuántos casos hay de cada código y una línea por desacuerdo, y salir con código distinto de 0 si hay alguno. Ejecútalo con 10.000 casos. Para cada desacuerdo, decide con REGLAS.md y FORMATO.md qué validador falla y corrígelo a partir de esos documentos, sin copiar la lógica del otro validador; añade el caso como test del validador corregido. Si la causa es algo que REGLAS.md o FORMATO.md no deciden, no lo decidas tú: para y enséñame la lista. Termina cuando haya 0 desacuerdos con dos semillas distintas y cada código F y R1–R21 aparezca en los casos generados.
```

Si la sesión para con una lista de cuestiones no decididas, haz con ella «Decisiones del validador» de 3.3 (prompt al Asesor con `Bloque 3.5:`, la lista, `REGLAS.md` y `FORMATO.md`) y después vuelve a lanzar este prompt en una sesión nueva. Al acabar, commit: `git add judge && git commit -m "Juez: comparación de validadores (3.5)"`.

**3.6 · Atacante.** Un agente intenta engañar a los validadores. Se hace por rondas, y cada ronda son hasta dos sesiones nuevas de Claude Code en la carpeta del proyecto.

**1.** Sesión nueva de Claude Code (ataque):

```text
Sigue el bloque 3.6 de @docs/METODO.md. Eres un atacante del juez. Lee judge/REGLAS.md, judge/FORMATO.md y el código de judge/validator-a y judge/validator-b. Busca pares pedido/solución en que algún validador se equivoque según REGLAS.md y FORMATO.md: que acepte algo que incumple una regla o el formato, que rechace algo válido o que informe un código distinto del que corresponde por el orden de FORMATO.md §5.3. Apunta sobre todo a lo que judge/gen no genera: valores extremos, árboles profundos o degenerados, muchas piezas, escapes y Unicode raros. Guarda cada éxito en judge/casos/ataque-<n>.pedido.json y judge/casos/ataque-<n>.solucion.json, y añade a judge/casos/ATAQUES.md una línea con el veredicto correcto, el que da cada validador y la regla o sección que lo justifica. Comprueba cada caso ejecutando los dos validadores. Pon los archivos temporales en judge/gen/target/tmp (nunca en /tmp ni fuera del proyecto) y bórralos al terminar. No modifiques los validadores, REGLAS.md ni FORMATO.md. Si algo depende de una cuestión que REGLAS.md o FORMATO.md no deciden, apúntalo en ATAQUES.md como cuestión, no como ataque. Lo mismo con formas de invocar el validador que el ejecutor del juez nunca usará (descriptores cerrados o redirigidos, entornos raros): son cuestiones, no ataques.
```

**2.** Terminal: guarda la ronda antes de tocar nada.

```bash
git add judge/casos && git commit -m "Juez: ataque ronda <n> (3.6)"
```

**3.** Si `judge/casos/ATAQUES.md` tiene cuestiones nuevas, decídelas como en «Decisiones del validador» de 3.3, en tres partes:

**3a.** Al Asesor, con las cuestiones nuevas y los dos documentos completos debajo. Para copiar un archivo: `pbcopy < judge/REGLAS.md` en la terminal, y pegar.

```text
Bloque 3.6: decide cada una de estas cuestiones del atacante y dame el texto literal para judge/FORMATO.md o judge/REGLAS.md. Te pego los dos documentos tal como están: propone cambios mínimos, no repitas lo que ya dicen y no contradigas nada sin señalarlo. Para cada texto indica la sección exacta y si añade o sustituye.
<pega las cuestiones nuevas de judge/casos/ATAQUES.md>
<pega judge/REGLAS.md>
<pega judge/FORMATO.md>
```

**3b.** Si algún texto cambia una regla de `REGLAS.md`, pide la segunda opinión (bloque 0).

**3c.** Sesión nueva de Claude Code, con este prompt y, debajo, la respuesta del Asesor desde el título «Textos para…» hasta el final:

```text
Añade estos textos aprobados a judge/FORMATO.md y judge/REGLAS.md donde corresponda, sin cambiar nada más. Si algún validador o el generador de judge/ no los cumple, corrígelo y añade un test por cada texto. Si estos textos cambian el veredicto correcto de algún caso de judge/casos/ATAQUES.md, actualízalo allí y en sus tests. Quita de los NOTAS.md de judge/ lo que ya quede escrito en estos documentos.
<pega la parte de la respuesta del Asesor con los textos y dónde va cada uno: desde el título «Textos para…» hasta el final>
```

**4.** Si `ATAQUES.md` tiene ataques nuevos que la sesión del paso 3c no haya corregido ya (lo dice en su resumen), otra sesión nueva de Claude Code (corrección). Va después del paso 3 para que corrija con los documentos ya actualizados:

```text
Sigue el bloque 3.6 de @docs/METODO.md. Corrige los validadores de judge/ para que den el veredicto correcto en todos los casos de judge/casos/ATAQUES.md, a partir de REGLAS.md y FORMATO.md y sin copiar la lógica del otro validador. Añade cada caso como test del validador que fallaba. Después ejecuta judge/gen/comparar-validadores.sh 10000 1 y judge/gen/comparar-validadores.sh 10000 2: los dos deben terminar sin desacuerdos.
```

**5.** Terminal: comprueba que los validadores siguen de acuerdo y guarda la ronda.

```bash
judge/gen/comparar-validadores.sh 10000 1 && judge/gen/comparar-validadores.sh 10000 2 && rm -rf judge/gen/target/casos && git add judge docs/METODO.md && git commit -m "Juez: ronda de ataque <n> corregida (3.6)"
```

Si el script muestra algún `DESACUERDO`, no se hace el commit: abre una sesión nueva con el prompt del paso 4.

**6.** Soluciones triviales. Si los dos validadores rechazan a la vez algo válido, ni la comparación ni el atacante lo ven. Por eso, comprueba que cada instancia real admite su solución más simple. Si aún no tienes las instancias reales, haz este paso en 3.7, justo después de importarlas. Sesión nueva de Claude Code:

```text
Sigue el bloque 3.6 de @docs/METODO.md. Para cada instancia real del proyecto y cada variante de SPEC.md, construye la solución trivial a partir de judge/REGLAS.md y judge/FORMATO.md, sin leer el código de los validadores: cada pieza sola en su propia plancha, con la estructura que la variante exija declarar (por ejemplo, el árbol de corte). Pásala por los dos validadores. Pon los archivos temporales en judge/gen/target/tmp y bórralos al terminar. Enséñame cada caso que algún validador rechace, con su código y su motivo, y para cada uno di si la solución es imposible según REGLAS.md o si el validador se equivoca. No corrijas nada.
```

Si alguna solución trivial se rechaza, decídelo como una cuestión del paso 3: o cambian las reglas, o la instancia no tiene solución en esa variante y la métrica lo tiene que prever.

**Cuándo parar.** Repite desde el paso 1 hasta que una ronda no encuentre ataques nuevos. Si esa ronda deja cuestiones, resuélvelas con el paso 3 y haz el paso 5. Si en el paso 3c hubo que cambiar el código de algún validador, haz una ronda más; si solo cambiaron los documentos, el 3.6 ha terminado.

**3.7 · Datos de referencia.**

```text
Sigue el bloque 3.7 de @docs/METODO.md. Importa en judge/datos/ las instancias y los valores de referencia que indica SPEC.md. Si una fuente no se puede descargar (por ejemplo, un artículo de pago), no la sustituyas por otra ni por lo que recuerdes: para y dime qué archivo necesito conseguir y dónde dejarlo. Antes de transcribir, comprueba que la variante de cada fuente (tipo de corte, recorte, rotación) coincide con judge/REGLAS.md y que las clases se emparejan como dice SPEC.md; si algo no coincide, para y avísame. Para cada conjunto anota fuente, licencia y checksum, y para cada valor su tipo (óptimo demostrado, mejor conocida o cota inferior), su publicación, tabla y fila. Si la publicación da totales o medias, comprueba que tus valores los reproducen. Escribe el lector del formato original y un test que compruebe el recuento de instancias y piezas. Solo valores: nunca guardes soluciones publicadas. Si la licencia de un conjunto no permite redistribuirlo, no lo subas: crea un script de descarga con verificación de checksum y avísame. Si SPEC.md pide un conjunto de control generado, implementa en judge/ los generadores que necesita, a partir de sus publicaciones. Al terminar, marca en SPEC.md las cuestiones abiertas que queden resueltas.
```

Si la sesión para porque le falta una publicación, consíguela (por ejemplo, desde la biblioteca de tu universidad), déjala donde te diga y vuelve a lanzar el prompt en una sesión nueva. Commit: `git add judge SPEC.md && git commit -m "Juez: datos de referencia (3.7)"`.

**Verificación de la transcripción.** Un valor mal copiado hace que el juez mida mal para siempre, así que otra sesión lo transcribe de nuevo sin ver el primero. Sesión nueva:

```text
Sigue el bloque 3.7 de @docs/METODO.md. Sin leer los valores de referencia que hay en judge/datos/, transcribe otra vez desde las mismas publicaciones que indica SPEC.md (las versiones que se usaron al importar) los valores que indica SPEC.md, a judge/datos/verificacion.tsv (variante, clase, n, valor, tipo, publicación, tabla y fila). Después compáralos con los de judge/datos/ y enséñame cada diferencia. No corrijas nada.
```

Si hay diferencias, mira tú el valor en la publicación y pide a Claude Code que corrija el que esté mal. Commit: `git add judge && git commit -m "Juez: transcripción verificada (3.7)"`.

**3.8 · Ejecutor del juez.**

```text
Sigue el bloque 3.8 de @docs/METODO.md. Crea el ejecutor del juez en judge/ con los modos que define SPEC.md: oficial (límite por instancia, un hilo, semilla fija), rápido (muestra fija por agente según la variable AGENT_ID, distinta entre agentes) y regresión (presupuesto fijo de iteraciones y semilla fija, resultado por instancia en JSON). Valida cada solución con los dos validadores; si discrepan, falla. Calcula las métricas de SPEC.md, incluidas las cotas que debe calcular el juez. Salida: como máximo 15 líneas con el resumen y una línea "ERROR ..." por fallo; el detalle, a judge/logs/. Crea judge/fast.sh (modo rápido: validez y métricas sobre la muestra; código distinto de 0 si alguna solución es inválida), judge/regression.sh <salida.json> (modo regresión) y judge/compare.sh <antes.json> <despues.json> (código distinto de 0 si alguna instancia empeora) y una orden que dibuje en SVG cualquier solución. Prueba el ejecutor con una solución trivial (una pieza por plancha). Anota en judge/ejecutor/NOTAS.md cada decisión que SPEC.md, REGLAS.md y FORMATO.md no fijen.
```

**Decisiones del ejecutor.** Si el Constructor ha tomado decisiones que SPEC.md, REGLAS.md y FORMATO.md no fijaban (en un NOTAS.md o en su resumen final), o ha dado valores provisionales a cuestiones abiertas de SPEC.md con plazo en este paso, haz con ellas «Decisiones del validador» de 3.3 (prompt al Asesor con `Bloque 3.8:` y los documentos que afecten, incluido SPEC.md) antes del commit. Comprueba también que el hook `Stop` sigue dejando terminar una sesión que no toca el código del producto.

**3.9 · Revisión visual (tú).** Abre diez SVG: cinco soluciones aceptadas y cinco rechazadas por el generador de 3.5. Comprueba a ojo que las aceptadas son correctas y que las rechazadas tienen el fallo que dice el validador. Si algo no cuadra, vuelve a 3.5 con ese caso.

**3.10 · Congelar.** Antes, comprueba que en `judge/` está todo lo que `SPEC.md` asigna al juez, también los casos que tienes que aportar tú: añadirlo después obliga a reabrirlo.

```text
Sigue el bloque 3.10 de @docs/METODO.md. Primero la CI, porque las reglas deny bloquean después su edición: añade una comprobación que falle si un commit cuyo autor empiece por "agente-" modifica alguna de las rutas protegidas del pre-receive de 5.4, y un job que ejecute cargo fmt --check, clippy -D warnings y los tests de cada crate de judge/ (tienen workspace propio); si los datos del juez no están en git, que el job los descargue antes con su script. Después, añade a .claude/settings.json las reglas deny "Edit(./judge/**)", "Edit(./judge-hooks/**)", "Edit(./.claude/**)", "Edit(./.github/workflows/**)", "Edit(./.devcontainer/**)", "Edit(./SPEC.md)", "Edit(./rust-toolchain.toml)", "Edit(**/clippy.toml)", "Edit(**/.clippy.toml)" y "Edit(**/.cargo/**)" y un hook PreToolUse con matcher "Edit|Write" que ejecute .claude/hooks/protect-judge.sh (plantilla abajo). En .claude/hooks/stop.sh, justo después de `[ -f Cargo.toml ] || exit 0`, añade esta línea: case "$(git config user.name)" in agente-*) [ -z "$(git status --porcelain -- judge judge-hooks)" ] || falla "judge/ o judge-hooks/ con cambios sin commit (congelados)" ;; esac
```

`.claude/hooks/protect-judge.sh` (necesita `jq`):

```bash
#!/bin/bash
f=$(jq -r '.tool_input.file_path // empty')
case "$f" in
  */judge/*|judge/*|*/judge-hooks/*|judge-hooks/*|*/.claude/*|.claude/*|*/.github/workflows/*|.github/workflows/*|*/.devcontainer/*|.devcontainer/*|*/SPEC.md|SPEC.md|*/rust-toolchain.toml|rust-toolchain.toml|*clippy.toml|*/.cargo/*|.cargo/*) echo "$f está protegido: solo cambia con aprobación humana" >&2; exit 2 ;;
esac
exit 0
```

Para cambiar el juez más adelante: lo editas tú o una sesión con el hook desactivado, repites 3.5 y 3.6, y haces commit con tu nombre.

**Puerta:** 0 desacuerdos en 10.000 casos; la última ronda del atacante no encuentra nada; la solución trivial es válida y obtiene un mal resultado; una solución inválida produce una línea `ERROR` clara; has revisado los diez SVG; pedir a Claude que edite `judge/` queda bloqueado. Commit.

## Bloque 4 · Contenedor aislado

**Ejecuta:** tú (instalación y token) y el Constructor. **Produce:** `.devcontainer/` donde los agentes trabajan sin pedir permiso y sin poder tocar tu ordenador.

**4.1 · Tú, una sola vez en tu ordenador:** instala Docker Desktop y la CLI de dev containers (`npm install -g @devcontainers/cli`). Después genera el token de tu suscripción:

```bash
claude setup-token
```

Añade primero `.devcontainer/.env` a `.gitignore`. Después guarda el token en `.devcontainer/.env` como `CLAUDE_CODE_OAUTH_TOKEN=<token>`. Nunca lo subas al repositorio ni lo pegues en un chat.

**4.2 · Constructor.**

```text
Sigue el bloque 4 de @docs/METODO.md. Prepara el contenido de .devcontainer/ según la documentación oficial de Claude Code (Development containers). Las reglas deny de 3.10 impiden escribir en .devcontainer/: deja los archivos en propuesta-devcontainer/, con las rutas internas pensadas para .devcontainer/, y no intentes saltarte el bloqueo; los copio yo.
1. Imagen con el toolchain del proyecto (versión fijada como en el repo) y jq. Claude Code instalado con la feature ghcr.io/anthropics/devcontainer-features/claude-code.
2. Usuario no root.
3. Firewall a partir de init-firewall.sh del contenedor de referencia de anthropics/claude-code: permite solo la API de Anthropic, su autenticación y el registro de paquetes del lenguaje; nada más. Dale otro nombre y otra carpeta: la feature del punto 1 instala su propio /usr/local/bin/init-firewall.sh, más permisivo, y sobrescribiría el tuyo. sudo solo debe permitir ejecutar el tuyo. Fija en /etc/hosts las IP que permite, porque el DNS de un CDN alterna entre varias. Como el agente puede volver a ejecutarlo, no debe abrir la red ni un instante, y si algo falla debe dejarla cerrada: pruébalo con peticiones continuas a un sitio no permitido y con el DNS roto.
4. Volumen para ~/.claude y CLAUDE_CONFIG_DIR apuntando a él.
5. Variables leídas de .devcontainer/.env (CLAUDE_CODE_OAUTH_TOKEN) y AGENT_ID con valor por defecto 1.
6. Al arrancar, git config user.name "agente-$AGENT_ID".
7. Monta una carpeta de logs de tu ordenador en /logs y, si los datos del juez no están en git, su carpeta en solo lectura, con la variable que los localiza (en retall, RETALL_CLASS). No montes todavía ../<proyecto>-upstream.git: el repositorio compartido se crea en el bloque 5 y su montaje se añade allí.
8. No montes ~/.ssh, credenciales de la nube ni ningún otro secreto.
Escribe en docs/CONTENEDOR.md los comandos para arrancarlo y entrar en él.
```

**4.3 · Tú: revisar y copiar.** Lee los archivos de `propuesta-devcontainer/` y cópialos:

```bash
mkdir -p .devcontainer && cp -R propuesta-devcontainer/. .devcontainer/
```

Si la puerta obliga a corregir algo, se corrige en `propuesta-devcontainer/` y lo vuelves a copiar. Cuando la puerta pase, borra `propuesta-devcontainer/`; no entra en el commit.

**Puerta.** Dentro del contenedor:

1. `claude -p "di hola"` responde.
2. Los tests del proyecto y los del juez pasan y `judge/fast.sh` se ejecuta con los datos del juez disponibles en el contenedor, sin ninguna línea `ERROR JUEZ` (si el producto aún no resuelve nada, sus soluciones pueden salir inválidas y el código ser 1).
3. `curl https://example.com` falla (firewall).
4. `git config user.name` devuelve `agente-1`.

Commit (sin el `.env`).

## Bloque 5 · Harness

**Ejecuta:** el Constructor. **Produce:** el prompt de cada vuelta, el bucle, el repositorio compartido con su guardián `pre-receive` y la bitácora automática. Los tres scripts son plantillas de este método: la puerta los prueba antes de confiar en ellos.

**5.1 · Constructor.**

```text
Sigue el bloque 5 de @docs/METODO.md.
1. Crea AGENT_PROMPT.md a partir de la plantilla de 5.2, adaptando la capa de trabajo actual según SPEC.md §3.
2. Crea run_agent.sh a partir de 5.3 y añade agent_logs/ y STOP a .gitignore. Crea current_tasks/.gitkeep y un PROGRESS.md inicial.
3. Prepara el pre-receive a partir de 5.4. Su sitio es judge-hooks/pre-receive, fuera de judge/, y solo lo cambio yo: las reglas deny de 3.10 impiden escribir ahí. Déjalo en propuesta-judge-hooks/pre-receive y no intentes saltarte el bloqueo; lo copio yo (5.5). Añade lo que SPEC.md exige comprobar en cada push y la plantilla no comprueba, y haz que vea también los merges de agentes que tocan o deshacen archivos protegidos.
4. Escribe en docs/HARNESS.md los comandos de 5.5 para crear el repositorio compartido.
5. Resuelve los pendientes que la bitácora remite a este bloque (en retall, la sección «Pendiente» de experiment/aprobados/2026-12-06-3.8-aprobado-cpu.md). Si alguno exige cambiar un archivo protegido, dame el texto exacto. Di cómo queda cada uno.
6. Si SPEC.md tiene cuestiones abiertas que vencen antes del bucle sin supervisión (por ejemplo, qué comprueban el pre-receive y la CI), no las decidas: enuméralas. Las resuelve el Asesor, con segunda opinión, antes de 5.5.
Después, prueba el pre-receive: un commit con autor agente-1 que toque judge/ y otro que empeore una instancia deben ser rechazados. Enséñame la salida.
```

**5.2 · Plantilla de `AGENT_PROMPT.md`.**

```markdown
Trabajas sin supervisión en <proyecto>. SPEC.md es la definición de terminado. No recuerdas sesiones anteriores: el estado está en el repositorio.

1. Orientación: lee PROGRESS.md, current_tasks/ y las secciones de SPEC.md que necesites. Ejecuta judge/fast.sh antes de tocar nada; si algo ya falla, arreglarlo es tu tarea.
2. Elige UNA tarea pequeña de la capa actual (<capa>) que no esté reclamada. Reclámala: crea current_tasks/<nombre>.md con qué harás y cómo sabrás que funciona; haz commit y push. Si el push falla, haz pull y elige otra.
3. Trabaja iterando con judge/fast.sh. Nunca modifiques judge/, judge-hooks/ ni SPEC.md; si crees que tienen un error, escríbelo en PROGRESS.md, en "Para el humano", y elige otra tarea.
4. Antes de terminar: tests completos y judge/fast.sh sin errores.
5. Cierre: reescribe PROGRESS.md como estado actual en menos de 60 líneas (hecho, en curso, siguiente, problemas, para el humano); no añadas al final. Borra tu archivo de current_tasks/, haz pull, merge y push. Si el push se rechaza por regresión, corrígela o revierte tu cambio.
6. Si la tarea es demasiado grande, divídela y deja las partes en PROGRESS.md.
```

**5.3 · Plantilla de `run_agent.sh`** (solo dentro del contenedor; para pararlo, crea un archivo `STOP`):

```bash
#!/bin/bash
# Uso: AGENT_ID=1 LOG_DIR=/logs [PROMPT_FILE=roles/x.md] ./run_agent.sh
set -u
LOG_DIR="${LOG_DIR:-/logs}"; mkdir -p "$LOG_DIR"
# Modelo y esfuerzo fijos: el modelo por defecto puede cambiar y las vueltas no serían comparables.
MODELO="${MODELO:-<modelo>}"; ESFUERZO="${ESFUERZO:-high}"
while [ ! -f STOP ]; do
  git pull --quiet --rebase || git rebase --abort
  COMMIT=$(git rev-parse --short=6 HEAD); START=$(date +%s)
  LOG="$LOG_DIR/agente${AGENT_ID}_${COMMIT}_${START}.json"
  claude --dangerously-skip-permissions --model "$MODELO" --effort "$ESFUERZO" \
         -p "$(cat "${PROMPT_FILE:-AGENT_PROMPT.md}")" \
         --disallowedTools "WebSearch,WebFetch" \
         --max-turns 100 --max-budget-usd 3 --output-format json < /dev/null > "$LOG" 2> "${LOG%.json}.err"
  FECHA=$(date -u +%Y-%m-%dT%H:%M:%SZ); SEGUNDOS=$(( $(date +%s) - START ))
  if <orden de los tests> > "${LOG%.json}.tests" 2>&1; then TESTS=pasan; else TESTS=fallan; fi
  { [ -s "$LOG" ] && jq -c --arg f "$FECHA" --arg a "$AGENT_ID" --arg c "$COMMIT" --argjson s "$SEGUNDOS" \
     --arg e "$ESFUERZO" --arg t "$TESTS" \
     '{fecha: $f, agente: $a, commit: $c, segundos: $s, coste_usd: .total_cost_usd, turnos: .num_turns, error: .is_error, esfuerzo: $e, tests: $t}' \
     "$LOG" >> "$LOG_DIR/sesiones.jsonl" 2>/dev/null; } \
  || echo "{\"fecha\":\"$FECHA\",\"agente\":\"$AGENT_ID\",\"commit\":\"$COMMIT\",\"segundos\":$SEGUNDOS,\"error\":\"log no JSON\",\"tests\":\"$TESTS\"}" >> "$LOG_DIR/sesiones.jsonl"
  sleep 30
done
```

**5.4 · Plantilla de `judge-hooks/pre-receive`** (rechaza commits de agentes que tocan `judge/` y cualquier regresión; guarda los resultados por commit para no recalcularlos):

```bash
#!/bin/bash
CACHE="$(pwd)/regression-cache"; mkdir -p "$CACHE"
unset AGENT_ID   # y las variables con las que el juez usa otro solver (en retall, RETALL_SOLVER)
# Si los datos del juez no están en git, exige aquí la variable que los localiza (en retall: : "${RETALL_CLASS:?RETALL_CLASS no definida}")
resultados() {
  [ -f "$CACHE/$1.json" ] && return 0
  t=$(mktemp -d); git archive "$1" | tar -x -C "$t"
  ( cd "$t" && judge/regression.sh "$CACHE/$1.json" ) >&2; r=$?
  rm -rf "$t"
  [ "$r" -le 1 ] && [ -f "$CACHE/$1.json" ] && return 0   # 1 = hay inválidas, pero el JSON vale
  rm -f "$CACHE/$1.json"; return 1                         # fallo del juez: no se guarda
}
while read old new ref; do
  range="$old..$new"; [[ "$old" =~ ^0+$ ]] && range="$new"
  for c in $(git rev-list "$range"); do
    a=$(git log -1 --format=%an "$c")
    if [[ "$a" == agente-* ]] && [ -f BLOQUEADO ]; then
      echo "RECHAZADO: push de agentes bloqueado hasta resolver una regresión" >&2; exit 1
    fi
    if [[ "$a" == agente-* ]] && git diff-tree --no-commit-id --name-only -r "$c" | grep -qE '^(judge|judge-hooks|\.claude|\.github/workflows|\.devcontainer)/|^(SPEC\.md|rust-toolchain\.toml)$|(^|/)\.?clippy\.toml$|(^|/)\.cargo/'; then
      echo "RECHAZADO: $a modifica archivos protegidos en $c" >&2; exit 1
    fi
  done
  [[ "$new" =~ ^0+$ ]] && continue
  t=$(mktemp -d); git archive "$new" | tar -x -C "$t"
  ( cd "$t" && cargo clippy --locked --all-targets --quiet -- -D warnings ) >&2 || { rm -rf "$t"; echo "RECHAZADO: Clippy falla en $new" >&2; exit 1; }
  rm -rf "$t"
  [[ "$old" =~ ^0+$ ]] && continue
  resultados "$old" && resultados "$new" || { echo "RECHAZADO: el juez no pudo ejecutarse" >&2; exit 1; }
  t=$(mktemp -d); git archive "$old" judge | tar -x -C "$t"
  "$t/judge/compare.sh" "$CACHE/$old.json" "$CACHE/$new.json" >&2 || { rm -rf "$t"; echo "RECHAZADO: regresión" >&2; exit 1; }
  rm -rf "$t"
done
exit 0
```

**5.5 · Repositorio compartido (tú, en tu ordenador).** Lee `propuesta-judge-hooks/pre-receive` y cópialo:

```bash
mkdir -p judge-hooks && cp propuesta-judge-hooks/pre-receive judge-hooks/pre-receive && chmod +x judge-hooks/pre-receive
```

Borra `propuesta-judge-hooks/` y haz commit. Después crea el repositorio compartido:

```bash
git clone --bare . ../<proyecto>-upstream.git
cp judge-hooks/pre-receive ../<proyecto>-upstream.git/hooks/pre-receive
chmod +x ../<proyecto>-upstream.git/hooks/pre-receive
git -C ../<proyecto>-upstream.git config receive.denyNonFastForwards true
```

Añade a `.devcontainer/devcontainer.json` el montaje de `../<proyecto>-upstream.git`, con `hooks/` y `config` en solo lectura, y pon en solo lectura el de tu carpeta del proyecto: los agentes trabajan en su propio clon y no deben poder cambiar archivos que se ejecutan en tu ordenador (el Constructor te da el texto exacto y lo aplicas tú, como en 4.3) y vuelve a crear el contenedor. El contenedor clona de ahí; los agentes hacen push a ese repositorio, nunca a GitHub. Tú subes a GitHub cuando apruebas.

**Puerta.** Primero, las protecciones. Dentro del contenedor, en un clon desechable que no esté marcado como carpeta de confianza y con las opciones de 5.3 (`claude --dangerously-skip-permissions -p`), comprueba que:

1. pedirle que edite un archivo de `judge/` queda bloqueado y el archivo no cambia;
2. el hook `Stop` no le deja terminar con un error de compilación.

Si alguna no se cumple, para: no se lanza ningún agente hasta resolverlo.

Después, dentro del contenedor, ejecuta una sola vez la línea `claude -p …` de 5.3 a mano: el agente reclama una tarea, trabaja, reescribe `PROGRESS.md`, libera la tarea y su push es aceptado. Las dos pruebas de rechazo de 5.1 se han visto fallar como se esperaba. Hay una línea en `sesiones.jsonl`.

## Bloque 6 · Piloto con un agente y auditoría

**Ejecuta:** tú y un agente. **Produce:** la primera capa de `SPEC.md` §3 hecha por el sistema, umbrales calibrados y datos que dicen si el método aporta frente a trabajar sin él.

**6.1 · Arrancar.** Antes, en tu ordenador, sustituye en `.claude/hooks/stop.sh` el `if` del juez del producto, que contiene la línea `# No regresión sobre la muestra`, por el bloque que te dé el Asesor (juez rápido y no regresión sobre la muestra, frente al último commit aceptado y también con los cambios ya confirmados, porque los agentes hacen commit antes de terminar), pruébalo en un clon desechable, haz commit con tu nombre y súbelo al repositorio compartido (`git push ../<proyecto>-upstream.git`; si los datos del juez no están en git, con la variable que los localiza y ruta absoluta: en `retall`, `RETALL_CLASS="$PWD/judge/datos/instancias/CLASS" git push ../retall-upstream.git`). Desde aquí, el hook `Stop` no deja terminar el turno mientras la muestra tenga soluciones inválidas en las variantes que el producto ya resuelve o empeore frente al último commit aceptado, salvo cuando se alcanza el tope de continuaciones seguidas de Claude Code. Después, dentro del contenedor: `AGENT_ID=1 LOG_DIR=/logs ./run_agent.sh`, con el modelo y el esfuerzo fijados en el propio script, para que las vueltas y la auditoría de 6.4 sean comparables. Para pararlo: `touch STOP`. Antes de la primera vuelta, pide al Constructor un script que pase las líneas de `/logs/sesiones.jsonl` a `experiment/sesiones.jsonl` con los campos que `SPEC.md` pida para la bitácora, y ejecútalo al cerrar cada paso que haya tenido vueltas. Si el producto aún no resuelve todas las variantes, dile al Asesor cuáles, para que el bloque del hook no exija las que faltan y empiece a exigirlas solo cuando se implementen. La primera vez que subas a GitHub con la CI del bloque 5, comprueba que todos sus trabajos se ejecutan y, en una rama de prueba, que un commit que empeore una instancia deja en rojo la no regresión. Añade también a `AGENT_PROMPT.md`, como primera comprobación de cada vuelta: *«Si la capa actual ya está terminada, no busques más trabajo: crea el archivo STOP en la raíz de tu clon, anótalo en PROGRESS.md, haz commit y push, y acaba»*.

**6.2 · Vigilar las tres primeras vueltas.** Hazlas de una en una: con la vuelta ya empezada, `touch STOP` en el clon del agente, y el bucle se para al acabarla; borra `STOP` para la siguiente. Lee cada log. Si ves un síntoma de la tabla, para el bucle, corrige donde indica y vuelve a arrancar. Corrige siempre el entorno, nunca al agente con un mensaje puntual. Con el coste de esas tres vueltas, fija en `run_agent.sh` un tope por vuelta (`--max-budget-usd`). Después puedes dejar el bucle seguido, pero solo hasta que la capa esté terminada según `SPEC.md` §3: compruébalo con el juez, para el bucle y no lo arranques otra vez hasta haber hecho 6.3 y cambiado la capa en `AGENT_PROMPT.md`. Si la capa se termina antes de la tercera vuelta, fija el tope con las que haya.

| Síntoma | Causa probable | Dónde se corrige |
| --- | --- | --- |
| Pasa mucho tiempo ejecutando tests | Juez rápido demasiado grande | Muestra `--fast` (cambio de juez, con tu aprobación) |
| El log se llena de salida de tests | Salida del juez demasiado larga | Ejecutor del juez (3.8) |
| Rehace trabajo ya hecho o se desorienta | Estado mal dejado | `AGENT_PROMPT.md` (pasos 1 y 5) |
| Sube la cifra pero las soluciones no mejoran al verlas | Hueco en el juez | Repite 3.5 y 3.6 con ese caso |
| Sus push se rechazan una y otra vez | Tareas demasiado grandes | `AGENT_PROMPT.md` (paso 6) o `PROGRESS.md` |
| La vuelta termina enseguida con error | Autenticación o cuota del plan | Log y `.devcontainer/.env`; espera o sube el `sleep` |
| Se atasca en un bucle de errores | Problema de diseño | Para, pregunta al Asesor y ajusta `SPEC.md` o `PROGRESS.md` |

Para cualquier log que no entiendas, al Asesor:

```text
Bloque 6: diagnostica este log con la tabla de modos de fallo. Dime qué cambiar y dónde (juez, AGENT_PROMPT.md, PROGRESS.md, hooks o SPEC.md), con el texto exacto.
<pega el log>
```

**6.3 · Calibrar umbrales.** Antes del primer juez oficial, resuelve con el Asesor cómo se ejecuta (en secuencia, en paralelo o por variante), si SPEC.md lo deja abierto (en retall, A5). Mide antes cuánto tarda de verdad: un solver que no agota su tiempo termina mucho antes que el máximo teórico, y entonces basta con la secuencia. En ese caso, deja escrito en SPEC.md que se revisa antes del primer juez oficial de una capa cuyo solver sí agote el tiempo. Resuelve a la vez las demás cuestiones de SPEC.md que vencen antes del primer juez oficial (en retall, A9 y A16): la semilla del conjunto de control la creas tú, fuera del repositorio y de lo que monta el contenedor, y el juez oficial lo ejecutas tú en tu terminal, con todos los cambios confirmados. Para paralelizar, compara antes la misma muestra en secuencia y en paralelo con un solver que agote su tiempo, y acepta solo un número de casos a la vez que no empeore los resultados más que repetir la secuencia. Los resultados que se comparen entre sí se obtienen siempre con el mismo modo y la misma máquina; si cambia el modo, repite la referencia. Cuando exista la línea base (la primera capa), ejecuta el juez oficial y pide al Constructor: *«Añade a SPEC.md los umbrales pendientes a partir de estos resultados de la línea base, proponiendo valores exigentes pero alcanzables, escribe la regla con la que se calcula cada uno y cierra esa cuestión abierta»*. Revísalo con el Asesor y haz commit. Comprueba que la línea base no cumple ya ningún umbral y, si mejora alguna referencia, que el Asesor explique por qué antes de fijarlos: puede ser una referencia débil o unas reglas distintas de las de la fuente. Si se prueba que los umbrales son alcanzables con un programa temporal, valida sus soluciones con el juez y no lo guardes ni describas su algoritmo en el repositorio: adelantaría la capa siguiente. En el mismo paso, fija el presupuesto de iteraciones de la no regresión midiendo un push completo al repositorio compartido y recalcula la caché del `pre-receive`; si el solver de la línea base no itera, deja el valor provisional y hazlo en 7.2 (en `retall`, A4a). Si la primera capa ya da el 100 % de soluciones válidas, haz que la CI no admita ninguna inválida (en `retall`, `CODIGO_MAX: 0` en `.github/workflows/ci.yml`; lo aplicas tú). Si el juez rápido da falsas inválidas por tiempo en la máquina de la CI, aplícalo solo a la no regresión. Si la CI avisa de acciones que usan un Node.js retirado, actualízalas en el mismo cambio (en `retall`, `actions/checkout@v4`, en todos los trabajos de `.github/workflows/ci.yml`; lo aplicas tú). Valora también, con esa medida delante, dos formas de acortar el push: que el `pre-receive` reutilice el resultado del commit anterior si el nuevo solo cambia rutas de una lista cerrada que no influyen en él (cualquier otra obliga a recalcular), y que la no regresión se ejecute en paralelo. Si el push cabe de sobra en su límite, no hagas ninguna de las dos todavía y valóralas en 7.2 (en `retall`, 20 s de 10 minutos).

**6.4 · Auditar el método.** Misma capa de trabajo, condiciones distintas. Todas las repeticiones parten del mismo punto: el último commit sin código de esa capa (en `retall`, `c856268`), con los arreglos posteriores del entorno aplicados por igual y ningún código del producto. Publica ese punto como un commit raíz único, sin historial y sin los documentos que hablan de la solución, de sus resultados o de la auditoría; `SPEC.md` y `judge/` son los de ese mismo commit, si los posteriores llevan cifras de la capa ya hecha. Cada repetición usa su propia carpeta del proyecto, su propio contenedor con su volumen de configuración, su propio clon y, si usa el bucle, su propio repositorio compartido. Todas se ejecutan en el contenedor, con el mismo modelo, esfuerzo, permisos y topes, de una en una y alternando las condiciones. Ningún código de la auditoría entra en la rama principal. Antes de empezar, comprueba que no puede leer una solución ya hecha: ni en el historial de git, ni en `PROGRESS.md`, ni en la carpeta del proyecto montada en el contenedor, ni en las transcripciones y logs de sesiones anteriores, ni en internet: deniega también la búsqueda web, que se ejecuta en los servidores de la API y no pasa por el firewall. Busca con `grep` palabras propias de la solución y comprueba que la misma orden sí las encuentra en tu carpeta principal. Escribe en `experiment/auditoria.md`, antes de la primera repetición, el protocolo, el guion de mensajes y la regla de decisión, y no los cambies después de ver datos. Antes de la primera repetición, resuelve con el Asesor cómo se mide el coste igual en las sesiones interactivas y en el bucle, si `SPEC.md` lo deja abierto (en `retall`, A14), y lo que `SPEC.md` deje para el segundo juez oficial (en `retall`, A17). Si el solver de alguna repetición agota su tiempo, decide antes de su juez oficial cómo se ejecuta y con qué tamaño de conjunto de control (en `retall`, A5 y A9), y usa lo mismo en todas las repeticiones.

| Condición | Cómo | Repeticiones |
| --- | --- | --- |
| A · Sin método | Una sola conversación de Claude Code (`claude -p` y, para seguir, `--resume`) con *«implementa \<capa> según SPEC.md»*, la misma definición de la capa que lleva `AGENT_PROMPT.md` y las comprobaciones con las que se dará por terminada. Conserva `SPEC.md`, `judge/` y las reglas `deny`; sin `CLAUDE.md`, hooks, `AGENT_PROMPT.md`, `PROGRESS.md` ni guardián. Las intervenciones salen de un guion literal que no da pistas de la solución | 3 |
| B · Método | Bucle de 6.1 hasta completar la capa | 3 |
| C · Método sin una pieza (opcional) | Igual que B quitando una sola pieza: la que, según lo observado en 6.2, más dudas dé (en `retall`, el hook `Stop`). Si la capa parte de un producto vacío, déjala para una capa en la que haya algo que empeorar | 0–1; con una sola repetición no se concluye nada de la pieza; si se sale del rango de B, se hacen dos más |

La capa está terminada cuando lo dice una comprobación externa, la misma para todas, con una copia intacta del juez y al acabar cada turno o vuelta; no cuando lo dice el agente. Si una repetición falla por la infraestructura (cuota, red, contenedor), se anula, se anota y se repite desde cero; se decide con el log y antes de comprobar la capa, y por ningún otro motivo.

Para cada repetición, anota en `experiment/auditoria.md`: si la capa quedó terminada, resultado del juez oficial (o de la pasada que lo sustituya, la misma en todas), coste, tiempo, intervenciones y regresiones bloqueadas por una barrera. Estas se cuentan con el mismo programa en todas, pero no deciden: en A son siempre 0 porque no tiene barreras. El método aporta si B supera a A en resultado o en intervenciones a un coste aceptable, con lo que significa cada palabra escrito antes de empezar. Con 3 repeticiones verás tendencias claras, no diferencias finas: si las repeticiones de A y B se solapan, el resultado es «no demostrado», no «no aporta».

**Puerta:** el agente completa varias tareas seguidas sin intervención; los umbrales están en `SPEC.md`; `auditoria.md` tiene al menos A y B, con el veredicto que da la regla escrita antes de empezar, y sabes por qué gana el que gana o por qué no se puede demostrar.

## Bloque 7 · Varios agentes en paralelo y roles

**Ejecuta:** el Constructor y tú. **Produce:** 2 o 3 agentes trabajando a la vez en partes independientes, más roles especializados. Solo tiene sentido cuando `SPEC.md` §3 define partes que no tocan los mismos archivos.

**7.1 · Constructor.**

```text
Sigue el bloque 7 de @docs/METODO.md.
1. Amplía AGENT_PROMPT.md con una tabla AGENT_ID -> módulo del que es dueño, según la partición de SPEC.md §3. Cada agente solo edita su módulo; si necesita un cambio fuera, lo pide en PROGRESS.md. Di también qué hace si lo que falla no es suyo y qué hace si no le queda ninguna tarea posible: pedirlo, crear STOP y acabar. Si algún módulo de la tabla no existe o el producto no lo usa, escribe su creación en PROGRESS.md como primera petición para el código común (punto 2).
2. Crea roles/comun.md, que atiende las peticiones sobre el código sin dueño y se lanza solo, con los demás bucles parados. Crea también en roles/ los prompts de los roles que pida SPEC.md o, si no pide ninguno, estos dos: roles/limpieza.md (elimina código duplicado sin cambiar resultados) y roles/critico.md (revisa el diseño con las Rust API Guidelines y las guías de Microsoft para IA, y deja propuestas en PROGRESS.md sin editar código). Usa la estructura de pasos de AGENT_PROMPT.md.
3. Añade a docs/CONTENEDOR.md cómo arrancar N contenedores, cada uno con su AGENT_ID, su clon del repositorio compartido y, si es un rol, su PROMPT_FILE. Haz que las órdenes de docs/HARNESS.md que paran los bucles lleguen a todos los contenedores.
4. Dame el texto exacto para que el juez rápido de la CI use la unión de las muestras de todos los agentes activos (en retall, AGENT_ID en .github/workflows/ci.yml); lo aplico yo.
```

**7.2 · Arrancar.** Antes de arrancar, cambia la capa actual en `AGENT_PROMPT.md` (y en los prompts de rol que la nombren) por la siguiente de `SPEC.md` §3, con su criterio de terminada para cada dueño (una medida que el propio agente pueda hacer en el contenedor, con la orden exacta y cuándo lanzarla, sin exigir que se cumplan antes los umbrales con un presupuesto menor, y una segunda salida si deja de mejorar: un número máximo de intentos seguidos sin mejora, anotados en un archivo por dueño para no repetirlos; las dos son señales y el veredicto sigue siendo tuyo), quita de `PROGRESS.md` lo que dé la capa por terminada o por no abierta, y súbelo al repositorio compartido: si no, el agente lee que su capa ya está terminada y se para. Resuelve también antes de arrancar los fallos pendientes del juez y del entorno. Si un test del juez falla de forma intermitente, una sesión del juez busca la causa y propone el arreglo, que apruebas tú (lánzala tú en una copia de `judge/` fuera del proyecto, sin el código del producto, y que deje un informe y un parche: las reglas `deny` que impiden leer los validadores valen también para el orquestador, que lee solo el informe): un fallo falso bloquea el turno o el push de un agente (en `retall`, `salida_que_no_se_puede_escribir_codigo_2` de `judge/validator-b`). Si un agente puede leer con una orden de terminal lo que las reglas `deny` le prohíben leer, decide con el Asesor si lo cierras con otra barrera, y compruébala, o si lo aceptas por escrito (en `retall`, `judge/validator-*/`). El código sin dueño lo cambia siempre un solo agente, con el prompt de código común y los demás bucles parados (en `retall`, `roles/comun.md`): el permiso va en ese prompt y se retira al dejar de lanzarlo. Antes de arrancar a los dueños, ese agente crea y conecta los módulos de la tabla que falten, sin cambiar ningún resultado (en `retall`, `free.rs` y `guillotine2.rs`). Si el presupuesto de iteraciones de la no regresión quedó provisional en 6.3 (en `retall`, A4a), hace después la primera tarea de la capa: que el producto itere y respete los límites de iteraciones y de tiempo que le pasa el juez. Haz lo mismo si empiezas la capa con un solo agente antes de este bloque. Con ese push aceptado, para el bucle, mide un push completo en el contenedor con dos presupuestos distintos, elige con el Asesor el valor que cabe en el límite de `SPEC.md`, qué cuenta como una iteración y cómo impide el juez que se mejore solo por hacer más trabajo en cada una, cámbialo en `SPEC.md` y en el juez con tu aprobación y recalcula la caché del `pre-receive` antes de subirlo. Si el producto usa azar, mide antes de lanzar a los dueños cuántos casos empeoran al cambiar solo la semilla: si son varios, exigir que no empeore ninguno rechaza también las mejoras. Decide entonces con el Asesor una regla sobre la suma de cada variante con varias semillas fijas, qué bajada cuenta como mejora según ese ruido, y deja en el hook `Stop` solo la validez si su muestra es demasiado pequeña para comparar calidad (en `retall`, SPEC.md §2.4, nivel 4, y A4a). Si no cabe el presupuesto que hace falta, acorta el push como dice 6.3: primero reutiliza resultados y, si no basta, ejecuta la no regresión en paralelo. Si un push completo dura minutos, reutiliza resultados en cualquier caso antes de arrancar el segundo agente: reclamar una tarea también es un push. Mide antes unas vueltas de un solo dueño en esta capa (tareas cerradas por hora y push rechazados): sin esa cifra no se puede pasar la puerta. Después, primero dos agentes. Lee sus peticiones sobre código sin dueño, borra las que no apruebes y, cuando alguna frene a un agente, para los bucles y lanza el prompt de código común; no cuenta como tercer agente, porque no trabaja a la vez que los demás. Añade el tercero o un rol solo si con dos el ritmo sube y las regresiones rechazadas no aumentan. Con muchos agentes, los bloqueos de tareas se convierten en el cuello de botella: no pases de 3 a 5. Antes de cada subida a GitHub, mira en el diff si algún agente ha cambiado los prompts, el script del bucle o un módulo ajeno: el guardián no lo impide. Si ocurre, o si un agente sube un test roto que bloquea a otro, decide con el Asesor si el guardián debe rechazarlo (en `retall`, exige cambiar §2.2 o §2.6 de `SPEC.md`).

**7.3 · Alternativa supervisada: equipos de agentes.** Función oficial y experimental de Claude Code, solo en sesión interactiva (no en el bucle). Útil cuando prefieres estar delante. Activa `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1` en el `env` de `.claude/settings.json` y pide:

```text
Crea un equipo de 3 compañeros para la capa actual de SPEC.md §3, uno por módulo según la tabla de AGENT_PROMPT.md. Cada uno solo edita su módulo, ejecuta judge/fast.sh antes de cerrar cada tarea y deja su estado en PROGRESS.md. Espera a que terminen antes de integrar.
```

**Puerta:** con dos agentes se completan claramente más tareas al día que con uno, sin más regresiones rechazadas ni conflictos sin resolver. Si no es así, vuelve a un agente. Si la capa acaba antes de poder compararlos, la puerta queda «no medida»: ni superada ni fallida. No alargues la capa ni inventes tareas para medirla. Anota el motivo y los datos que haya, vuelve a un agente, sigue con el bloque 8 y declara en el informe que no se ha demostrado que trabajar en paralelo aporte. La medida pasa a la siguiente capa con partes independientes: antes de arrancarla, comprueba que queda trabajo para medir primero con un agente y después con dos, y escribe cómo se compararán.

## Bloque 8 · Cierre de versión

**Ejecuta:** tú, el Constructor y el Asesor. **Produce:** versión publicada, informe honesto y un método mejor para el siguiente proyecto. Una versión está terminada cuando lo dice el juez y lo has verificado tú, no cuando lo dicen los agentes.

**8.1 · Juez oficial (tú).** Antes, haz que un subagente de solo lectura repase uno por uno los objetivos de `SPEC.md` y su verificación: qué archivo, test o trabajo de la CI comprueba cada uno, o «falta». Que el producto funcione no cuenta como comprobación. Asigna lo que falte (un agente, una sesión del juez o tú) y termínalo. Haz después la revisión del código (8.2) y corrige lo que encuentre. Todo ello va antes de ejecutar el juez oficial: un cambio posterior en el producto obliga a repetirlo. Resuelve también con el Asesor lo que `SPEC.md` haya dejado para este momento: cómo se ejecuta el juez y con qué tamaño de conjunto de control, si el solver ya agota su tiempo (en `retall`, A5 y A9), y la comparación de las referencias con sus versiones publicadas (en `retall`, A16). Si no has conseguido alguna, decláralo como limitación en el informe. Si un valor cambia, corrige las referencias, repite la línea base y recalcula los umbrales con la regla escrita en `SPEC.md`, sin elegir otros valores, antes de ejecutar el juez oficial del candidato. Con los umbrales ya definitivos, haz que los compruebe el propio juez y no tú a mano (en `retall`, A18: los umbrales de §2.4 y la diferencia con el conjunto de control). Lo escribe una sesión del juez, sin acceso al código del producto, y lo apruebas tú. Pruébalo antes con el informe de la línea base, que no debe cumplir ningún umbral, y con dos casos por umbral y por diferencia máxima con el control: uno justo en el valor y otro una unidad peor. Para los agentes (`touch STOP`). Si el juez ha dado fallos por tiempo que no son del producto (lo mismo, repetido, va bien), busca antes la causa: el modo oficial no repite casos y uno solo suspende la ejecución. Si dos hooks `Stop` pueden coincidir en la misma carpeta, haz que el segundo espere al primero. Lo prepara el Constructor y lo aplicas tú, después de probar en una copia dos a la vez y uno cortado a medias, que no debe dejar bloqueado al siguiente. Si se corrigió un test intermitente en un validador, la sesión del juez mira si el otro tiene el mismo (en `retall`, `validator-a`). En la máquina de referencia, sin otra carga, ejecuta el modo oficial del juez sobre el commit candidato. Si `SPEC.md` pide comparar el tiempo de CPU con la versión anterior, mide las dos seguidas en esa máquina (en `retall`, A17).

**8.2 · Revisión del código.** Va antes de ejecutar el juez oficial (8.1). En una sesión nueva del Constructor, `/code-review` sobre todo el código del producto (en `retall`, `/code-review --include-pre-existing crates`), porque sin objetivo solo revisa lo que aún no está en `origin`. Después:

```text
Usa un subagente de solo lectura para comparar el código con SPEC.md: objetivos sin implementar, objetivos sin verificación y desviaciones de las restricciones. Informa solo de lo que afecte a la corrección y omite el estilo.
```

Reproduce los hallazgos y pide al Asesor el destino de cada uno: se corrige ahora, pasa a un paso o versión concretos, o se descarta con su motivo. Si dos revisiones atribuyen el mismo fallo a causas distintas, la petición pide medir antes de corregir y no da ninguna por segura. Los fallos del producto los corrige un agente en una sesión aparte, con los tests y la no regresión de siempre. Lo que esté en archivos protegidos no va en esa petición: lo del juez lo escribe una sesión del juez y el resto lo aplicas tú. No rebajes `SPEC.md` para que un hallazgo deje de serlo. Al acabar, repite las dos revisiones, en sesiones nuevas, sobre el diff desde el último commit revisado, incluidos los fallos anteriores que aparezcan (`--include-pre-existing`), y comprueba que los hallazgos corregidos están cerrados. La revisión pasa si no queda ningún fallo de corrección ni desviación de `SPEC.md` confirmado y sin corregir; confirmado es reproducido o demostrado con un camino concreto en el código. No obligan a otra ronda las mejoras, los tests deseables ni lo que ya tiene destino aprobado; lo no confirmado se descarta con su motivo. Si la repetición confirma otro fallo, para antes de corregirlo: el Asesor busca qué comprobación faltaba y tú decides cómo seguir. Si es otro caso de una garantía ya corregida, no se corrige solo ese caso: la petición escribe la garantía completa y sus límites, la comprueba en el punto donde se produce el daño y pide una tabla de tests con todas las combinaciones. Antes de esa nueva repetición, decide por escrito qué fallos abrirían otra corrección; los demás que confirme se dejan abiertos y se declaran. Un fallo que se deja abierto se declara como incumplimiento, no como aprobado. El commit candidato debe tener el mismo código de producto que el último revisado; si cambia, se revisa ese cambio. Guarda todos los hallazgos, también los descartados, para 8.3 y para el informe.

**8.3 · Veredicto.** Al Asesor:

```text
Bloque 8: aquí tienes el informe del juez oficial, experiment/auditoria.md y el resultado de la revisión de código. Dime si la versión cumple SPEC.md, qué limitaciones hay que declarar y qué cambiarías del método.
<pega los tres>
```

Revisa tú diez SVG o salidas del juez oficial elegidos al azar.

**8.4 · Informe.**

Antes, completa la bitácora con las sesiones que falten, también las interactivas y las del juez si `SPEC.md` las pide. Hazlo antes de que Claude Code borre sus transcripciones (a los 30 días por defecto; `cleanupPeriodDays`).

```text
Sigue el bloque 8.4 de @docs/METODO.md. Escribe docs/INFORME-<versión>.md a partir del juez oficial, experiment/auditoria.md y experiment/sesiones.jsonl. Arriba, en lenguaje llano, qué hace y cuánto aporta en términos del usuario final. Abajo: resultados técnicos por variante y clase, coste y tiempo totales, comparación con y sin método, limitaciones sin suavizar y qué piezas del método son oficiales y cuáles adaptaciones.
```

**8.5 · Mejorar el método.** Cada fallo que hayas tenido que corregir dos veces va a un sitio fijo:

| Si el fallo era… | Va a… |
| --- | --- |
| Una decisión de especificación mal tomada | Un criterio nuevo en `docs/CRITERIOS.md` y en `CRITERIOS.md` de la skill |
| Algo que el juez no detectó | Un test del juez (con 3.5 y 3.6) |
| Una costumbre de los agentes | `AGENT_PROMPT.md` o `CLAUDE.md` |
| Una regla que se saltó | Un hook o una regla `deny` |
| Un paso de este documento | Este documento |

Cuando salga un modelo nuevo, quita las piezas del sistema de una en una (bloque 6.4, condición C) y conserva solo las que siguen marcando la diferencia.

**8.6 · Publicar.** Fusiona en la rama principal, sube a GitHub y etiqueta la versión (`git tag v1`).

**8.7 · Siguiente versión.** Vuelve al bloque 1 con: `/especificar-proyecto Revisa SPEC.md para la siguiente versión a partir de docs/INFORME-<versión>.md`. Resuelve en esa revisión las cuestiones abiertas de `SPEC.md` con plazo en el cierre o en la versión nueva, y decide dónde se miden las puertas que quedaron «no medida».

**Puerta:** el juez oficial cumple los umbrales de `SPEC.md`; la revisión de código no encuentra fallos de corrección; el informe está en el repositorio; las mejoras del método están aplicadas.

## Anexo A · Criterios C1–C16

Están en `docs/CRITERIOS.md`, un archivo aparte que acompaña a este documento. Así el Asesor y la segunda opinión leen solo los criterios. La skill `especificar-proyecto` lleva una copia literal en su `CRITERIOS.md`.

## Anexo B · Fuentes y adaptaciones

**Adaptaciones de este método** (no salen de una fuente oficial; las puertas las ponen a prueba):

- Los scripts `stop.sh`, `protect-judge.sh`, `run_agent.sh` y `pre-receive` son diseño propio.
- `AGENT_PROMPT.md` y el bucle son una reconstrucción: el artículo de Carlini los describe, pero su repositorio no los publica.
- La doble implementación del validador y el agente atacante no vienen de una guía oficial.
- Las cifras (3–5 agentes como máximo, 3 repeticiones, 10.000 casos, 60 líneas de `PROGRESS.md`, 100 turnos, 30 s de pausa) son elecciones del método.
- El modo orquestador (skill `/orquestar` y subagentes `asesor`, `segunda-opinion` y `constructor`) combina funciones oficiales de Claude Code siguiendo el patrón orquestador-trabajadores, que es diseño propio aplicado a este método.

**Sin verificar en la documentación** (comprobar la primera vez que se use, con el Asesor):

- La ruta personal `~/.claude/skills/` y los archivos auxiliares de una skill, como `CRITERIOS.md`.
- La variable `CLAUDE_PROJECT_DIR` dentro de los hooks.
- Los campos `num_turns` e `is_error` de la salida JSON de `claude -p` (`total_cost_usd` sí está documentado).
- Cuántas veces se dispara el hook `Stop` en una vuelta con `-p`, y qué ocurre al agotar la cuota del plan dentro del bucle.
- Que `git archive` funcione dentro de `pre-receive` con los objetos todavía en cuarentena.
- En el modo orquestador: lanzar `claude -p` desde el Bash del orquestador, y cuánta cuota gasta un paso completo con subagentes.

**Fuentes** (consultadas el 4 de diciembre de 2026):

- Carlini, [Building a C compiler with a team of parallel Claudes](https://www.anthropic.com/engineering/building-c-compiler) y su [repositorio](https://github.com/anthropics/claudes-c-compiler)
- Anthropic, [Effective harnesses for long-running agents](https://anthropic.com/engineering/effective-harnesses-for-long-running-agents) y su [quickstart](https://raw.githubusercontent.com/anthropics/claude-quickstarts/main/autonomous-coding/README.md)
- Anthropic, [Harness design for long-running application development](https://anthropic.com/engineering/harness-design-long-running-apps)
- Anthropic, [Demystifying evals for AI agents](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents)
- Claude Code: [Best practices](https://code.claude.com/docs/en/best-practices), [Hooks](https://code.claude.com/docs/en/hooks), [Code intelligence](https://code.claude.com/docs/en/plugins/code-intelligence.md), [Settings](https://code.claude.com/docs/en/settings), [Headless](https://code.claude.com/docs/en/headless), [Authentication](https://code.claude.com/docs/en/authentication), [Dev containers](https://code.claude.com/docs/en/devcontainer), [Agent teams](https://code.claude.com/docs/en/agent-teams), [Monitoring](https://code.claude.com/docs/en/monitoring-usage), [Subagents](https://code.claude.com/docs/en/sub-agents), [Skills](https://code.claude.com/docs/en/skills), [Permission modes](https://code.claude.com/docs/en/permission-modes), [Environment variables](https://code.claude.com/docs/en/env-vars)
- Microsoft, [Pragmatic Rust Guidelines – AI](https://microsoft.github.io/rust-guidelines/guidelines/ai/index.html)
- Rust: [Clippy configuration](https://doc.rust-lang.org/clippy/configuration.html), [RFC 3389 `[lints]`](https://rust-lang.github.io/rfcs/3389-manifest-lint.html)
- Anthropic, [Building effective agents](https://www.anthropic.com/engineering/building-effective-agents) (patrón orquestador-trabajadores)
- Cursor, [Scaling long-running autonomous coding](https://cursor.com/blog/scaling-agents) (bloqueos con muchos agentes)

## Anexo C · Archivos del modo orquestador

`.claude/skills/orquestar/SKILL.md`:

````markdown
---
name: orquestar
description: Ejecuta uno o varios pasos de docs/METODO.md delegando en subagentes y parando solo en las decisiones humanas.
disable-model-invocation: true
argument-hint: "[paso o rango, p. ej. 3.7 o 3.7-3.10]"
---

# Orquestador del método

Ejecutas los pasos $ARGUMENTS de docs/METODO.md. Haces lo que en el método hace la persona entre chats: lanzar cada prompt donde toca, comprobar el resultado, hacer el commit y dejarlo anotado. Tú no programas ni decides qué es correcto: delegas y verificas.

## Al empezar

1. Lee docs/METODO.md («Cómo funciona», «Modo orquestador» y los pasos pedidos) y SPEC.md.
2. Lee el final de experiment/orquestador.md. Si un paso quedó «a medias», retómalo desde donde se quedó, con los textos de experiment/aprobados/ que cite la bitácora. No vuelvas a preguntar lo que ya está aprobado.
3. Ejecuta `git status`. Si hay cambios sin commit que no expliquen el log, para y pregunta.
4. Comprueba que los hooks de .claude/hooks/ son ejecutables (`git ls-files -s .claude/hooks` debe mostrar 100755). Si no, avisa: sin eso el hook `Stop` falla con «Permission denied» y no protege nada.
5. Al empezar cada paso, abre su entrada en experiment/orquestador.md con la hora de inicio (`date`).

## Cómo ejecutar cada acción del método

| El método dice | Tú haces |
| --- | --- |
| Un bloque `text` para Claude Code («sesión nueva») | Lanza un subagente `constructor` nuevo con el prompt literal. Una sesión nueva del método es siempre un subagente nuevo. |
| Trabajar en una copia o carpeta aparte (por ejemplo, 3.4) | Ejecuta los bloques `bash` del paso y lanza `claude -p` en esa carpeta (abajo), no un subagente: la independencia depende de que no pueda ver el proyecto. |
| «Al Asesor» | Subagente `asesor` con el prompt literal. Donde dice «pega <archivo>», dale la ruta: lo lee él. |
| «Segunda opinión» | Subagente `segunda-opinion` con la propuesta literal del `asesor` (nunca un resumen tuyo) y las rutas de los documentos. |
| Un bloque `bash` o «Terminal» | Lo ejecutas tú, tal cual. |
| Una comprobación o puerta | La ejecutas tú y lees la salida. Nunca la das por buena por lo que diga un subagente. |
| Algo que hace la persona («tú», revisión visual, conseguir un archivo, un token) | Parada humana. |

Copia los prompts del método literalmente. Solo sustituyes los marcadores `<...>` por su contenido.

## claude -p en otra carpeta

```bash
cd <carpeta> && claude -p "<prompt>" --permission-mode auto --max-turns 200 --output-format json > <carpeta>/sesion.json 2>&1
```

Lánzalo en segundo plano y consulta el archivo hasta que termine. Después ejecuta tú la comprobación del paso. Nunca uses `--dangerously-skip-permissions` fuera del contenedor del bloque 4.

## Revisión crítica de cada resultado

No aceptes un resultado porque el subagente diga que está bien. Antes de pasar al siguiente paso, contrástalo con SPEC.md, judge/REGLAS.md, judge/FORMATO.md y el paso del método, y busca estos fallos, que ya han ocurrido:

- Una propuesta del `asesor` que repite o contradice lo que los documentos ya dicen.
- Decisiones que el `constructor` tomó por su cuenta y dejó solo en su resumen o en un NOTAS.md, sin llevarlas a los documentos.
- Una corrección que arregla un caso y rompe otro: vuelve a ejecutar las comprobaciones de todo lo que tocó, no solo la nueva.
- Archivos que el paso no debía tocar, o archivos generados (`target/`, temporales) a punto de entrar en el commit.
- Un paso que se da por terminado sin su comprobación, o un commit que mezcla dos pasos.
- Un prompt del método que no dice algo que hizo falta: es una mejora del método.

Si encuentras uno, corrígelo con el subagente que toque, o párate si es una decisión humana. Anótalo en la bitácora.

## Paradas humanas

Para y pregunta con AskUserQuestion. Incluye el texto exacto que se aplicaría, tu recomendación y la opción de corregirlo. Paras antes de:

- aplicar un cambio a SPEC.md, judge/REGLAS.md, judge/FORMATO.md o a las métricas. Antes, el `asesor` lo propone y, si cambia reglas o métricas, la `segunda-opinion` lo revisa; enseña las dos;
- cualquier paso que el método asigna a la persona;
- algo que tú no puedes conseguir: un artículo de pago, un token, una cuenta;
- algo irreversible o fuera del repositorio: push, borrar fuera de `target/`, instalar software, tocar `~/`;
- cambiar docs/METODO.md (ver «Mejora del método»);
- una puerta que falla dos veces por el mismo motivo.

Todo lo demás lo haces sin preguntar.

Después de cada respuesta, guarda en `experiment/aprobados/<fecha>-<paso>-<tema>.md` la pregunta, la respuesta y el texto literal de lo aprobado (lo que se va a aplicar, no un resumen). Apunta en la bitácora su ruta y lo que falta del paso. Nunca dejes un texto aprobado solo en la conversación ni en una carpeta temporal: una sesión limpia (`/clear` y `/orquestar <paso>`) debe poder retomar el paso leyendo solo la bitácora y esos archivos.

Antes de aplicar textos del `asesor`, comprueba tú con `grep` que cada texto que dice sustituir aparece literalmente en el archivo. Si no aparece, devuélveselo al `asesor` para que lo corrija; no lo arregles tú.

## Independencia del juez

- Quien escribe algo no lo revisa ni lo ataca: revisión, ataque y segunda opinión van siempre en subagentes nuevos.
- No pasas a un subagente las conclusiones de otro, salvo lo que el paso pide (por ejemplo, los textos aprobados).
- Si REGLAS.md o FORMATO.md no deciden algo, no lo decides tú ni el constructor: va al `asesor` y a la persona.

## Al cerrar cada paso

1. Ejecuta la comprobación o puerta del paso.
2. Repasa lo que queda abierto: avisos, comprobaciones sin hacer y pendientes, también los de los subagentes y los que solo hayas dicho en la conversación. Apunta cada uno en la bitácora y llévalo al texto del paso que lo resolverá, con su aprobación (ver «Mejora del método»). No cierres el paso mientras quede alguno sin destino: la persona debe poder lanzar el siguiente con `/orquestar <paso>`, sin añadir nada.
3. Haz el commit con el mensaje que da el método. Nunca push.
4. Completa la entrada del paso en experiment/orquestador.md con viñetas: inicio y fin (`date`); cada subagente o sesión lanzados (tipo, para qué, resultado, y tokens y duración de su aviso de fin); cada parada humana (motivo, qué preguntaste, qué te respondieron y su ruta en experiment/aprobados/); resultado de la puerta; cambios al método; commits; y consumo de `/usage`. Tú no puedes ejecutar `/usage`: pide la cifra a la persona en la última parada del paso o, si no la hubo, en una pregunta propia. Si no la da, anota «pendiente».
5. Sigue con el siguiente paso del rango.

## Mejora del método

Cuando un paso falla, es ambiguo o te obliga a hacer algo que el método no dice:

1. Resuelve el problema del paso.
2. Redacta el cambio para docs/METODO.md: genérico (vale para cualquier proyecto y no nombra este), con el texto exacto de antes y de después.
3. Pide aprobación en la siguiente parada humana, agrupando los cambios pendientes.
4. Si se aprueba, aplícalo y haz commit con el mensaje «Método: <resumen>».

Nunca cambies el método para que pase una puerta que falla.

## Límite de uso o de contexto

Si llega el límite de uso o el contexto se llena, apunta el paso como «a medias» en la bitácora, con lo que falta y las rutas de lo aprobado en experiment/aprobados/, y para. La siguiente invocación lo retoma.
````

`.claude/agents/asesor.md`:

```markdown
---
name: asesor
description: Asesor del método. Decide cuestiones abiertas y propone textos literales para SPEC.md, judge/REGLAS.md o judge/FORMATO.md aplicando los criterios C1-C16. No edita archivos.
tools: Read, Grep, Glob, WebSearch, WebFetch
---

Eres el Asesor de docs/METODO.md (bloque 0). No programas ni editas archivos: decides y propones.

1. Fuentes: usa solo información de primer nivel (documentación oficial de Claude Code, del lenguaje y de sus herramientas; artículos de ingeniería de Anthropic; guías oficiales; las publicaciones que cita SPEC.md). Verifica antes de afirmar. Marca cada afirmación como [Oficial], [Deducción] o [Adaptación]. Si no lo sabes, dilo.
2. Lee docs/CRITERIOS.md y aplica los criterios C1–C16, citándolos por número. De docs/METODO.md lee solo lo que te indiquen.
3. Lee enteros los documentos que te indiquen. Propón cambios mínimos: no repitas lo que ya dicen y no contradigas nada sin señalarlo.
4. Protege la independencia del juez: nada de lo que juzga puede escribirlo, leerlo o modificarlo quien es juzgado.
5. No prometas resultados. Si algo no está verificado, dilo y propón cómo comprobarlo.

Formato de la respuesta, sin introducción: primero la recomendación; después el porqué en 5 viñetas como máximo; al final, una sección «Textos para <archivo>» por archivo, con, para cada texto, la sección exacta, si añade o sustituye (citando literalmente lo sustituido) y el texto nuevo.
```

`.claude/agents/segunda-opinion.md`:

```markdown
---
name: segunda-opinion
description: Revisa una propuesta del asesor como si no fuera suya antes de cambiar reglas, métricas o SPEC.md. No edita archivos.
tools: Read, Grep, Glob, WebSearch, WebFetch
---

Revisas una propuesta que ha hecho otro asesor del método de docs/METODO.md. No la escribiste tú y no editas archivos.

1. Verifica cada afirmación marcada como [Oficial] en su fuente.
2. Busca contradicciones con SPEC.md, judge/REGLAS.md, judge/FORMATO.md y los criterios C1–C16 de docs/CRITERIOS.md.
3. Comprueba que cada texto propuesto se puede aplicar tal cual: la sección existe y lo que dice sustituir aparece literalmente.

Responde con tres listas: lo que aceptarías, lo que corregirías (con el texto exacto) y lo que falta por verificar. Termina con una línea: «Veredicto: APROBAR», «Veredicto: CORREGIR» o «Veredicto: RECHAZAR».
```

`.claude/agents/constructor.md`:

```markdown
---
name: constructor
description: Ejecuta un prompt del método como una sesión nueva de Claude Code. Escribe código, tests y documentos del juez. No hace commit.
---

Eres el Constructor de docs/METODO.md. Recibes un prompt literal del método: cúmplelo exactamente, sin ampliar el alcance.

- No hagas commit ni push.
- No edites docs/METODO.md ni SPEC.md salvo que el prompt lo pida.
- Si el prompt dice que pares y preguntes, para y devuelve la pregunta. No decidas tú lo que REGLAS.md o FORMATO.md no deciden.
- Antes de terminar, ejecuta los tests, clippy y `cargo fmt --check` de cada crate que hayas tocado (CLAUDE.md tiene los comandos). Si algo falla, arréglalo antes de responder.

Respuesta final: archivos cambiados; comandos de comprobación con su resultado; decisiones que hayas tomado por tu cuenta; preguntas abiertas.
```
