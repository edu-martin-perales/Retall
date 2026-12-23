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

Si falta el `.env` o los datos, el contenedor no arranca y lo dice.

## Arrancar

Desde la raíz del repositorio:

```bash
devcontainer up --workspace-folder .
```

La primera vez construye la imagen (unos minutos). Al terminar, el firewall ya está activo: el arranque falla si `https://example.com` es accesible o si no lo son la API de Anthropic y crates.io.

Con otro número de agente (por defecto, 1). `AGENT_ID` se lee de tu terminal al crear el contenedor, no del `.env`, así que hay que recrearlo:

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

## Qué hay dentro

- Repositorio: `/workspace`, la carpeta de tu ordenador (los cambios se ven en los dos lados).
- Logs: `/logs`, que en tu ordenador es `../retall-logs` (se crea sola al lado del repositorio).
- Datos del juez: `/datos/CLASS`, en solo lectura, y `RETALL_CLASS=/datos/CLASS`.
- Configuración de Claude Code: volumen `retall-claude-config-<id>` en `/home/agente/.claude`, con `CLAUDE_CONFIG_DIR` apuntando a él. Sobrevive a las reconstrucciones.
- Sin `~/.ssh`, sin credenciales de la nube y sin ningún otro secreto: el único es el token.
- `sudo` solo permite volver a ejecutar el firewall.

## Comprobar la puerta del bloque 4

Dentro del contenedor:

```bash
claude -p "di hola"                # responde
cargo test --locked                # pasa
judge/fast.sh                      # sin ninguna línea ERROR JUEZ
curl https://example.com           # falla (firewall)
git config user.name               # agente-1
```

## Mantenimiento

Reconstruir la imagen después de cambiar `.devcontainer/` (por ejemplo, al subir la versión de Rust: cambia a la vez `rust-toolchain.toml` y `RUST_VERSION` en `devcontainer.json` y el `Dockerfile`):

```bash
devcontainer up --workspace-folder . --remove-existing-container --build-no-cache
```

Si cargo deja de descargar crates porque el CDN de crates.io cambió de IP, refresca el firewall dentro del contenedor:

```bash
sudo /usr/local/sbin/retall-firewall.sh
```

Parar y borrar el contenedor (el volumen de configuración se conserva):

```bash
docker rm -f $(docker ps -aq --filter "label=devcontainer.local_folder=$PWD")
```

## Avisos

- Usa la CLI, no VS Code. La extensión Dev Containers de VS Code reenvía al contenedor tu agente SSH y tus credenciales de git, justo lo que este contenedor evita.
- `target/` es la misma carpeta dentro y fuera. Si compilas en los dos lados, cada uno recompila lo que compiló el otro.
- La feature de Claude Code instala su propio firewall en `/usr/local/bin/init-firewall.sh`. Es más permisivo (GitHub, npm) y no se usa: `sudo` no deja ejecutarlo.
- Dentro del contenedor no se actualiza Claude Code (`DISABLE_AUTOUPDATER=1`; el firewall no deja llegar a npm). Para actualizarlo, reconstruye la imagen.
