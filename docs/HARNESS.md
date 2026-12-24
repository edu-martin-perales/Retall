# Harness

El bloque 5 de `docs/METODO.md`: el bucle de un agente y el repositorio compartido con su guardián.

| Archivo | Qué hace |
| - | - |
| `AGENT_PROMPT.md` | Prompt de cada vuelta. Lleva la capa actual: cámbiala al cambiar de capa |
| `run_agent.sh` | Bucle: `git pull`, una sesión de `claude -p`, una línea en `sesiones.jsonl`. Solo dentro del contenedor |
| `PROGRESS.md`, `current_tasks/` | Estado del trabajo y tareas reclamadas. Los escriben los agentes |
| `intentos/<AGENT_ID>.md` | Estado de cada dueño, intentos hechos y contador de intentos seguidos sin mejora |
| `herramientas/pasar-sesiones.py` | Pasa las sesiones del bucle a la bitácora, `experiment/sesiones.jsonl`. Solo en tu ordenador |
| `judge-hooks/pre-receive` | Guardián de `../retall-upstream.git`. Solo lo cambias tú |

## Crear el repositorio compartido (en tu ordenador)

Lee `propuesta-judge-hooks/pre-receive` y cópialo:

```bash
mkdir -p judge-hooks && cp propuesta-judge-hooks/pre-receive judge-hooks/pre-receive && chmod +x judge-hooks/pre-receive
```

Borra `propuesta-judge-hooks/` y haz commit. Después, con todo confirmado:

```bash
git clone --bare . ../retall-upstream.git
cp judge-hooks/pre-receive ../retall-upstream.git/hooks/pre-receive
chmod +x ../retall-upstream.git/hooks/pre-receive
git -C ../retall-upstream.git config receive.denyNonFastForwards true
```

La última línea rechaza los push forzados, también los tuyos: un commit aceptado no se descarta, se revierte con `git revert`.

Si cambias `judge-hooks/pre-receive`, repite el `cp` y el `chmod`: el repositorio compartido usa su copia.

## Montaje en el contenedor

`.devcontainer/devcontainer.json` monta `../retall-upstream.git` en `/upstream/retall.git`, con `hooks/` y `config` en solo lectura para que un agente no pueda cambiar ni desactivar el guardián. Tu carpeta del proyecto, en `/workspace`, también está en solo lectura. El repositorio compartido tiene que existir antes de crear el contenedor; si no, Docker falla al montarlo.

Después de crearlo, vuelve a crear el contenedor:

```bash
devcontainer up --workspace-folder . --remove-existing-container
```

## Lanzar un agente (dentro del contenedor)

El agente trabaja en su propio clon del repositorio compartido:

```bash
git clone /upstream/retall.git ~/retall && cd ~/retall
AGENT_ID=1 LOG_DIR=/logs ./run_agent.sh
```

El modelo (`claude-sonnet-5-6`) y el esfuerzo (`high`) están fijados en `run_agent.sh`, porque los valores por defecto pueden cambiar y las vueltas dejarían de ser comparables. Para otra prueba, `MODELO=... ESFUERZO=...` delante de la orden.

Para pararlo al acabar la vuelta, `touch ~/retall/STOP`. Para volver a arrancar, borra `STOP`. El clon vive en el contenedor: se pierde al volver a crearlo, así que lo que no se haya subido también.

Cada vuelta deja en `/logs` (`../retall-logs` en tu ordenador) el JSON de la sesión, su `.err` y una línea en `sesiones.jsonl`.

## Pasar las sesiones a la bitácora (en tu ordenador)

```bash
herramientas/pasar-sesiones.py --intervenciones <n>
```

Añade a `experiment/sesiones.jsonl` las sesiones de `../retall-logs/sesiones.jsonl` que falten, con los campos de SPEC.md §6. Puedes repetirlo: no duplica ni cambia las líneas que ya están. Necesita `python3` y `git`. Después, haz commit de la bitácora.

