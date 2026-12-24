# Contenedor aislado

El contenedor del bloque 4 de `docs/METODO.md`. Su configuración está en `.devcontainer/`:

| Archivo | Qué hace |
| - | - |
| `devcontainer.json` | Imagen, feature de Claude Code, montajes, variables y arranque |
| `devcontainer-lock.json` | Fija la versión de la feature de Claude Code |
| `Dockerfile` | Rust 1.100.1 (el de `rust-toolchain.toml`) con sus componentes, jq y el usuario `agente`, sin privilegios de root |
| `retall-firewall.sh` | Firewall: solo la API de Anthropic, su autenticación (`platform.claude.com`, `claude.ai`) y crates.io |
| `post-start.sh` | En cada arranque: firewall, `git config user.name "agente-$AGENT_ID"` y comprobación del toolchain |
| `.env` | `CLAUDE_CODE_OAUTH_TOKEN=<token>` (sin comillas). Ignorado por git; nunca se sube |

## Antes de la primera vez (en tu ordenador)

1. Docker Desktop en marcha y la CLI de dev containers: `npm install -g @devcontainers/cli`.
2. El token en `.devcontainer/.env` (METODO.md, 4.1).
3. Los datos del juez descargados: `judge/datos/descargar-class.sh` (deja `judge/datos/instancias/CLASS/`).
4. El repositorio compartido creado en `../retall-upstream.git` (`docs/HARNESS.md`).

Si falta el `.env` o los datos, el contenedor no arranca y lo dice. Si falta el repositorio compartido, Docker falla al montarlo.

## Arrancar

Desde la raíz del repositorio:

```bash
devcontainer up --workspace-folder .
```

La primera vez construye la imagen (unos minutos). Al terminar, el firewall ya está activo: el arranque falla si `https://example.com` es accesible o si no lo son la API de Anthropic y crates.io.

Con otro número de agente (por defecto, 1). `AGENT_ID` se lee de tu terminal al crear el contenedor, no del `.env`, así que hay que recrearlo. Al recrearlo se pierden los clones que haya dentro: sube antes lo que quieras conservar.

```bash
AGENT_ID=2 devcontainer up --workspace-folder . --remove-existing-container
```

## Entrar

```bash
devcontainer exec --workspace-folder . bash
```

O ejecutar un solo comando:

```bash
devcontainer exec --workspace-folder . claude -p "di hola"
```

## Varios agentes a la vez

Un contenedor por agente. Los distingue la etiqueta `retall.agente`: sin `--id-label`, la CLI usa siempre el mismo contenedor para esta carpeta. Cada uno tiene su `AGENT_ID`, su clon y su volumen de configuración de Claude Code; comparten el repositorio compartido, `/logs` y los datos del juez.

| AGENT_ID | Qué es | PROMPT_FILE |
| - | - | - |
| 1 | Dueño del corte libre (tabla de `AGENT_PROMPT.md`) | Ninguno |
| 2 | Dueño de la guillotina de 2 etapas | Ninguno |
| 10 | Rol de código común; solo con los demás bucles parados | `roles/comun.md` |
| 11 | Rol de limpieza; solo con los demás bucles parados | `roles/limpieza.md` |
| 12 | Rol crítico | `roles/critico.md` |

No repitas un `AGENT_ID` en dos contenedores: fija el autor de los commits, la muestra del juez rápido y el nombre de los logs. Tiene que ser un número.

**1. Antes.** Sube al repositorio compartido `AGENT_PROMPT.md` y `roles/` (`docs/HARNESS.md`): los clones solo ven lo que hay en él. Si tienes el contenedor sin etiqueta de «Arrancar», sube lo que quieras conservar de sus clones y bórralo (orden en «Mantenimiento»): también es el agente 1.

**2. Crea los contenedores**, desde la raíz del repositorio. Aquí, dos agentes; para N, amplía la lista:

```bash
for i in 1 2; do
  AGENT_ID=$i devcontainer up --workspace-folder . --id-label retall.agente=$i || break
done
```

Repetir la orden arranca los que estén parados sin perder sus clones. Con `--remove-existing-container` se recrean y se pierden.

**3. Clona el repositorio compartido** en cada uno:

```bash
for i in 1 2; do
  devcontainer exec --workspace-folder . --id-label retall.agente=$i git clone /upstream/retall.git /home/agente/retall || break
done
```

**4. Lanza cada bucle en su propia terminal** y déjala abierta. `AGENT_ID` ya está definido dentro del contenedor.

```bash
devcontainer exec --workspace-folder . --id-label retall.agente=1 bash -c 'cd ~/retall && LOG_DIR=/logs ./run_agent.sh'
devcontainer exec --workspace-folder . --id-label retall.agente=2 bash -c 'cd ~/retall && LOG_DIR=/logs ./run_agent.sh'
```

**Un rol** se crea y se clona igual, con su número, y se lanza con su `PROMPT_FILE`:

```bash
AGENT_ID=11 devcontainer up --workspace-folder . --id-label retall.agente=11
devcontainer exec --workspace-folder . --id-label retall.agente=11 git clone /upstream/retall.git /home/agente/retall
devcontainer exec --workspace-folder . --id-label retall.agente=11 bash -c 'cd ~/retall && LOG_DIR=/logs PROMPT_FILE=roles/limpieza.md ./run_agent.sh'
```

**El código común** (lo que no tiene dueño en la tabla de `AGENT_PROMPT.md`) lo cambia el rol 10. Lánzalo antes que a los dueños si sus módulos no existen, y después cuando haya peticiones «común» en `PROGRESS.md`. Léelas antes y borra las que no quieras: lanzarlo es aprobar las que queden. Para los demás bucles y espera a que acaben su vuelta.

