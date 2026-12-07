# Seguir el proyecto en otro Mac

El estado del proyecto vive en git (código, juez, SPEC, método, bitácora y lo aprobado). Fuera de git solo hay cuatro cosas, y el script `herramientas/preparar-mac.sh` se ocupa de las que puede:

| Fuera de git | Qué hacer |
| --- | --- |
| Instancias CLASS (`judge/datos/instancias/`) | Las descarga y verifica el script |
| `.claude/settings.local.json` (PATH para la app de escritorio) | Lo crea el script |
| `../retall-fuentes/` (PDF de las fuentes del juez, no redistribuibles) | Cópiala tú del otro Mac, junto a la carpeta del proyecto |
| Lo de tu usuario en `~/.claude/` (skill `especificar-proyecto`, plugins, servidores MCP desactivados) | Solo hace falta para proyectos nuevos o para el LSP; ver el paso 4 |

## En el Mac de origen, antes de irte

1. Que no quede nada sin commit: `git status` limpio.
2. `git push`.
3. Copia `../retall-fuentes/` al otro Mac (AirDrop, el disco Lexar o una carpeta en la nube privada).
4. Si quieres la skill de especificar en el otro Mac, copia también `~/.claude/skills/especificar-proyecto/`.
5. Cierra las sesiones de Claude Code de este proyecto. No trabajes en los dos Mac a la vez.

## En el Mac de destino

1. Clona el repositorio donde quieras, y deja `retall-fuentes/` al lado:
   ```bash
   git clone https://github.com/edu-martin-perales/Retall.git
   cd Retall
   ```
2. Ejecuta el script hasta que no marque ningún FALTA:
   ```bash
   bash herramientas/preparar-mac.sh
   ```
3. La primera vez, comprueba que todo compila y pasa:
   ```bash
   bash herramientas/preparar-mac.sh --verificar
   ```
4. Abre Claude Code en la carpeta (`claude --permission-mode auto`). Una vez por Mac: `/login`, `/plugin install rust-analyzer-lsp@claude-plugins-official`, y en `/mcp` desactiva los servidores que no use el proyecto. Si copiaste la skill, va a `~/.claude/skills/especificar-proyecto/`.
5. Sigue donde lo dejaste: `/orquestar <paso>`. El orquestador lee la bitácora (`experiment/orquestador.md`) y retoma desde ahí.

## Volver al Mac de origen

`git pull` en su carpeta y listo. Si en el otro Mac se descargó algo nuevo fuera de git, vuelve a pasar el script.

## Alternativa: llevar el disco

Si el proyecto está en un disco externo (como `/Volumes/Lexar/`), puedes conectarlo al otro Mac y trabajar en la misma ruta. Pasa igualmente el script para el paso 4 y para comprobar las herramientas, y no uses el disco desde los dos Mac a la vez.