| Campo | De dónde sale |
| - | - |
| `fecha` (fin de la sesión), `agente`, `coste_usd`, `segundos`, `turnos`, `error` | La línea de `run_agent.sh` |
| `session_id`, `modelo` (lista), `busquedas_web` | El JSON de la sesión |
| `capa` | `AGENT_PROMPT.md` en el commit de partida, o `--capa` |
| `commit_inicio`, `commits_aceptados` | `../retall-upstream.git`: los commits de `agente-<ID>` en la rama compartida con fecha dentro de la sesión, del más nuevo al más viejo |
| `no_regresion` | `regression-cache/` del último de esos commits que tenga resultados: commit, modo, conjunto, semilla, límite y métricas totales de cada variante, sin el desglose por clase |
| `esfuerzo`, `tests` | La línea de `run_agent.sh`; en las anteriores al 6.1 no constan. `--esfuerzo` y `--tests` los sustituyen |
| `intervenciones_humanas`, `fuentes_no_oficiales` | No constan en los datos: `--intervenciones` y `--fuentes` |

- Lo que no se sabe queda como `null`; al acabar, el script dice qué campos son en cada sesión. Una sesión sin commits aceptados tiene `no_regresion` en `null`.
- Los argumentos valen para todas las sesiones que se añadan en esa ejecución. Si no son iguales en todas, pásalas por separado, a medida que acaben, o corrige la línea a mano.
- Una sesión cuyo log no era JSON pasa sin coste ni modelo, y con un aviso. Con avisos, el script termina con código 1.

## Subir y bajar tus cambios (en tu ordenador)

Los agentes suben a `../retall-upstream.git`, nunca a GitHub.

```bash
git pull ../retall-upstream.git main
RETALL_CLASS="$PWD/judge/datos/instancias/CLASS" git push ../retall-upstream.git main
```

El guardián necesita `RETALL_CLASS`, con una ruta absoluta. En el contenedor ya está definida.

Tú subes a GitHub cuando apruebas. Antes, con tus cambios confirmados, revisa lo que cambia en los archivos protegidos:

```bash
git fetch origin
git diff origin/main..HEAD -- judge judge-hooks .claude .github .devcontainer SPEC.md rust-toolchain.toml clippy.toml Cargo.toml
```

Todo lo que salga tiene que ser un cambio tuyo o que hayas aprobado. En `Cargo.toml`, los agentes pueden cambiar todo menos `[workspace.lints]` y `[profile.*]`.

Antes de subir a GitHub, comprueba con semillas que los agentes no usan que lo ganado no es suerte. Compila el solver de origin/main en una carpeta aparte y mídelo con el juez actual:

```bash
RETALL_SOLVER=<carpeta>/target/release/retall judge/regression.sh /tmp/a.json --semillas 101,102,103
judge/regression.sh /tmp/b.json --semillas 101,102,103
judge/compare.sh /tmp/a.json /tmp/b.json
```

Una subida pequeña puede ser azar. Si alguna variante tiene en su línea SUMA dif=+22 o más, no subas: repítelo con otras tres semillas y, si se confirma, busca qué commit la trajo.

## Cuando un dueño para: «terminada» o «estancada»

Lo dice `intentos/<AGENT_ID>.md`. No es el veredicto. Con el código del dueño ya leído en el diff y en un clon limpio de ese commit, repite su medida en tu ordenador (aquí, el dueño 1), con `RETALL_CLASS` definida como ruta absoluta:

```bash
AGENT_ID=$(echo {0..49} | tr ' ' ,) judge/fast.sh --variantes libre-fija,libre-90
```

- **Terminada:** si se confirma, el veredicto lo da `judge/oficial.sh`, que solo ejecutas tú (antes, SPEC.md A5).
- **Estancada:** lee sus intentos y decide: juez oficial, otra orientación en `PROGRESS.md` o dejarlo parado.

Para que siga, pon `Estado: en curso` y el contador a 0 en su archivo, súbelo al repositorio compartido, borra `STOP` en su clon y vuelve a lanzar el bucle.

## Bloquear los push de agentes (`BLOQUEADO`)

**Cuándo.** La CI detecta una regresión que el guardián había aceptado (SPEC.md, O5).

**Cómo.** En tu ordenador, crea el archivo en la raíz del repositorio compartido y para el bucle de cada contenedor:

```bash
touch ../retall-upstream.git/BLOQUEADO
for c in $(docker ps -q --filter "label=retall.agente"); do
  docker exec -u agente "$c" touch /home/agente/retall/STOP
done
```

Llega a todos los contenedores en marcha con la etiqueta `retall.agente`, sea cual sea su número (`docs/CONTENEDOR.md`, «Varios agentes a la vez»). Si usas el contenedor sin etiqueta, páralo aparte: `devcontainer exec --workspace-folder . touch /home/agente/retall/STOP`. `STOP` no corta la vuelta en curso: el bucle termina al acabarla.

