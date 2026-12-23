# Seguir el proyecto en otro Mac

El estado del proyecto vive en git (código, juez, SPEC, método, bitácora y lo aprobado). Fuera de git solo hay siete cosas, y el script `herramientas/preparar-mac.sh` se ocupa de las que puede:

| Fuera de git | Qué hacer |
| --- | --- |
| Instancias CLASS (`judge/datos/instancias/`) | Las descarga y verifica el script |
| `.claude/settings.local.json` (PATH para la app de escritorio y regla deny `Bash(git push*)`) | Lo crea el script; si ya existe sin la regla, la añade. No está en `.claude/settings.json` porque ahí bloquearía también a los agentes |
| `.devcontainer/.env` (token de Claude Code para el contenedor) | Créalo tú en cada Mac con `claude setup-token` (`docs/METODO.md`, 4.1). No lo subas a git ni lo pegues en un chat |
| `../retall-upstream.git` (repositorio compartido con los agentes) | Trae antes a git lo que hayan subido los agentes y créalo de nuevo en el otro Mac con `docs/HARNESS.md`. El script comprueba que existe, con su hook y sin push forzados |
| `../retall-logs/` (registros de las vueltas y `sesiones.jsonl`) | Cópiala tú del otro Mac: es la fuente de la bitácora de los agentes |
| `../retall-fuentes/` (PDF de las fuentes del juez, no redistribuibles) | Cópiala tú del otro Mac, junto a la carpeta del proyecto |
| Lo de tu usuario en `~/.claude/` (skill `especificar-proyecto`, plugins, servidores MCP desactivados) | Solo hace falta para proyectos nuevos o para el LSP; ver el paso 5 |

## En el Mac de origen, antes de irte

1. Para los bucles de los agentes (`STOP`, ver `docs/HARNESS.md`) y espera a que acabe la vuelta: lo que un agente no haya subido se queda en su contenedor.
2. Que no quede nada sin commit: `git status` limpio.
3. Trae a git lo que los agentes hayan subido al repositorio compartido:
   ```bash
   git pull ../retall-upstream.git main
   ```
   Si han subido otras ramas (`git ls-remote --heads ../retall-upstream.git`), tráelas también.
4. Revisa los archivos protegidos como dice `docs/HARNESS.md` y sube a GitHub: `git push`.
5. Copia `../retall-fuentes/` y `../retall-logs/` al otro Mac (AirDrop, el disco Lexar o una carpeta en la nube privada).
6. Si quieres la skill de especificar en el otro Mac, copia también `~/.claude/skills/especificar-proyecto/`.
7. Cierra las sesiones de Claude Code de este proyecto. No trabajes en los dos Mac a la vez.

## En el Mac de destino

1. Clona el repositorio donde quieras, y deja `retall-fuentes/` al lado:
   ```bash
   git clone https://github.com/edu-martin-perales/Retall.git
   cd Retall
   ```
2. Crea `.devcontainer/.env` con el token (`docs/METODO.md`, 4.1) y el repositorio compartido (`docs/HARNESS.md`, «Crear el repositorio compartido»; si `judge-hooks/pre-receive` ya está en git, empieza por `git clone --bare`).
3. Ejecuta el script hasta que no marque ningún FALTA (no comprueba el `.env`; lo hace el contenedor al arrancar):
   ```bash
   bash herramientas/preparar-mac.sh
   ```
4. La primera vez, comprueba que todo compila y pasa:
   ```bash
   bash herramientas/preparar-mac.sh --verificar
   ```
5. Abre Claude Code en la carpeta (`claude --permission-mode auto`). Una vez por Mac: `/login`, `/plugin install rust-analyzer-lsp@claude-plugins-official`, y en `/mcp` desactiva los servidores que no use el proyecto. Si copiaste la skill, va a `~/.claude/skills/especificar-proyecto/`.
6. Sigue donde lo dejaste: `/orquestar <paso>`. El orquestador lee la bitácora (`experiment/orquestador.md`) y retoma desde ahí.

## Volver al Mac de origen

Antes de dejar el otro Mac, sigue los mismos pasos de «antes de irte». Después, haz `git pull` en la carpeta del Mac de origen. Su `../retall-upstream.git` se ha quedado atrás: ponlo al día antes de lanzar agentes.

```bash
RETALL_CLASS="$PWD/judge/datos/instancias/CLASS" git push ../retall-upstream.git main
```

Si en el otro Mac se descargó algo nuevo fuera de git, vuelve a pasar el script.

## Alternativa: llevar el disco

Si el proyecto está en un disco externo (como `/Volumes/Lexar/`), puedes conectarlo al otro Mac y trabajar en la misma ruta. El `.env` y `../retall-upstream.git` van en el disco. Pasa igualmente el script para la configuración local y para comprobar las herramientas, y no uses el disco desde los dos Mac a la vez.