```bash
AGENT_ID=10 devcontainer up --workspace-folder . --id-label retall.agente=10
devcontainer exec --workspace-folder . --id-label retall.agente=10 git clone /upstream/retall.git /home/agente/retall   # solo la primera vez
devcontainer exec --workspace-folder . --id-label retall.agente=10 rm -f /home/agente/retall/STOP
devcontainer exec --workspace-folder . --id-label retall.agente=10 bash -c 'cd ~/retall && LOG_DIR=/logs PROMPT_FILE=roles/comun.md ./run_agent.sh'
```

El bucle se para solo cuando no quedan peticiones. Su permiso para editar código común está en ese prompt: se retira al dejar de lanzarlo. Después, borra `STOP` en los contenedores de los dueños y vuelve a lanzar sus bucles.

**Parar los bucles** al acabar la vuelta en curso. Para volver a lanzarlos, borra antes `STOP` con `rm -f` en lugar de `touch`:

```bash
for i in 1 2; do
  devcontainer exec --workspace-folder . --id-label retall.agente=$i touch /home/agente/retall/STOP
done
```

**Entrar en uno, o borrarlo** (se pierde su clon):

```bash
devcontainer exec --workspace-folder . --id-label retall.agente=2 bash
docker rm -f $(docker ps -aq --filter "label=retall.agente=2")
```

Las órdenes sin `--id-label` del resto de este documento y de `docs/HARNESS.md` no actúan sobre estos contenedores: añádeles `--id-label retall.agente=<n>` y repítelas en cada uno. Las de `BLOQUEADO` ya llegan a todos los que estén en marcha. La orden de borrar de «Mantenimiento» tampoco los borra.

Cuando cambien los agentes activos, cambia también la lista `AGENT_ID` del juez rápido en `.github/workflows/ci.yml`.

## Qué hay dentro

- Tu carpeta del proyecto: `/workspace`, en solo lectura. Lo que cambias en tu ordenador se ve dentro, pero desde dentro no se puede escribir ni compilar ahí.
- Repositorio compartido: `/upstream/retall.git`, que en tu ordenador es `../retall-upstream.git`. Sus `hooks/` y su `config` están en solo lectura.
- Clones: se trabaja, se compila y se prueba en un clon del repositorio compartido, por ejemplo `~/retall` (`docs/HARNESS.md`). Vive dentro del contenedor y se pierde al recrearlo.
- Logs: `/logs`, que en tu ordenador es `../retall-logs` (se crea sola al lado del repositorio).
- Datos del juez: `/datos/CLASS`, en solo lectura, y `RETALL_CLASS=/datos/CLASS`.
- Configuración de Claude Code: volumen `retall-claude-config-<id>` en `/home/agente/.claude`, con `CLAUDE_CONFIG_DIR` apuntando a él. Sobrevive a las reconstrucciones.
- Sin `~/.ssh`, sin credenciales de la nube y sin ningún otro secreto: el único es el token.
- `sudo` solo permite volver a ejecutar el firewall.

## Comprobar la puerta del bloque 4

Dentro del contenedor, en un clon, porque en `/workspace` no se puede compilar:

```bash
git clone /upstream/retall.git ~/prueba && cd ~/prueba
claude -p "di hola"                # responde
cargo test --locked                # pasa
for m in judge/*/Cargo.toml; do cargo test --locked --manifest-path "$m" || break; done   # pasan
judge/fast.sh                      # sin ninguna línea ERROR JUEZ
curl https://example.com           # falla (firewall)
git config user.name               # agente-1
touch /workspace/x                 # falla (solo lectura)
cd ~ && rm -rf ~/prueba
```

El clon trae lo que hay en el repositorio compartido, no los cambios de tu carpeta que no hayas subido a él.

## Mantenimiento

Reconstruir la imagen después de cambiar `.devcontainer/` (por ejemplo, al subir la versión de Rust: cambia a la vez `rust-toolchain.toml` y `RUST_VERSION` en `devcontainer.json` y el `Dockerfile`):

```bash
devcontainer up --workspace-folder . --remove-existing-container --build-no-cache
```

El firewall fija en `/etc/hosts` las IP que permite, porque el DNS del CDN de crates.io alterna entre varias. Si las fijadas dejan de responder y cargo no descarga, vuelve a resolverlas dentro del contenedor:

```bash
sudo /usr/local/sbin/retall-firewall.sh
```

El script no abre el firewall mientras trabaja. Si falla, termina con error y el contenedor queda cerrado, con las reglas que ya tenía; vuelve a ejecutarlo cuando se resuelva la causa. Si no puede poner las reglas, corta la red del contenedor y lo dice: páralo con `docker stop` y arráncalo con `devcontainer up --workspace-folder .`, que conserva los clones.

Parar y borrar el contenedor (el volumen de configuración se conserva; los clones de dentro, no):

```bash
docker rm -f $(docker ps -aq --filter "label=devcontainer.local_folder=$PWD")
```

## Avisos

- Usa la CLI, no VS Code. La extensión Dev Containers de VS Code reenvía al contenedor tu agente SSH y tus credenciales de git, justo lo que este contenedor evita.
- Cada clon tiene su propio `target/`. El de `/workspace` es el de tu ordenador y el contenedor no lo usa.
- La feature de Claude Code instala su propio firewall en `/usr/local/bin/init-firewall.sh`. Es más permisivo (GitHub, npm) y no se usa: `sudo` no deja ejecutarlo.
- Dentro del contenedor no se actualiza Claude Code (`DISABLE_AUTOUPDATER=1`; el firewall no deja llegar a npm). Para actualizarlo, reconstruye la imagen.