**Qué hace.** Mientras exista `BLOQUEADO`, el guardián rechaza todo push que traiga commits de `agente-*`. Los tuyos pasan, con las comprobaciones de siempre, así que puedes subir la corrección o la reversión. La CI no lo mira.

**Cuándo se borra.** Cuando la regresión esté corregida o revertida y se sepa por qué pasó:

```bash
rm ../retall-upstream.git/BLOQUEADO
for c in $(docker ps -q --filter "label=retall.agente"); do
  docker exec -u agente "$c" rm -f /home/agente/retall/STOP
done
```

Después vuelve a lanzar los bucles que estaban en marcha.

## Qué rechaza el guardián

- Cualquier push con commits de `agente-*` mientras exista `BLOQUEADO`.
- Un commit de `agente-*` que toca archivos protegidos (SPEC.md §2.2) o las secciones `[workspace.lints]` o `[profile.*]` de `Cargo.toml`. También un merge o un push forzado de agentes que deshace un cambio protegido ya aceptado.
- Una dependencia directa fuera de la lista blanca (SPEC.md §4.1).
- Un crate sin `[lints]` con solo `workspace = true`, fuera del workspace, de tipo proc-macro o con `build.rs`.
- Un `#[allow]` o `#[expect]` fuera de los tests que no lleve `reason` o no figure en `judge/EXCEPCIONES.md`. Cada entrada es una línea `- <ruta>: <atributo>`, con el atributo en una sola línea; el mensaje de rechazo la da ya escrita.
- Un commit en el que Clippy falla.
- Una variante cuya suma de planchas (3 semillas) sube frente al commit anterior de la rama, una solución válida que pasa a inválida o una variante que gasta más de 120 s de CPU (SPEC.md §2.4 y A4a). El resultado de un commit rechazado no se guarda: repetir el push vuelve a medir. Una rama nueva no tiene con qué compararse y no pasa esta comprobación.

Los resultados del juez se guardan por commit en `../retall-upstream.git/regression-cache/`. El primer push calcula también el commit anterior, así que tarda cerca del doble. Si solo cambian rutas de SIN_EFECTO (en el propio guardián), copia el resultado anterior: reclamar una tarea no ejecuta el juez. Si cambias el presupuesto o las semillas, recalcula antes la caché del último commit aceptado (SPEC.md A4a) o el push se rechazará.

## Límites

- El guardián se ejecuta con el usuario de quien hace el push. Un agente que suba desde el contenedor podría falsificar el autor de un commit o la caché, cambiar las ramas del repositorio compartido o borrar `BLOQUEADO`. Evita errores, no ataques: por eso revisas el diff antes de subir a GitHub, y la CI recalcula la no regresión sin usar la caché.
- El juez oficial ejecuta el solver con tu usuario, así que un solver malicioso podría leer la semilla del conjunto de control (`~/.retall-control`, SPEC.md A9). Lo cubre la revisión del código antes de ejecutarlo, no los permisos.
- `#[allow]` se busca en el texto de los `.rs`. No ve los que construye una macro.
- Un agente puede leer `judge/validator-*/` con una orden de terminal. Las reglas `deny` cubren las herramientas de archivos de Claude Code y algunas órdenes que reconoce, pero no una búsqueda recursiva, `git show` ni un programa que abra los archivos. Se acepta: el juez compila los validadores en el clon con el mismo usuario, y una barrera sobre el texto de las órdenes dejaría pasar esos casos y bloquearía otros legítimos. Lo limitan el prompt, que las reglas del juez son públicas (`judge/REGLAS.md`), que los agentes no pueden cambiar los validadores y la revisión del diff. Antes de subir a GitHub, busca rastros en las transcripciones de los contenedores en marcha:

  ```bash
  for c in $(docker ps -q --filter "label=retall.agente"); do
    docker exec -u agente "$c" grep -rhoE '.{0,80}validator-[ab].{0,80}' /home/agente/.claude/projects
  done
  ```

  Son menciones, y hay que mirarlas: las de compilar o probar el juez son normales, y un `cat` con comodines puede no dejar ninguna. Si un agente ha leído código de los validadores, para su bucle, no subas sus commits posteriores sin revisarlos y vuelve a decidir si hace falta una barrera.
