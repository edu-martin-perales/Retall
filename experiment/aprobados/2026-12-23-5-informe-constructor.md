# 5.1 · Informe literal del constructor (SIN APROBAR)

# Bloque 5.1: hecho. Dos cosas bloquean la puerta

- **`git push` está denegado para los agentes.** `.claude/settings.json` tiene `"Bash(git push*)"` en `deny`. Según la documentación oficial, las reglas deny bloquean también con `--dangerously-skip-permissions`. El agente no podría reclamar tareas ni subir. Corrección en el texto A. No lo he probado con un agente real.
- **A4b y A10 (SPEC §8) siguen abiertas.** He dejado las 500 × 4 de la plantilla de 5.4 y no he decidido nada. He visto que hay una propuesta del asesor y una segunda opinión en `experiment/aprobados/`. No las he leído ni aplicado. Si se aprueba otro conjunto, cambia la línea `judge/regression.sh` del hook.

## Archivos
Todos en `/Volumes/Lexar/Desarrollo/Retall/`:
- **Nuevos:** `AGENT_PROMPT.md`, `PROGRESS.md`, `run_agent.sh` (ejecutable), `current_tasks/.gitkeep`, `docs/HARNESS.md`, `propuesta-judge-hooks/pre-receive` (ejecutable).
- **Cambiado:** `.gitignore` (añade `agent_logs/` y `STOP`).

Sin commit ni push. No he tocado archivos protegidos. `experiment/orquestador.md` ya estaba modificado.

## Prueba del pre-receive
**No he usado `git push`**, porque está denegado en mi sesión. He llamado al hook como lo hace git: dentro de un repositorio bare desechable, con `<old> <new> <ref>` por stdin y `GIT_DIR=.`. Falta ver un push real: lo comprueba la puerta.

El solver del repositorio está vacío, así que nada puede empeorar. En el clon usé un solver de prueba sencillo como commit base.

```
== [agente-1 toca judge/] código 1
RECHAZADO: agente-1 modifica archivos protegidos en d0de55a3df4cf628b69d65431848aace819b0e2f: judge/REGLAS.md

== [agente-1 empeora una instancia] código 1
JUEZ regresion commit=desconocido semilla=1 limite=it1000 conjunto=todas casos=2000
RESULTADO OK validas=2000/2000
JUEZ regresion commit=desconocido semilla=1 limite=it1000 conjunto=todas casos=2000
RESULTADO OK validas=2000/2000
ERROR cl_01_020_01.libre-fija empeora: 15 -> 20 planchas
COMPARAR pares=2000 mejoran=0 iguales=1999 invalidas=0 regresiones=1
RESULTADO REGRESION
RECHAZADO: regresión
```
(He quitado las líneas `LOG`. `commit=desconocido` es normal: el juez se ejecuta fuera de un repositorio.)

Estos dos casos y los siguientes dieron el resultado esperado en macOS y en Linux (la imagen del contenedor, con `docker run --rm`, sin token):
- **Aceptados:** cambio neutro de un agente, `judge/` cambiado por una persona, merge normal, `#[allow]` que figura en EXCEPCIONES, `allow` en tests, comentarios y cadenas, rama nueva y borrado de rama.
- **Rechazados:**
  - `[profile.release]` o `[workspace.lints]` cambiados por un agente
  - `allow` no listado o sin `reason`
  - crate sin `[lints] workspace = true` o fuera del workspace
  - `clippy.toml` por crate y `.cargo/config.toml`
  - `thread::spawn`, proc-macro y `build.rs`
  - dependencia fuera de la lista blanca
  - merge que deshace `judge/` o edita `SPEC.md`
  - falta de `RETALL_CLASS`

La no regresión de las 2000 tardó unos 27 s en el Mac con ese solver. Tardará más con uno real.

## Pendientes de 3.8

| Pendiente | Cómo queda |
|---|---|
| `[lints] workspace = true` y EXCEPCIONES | Resuelto en el pre-receive. En la CI, texto C. |
| `.cargo/config.toml` | Resuelto: ya estaba en las rutas protegidas; rechazo probado. El hook anula además `CLIPPY_CONF_DIR`, `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS` y `CARGO_TARGET_DIR`. |
| Huella de `stop.sh` | Texto B. Probado solo el cálculo: la huella cambia con `clippy.toml`, `.clippy.toml` y `.cargo/`. |
| proc-macro que genera `spawn` | Verificado: Clippy lo detecta, salvo que la macro genere también `#[allow(clippy::disallowed_methods)]`; entonces pasa. Con un `build.rs` e `include!` ocurre lo mismo. El hook rechaza los dos tipos. |
| Envoltorio con `exec` en Linux | Verificado: en Linux **sí** se detecta, 10 de 10 con `HILOS`. El agujero queda en macOS. Texto D. No probado en la CI x86_64. |
| `/bin/kill` en el contenedor | Existe y funciona: 0 con grupo vivo, 1 con grupo vacío. Con los números de grupo 5 a 65 que probé da error de uso, porque los toma por una señal; con 100 y 200, no. Un solver real no tendrá un PID tan bajo. |

## Textos para archivos protegidos (los aplica Edu)

**A. `.claude/settings.json`:** quitar la línea `"Bash(git push*)",` de `deny`. Para conservarla en el Mac, `.claude/settings.local.json` (ignorado por git, no llega al clon del agente) quedaría así:
```json
{
  "env": {
    "PATH": "/Users/edu/.cargo/bin:/opt/homebrew/bin:/opt/homebrew/sbin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
  },
  "permissions": { "deny": ["Bash(git push*)"] }
}
```

**B. `.claude/hooks/stop.sh`:** sustituir las líneas `git diff HEAD …` y `git ls-files …` de `fp=` por:
```bash
        git diff HEAD -- '*.rs' '*Cargo.toml' '*Cargo.lock' '*clippy.toml' '*.cargo/*' rust-toolchain.toml
        git ls-files -o --exclude-standard -z -- '*.rs' '*Cargo.toml' '*Cargo.lock' '*clippy.toml' '*.cargo/*' | xargs -0 cat 2>/dev/null
```

**C. `.github/workflows/ci.yml`** (después de copiar `judge-hooks/pre-receive`). Archivo completo en `/private/tmp/claude-501/s/021948092482/scratchpad/ci.yml`; es temporal, cópialo si se aprueba. YAML válido y las dos órdenes probadas en local, no en GitHub Actions.
- Job `lints`: el paso «Dependencias directas en la lista blanca (SPEC.md §4.1)» entero pasa a:
```yaml
      - name: Política del workspace (lista blanca, [lints], EXCEPCIONES; SPEC.md §1.4 y §4.1)
        run: judge-hooks/pre-receive --politica
```
- Job `protegidas`: la última línea, `exit "$mal"`, pasa a:
```bash
          [ "$mal" = 0 ] || exit 1
          # Secciones [workspace.lints] y [profile.*] de Cargo.toml (SPEC.md §2.2).
          judge-hooks/pre-receive --commits $commits
```

**D. `judge/ejecutor/NOTAS.md`,** «Envoltorio con `exec`»: `En Linux (contenedor y CI): pendiente.` pasa a:
«En Linux (contenedor, aarch64, 2026-12-23) sí se detecta: 10 de 10 con `HILOS`, unos 600 ms de CPU por 60 ms de reloj. En la CI (x86_64): sin probar.»

**E. `judge/EXCEPCIONES.md`** (no existe; el hook trata su falta como lista vacía):
```markdown
# Excepciones a los lints (SPEC.md §1.4)

Cada `#[allow]` o `#[expect]` fuera de los tests, aprobado por Edu. Una línea por atributo, con el formato que da el mensaje de rechazo del pre-receive: guion, ruta, dos puntos y el atributo en una sola línea.

Ninguna todavía.
```

**F. `.devcontainer/devcontainer.json`:** añadir a `mounts` (con coma tras la línea que ahora es la última). En Linux comprobé que con estos montajes se puede clonar y escribir en el repositorio, pero no en `hooks/` ni en `config`.
```json
    "source=${localWorkspaceFolder}/../retall-upstream.git,target=/upstream/retall.git,type=bind",
    "source=${localWorkspaceFolder}/../retall-upstream.git/hooks,target=/upstream/retall.git/hooks,type=bind,readonly",
    "source=${localWorkspaceFolder}/../retall-upstream.git/config,target=/upstream/retall.git/config,type=bind,readonly"
```

## Comprobaciones
- En el repositorio: `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check`, la compilación para wasm32 y `pre-receive --politica`, todo con código 0. No he tocado ningún crate.
- `run_agent.sh`, con un `claude` simulado: escribe la línea con un JSON correcto, con el log vacío y con un log que no es JSON, y para con `STOP`.

## Decisiones mías
1. **El pre-receive amplía la plantilla de 5.4:**
   - Por SPEC: secciones de `Cargo.toml` (§2.2.7) y lista blanca (§4.1).
   - Por los pendientes: `[lints]`, EXCEPCIONES y proc-macro.
   - Por mi cuenta: rechazar `build.rs`, crates fuera del workspace y cadenas de varias líneas en `Cargo.toml`; Clippy con `--workspace`; detectar merges. La plantilla no veía los merges que tocan archivos protegidos.
2. **EXCEPCIONES:** el formato de cada entrada es mío, y se exige para todo `allow`/`expect`, no solo para los lints del workspace.
3. **`--politica` y `--commits`:** modos añadidos para que la CI use el mismo código.
4. **`run_agent.sh` corrige un fallo de 5.3:** con el log vacío, `jq` termina con 0 y no quedaba línea en `sesiones.jsonl`. Convendría llevarlo al método.
5. **`AGENT_PROMPT.md`:** además de la capa, dice que `fast.sh` da errores en las variantes sin implementar, y el paso 4 exige «sin errores en las variantes implementadas». Sin eso, ninguna primera tarea podría cerrarse. También prohíbe leer `judge/validator-*/`.
6. **`hooks/` y `config` en solo lectura** (texto F).

## Preguntas abiertas
1. **¿`/workspace` en solo lectura para los agentes?** Hoy el contenedor monta el repositorio del Mac con escritura. Un agente sin permisos podría cambiar `.git/hooks`, que luego se ejecutaría en el Mac. Se arregla añadiendo `,readonly` a `workspaceMount`, pero entonces ahí ya no se podría compilar.
2. **¿Se deniega la lectura de los validadores?** SPEC §2 dice que los agentes la tienen denegada, pero no hay ninguna regla. Sería `"Read(./judge/validator-*/**)"` en `deny`; afectaría también a tus sesiones.
3. **¿Se bloquean los push forzados en el repositorio compartido?** El guardián solo impide que deshagan archivos protegidos; podrían descartar commits ya aceptados. Sería `git -C ../retall-upstream.git config receive.denyNonFastForwards true`. No está en 5.5, así que no lo he añadido.

**Límite conocido** (en `docs/HARNESS.md`): el hook se ejecuta en el contenedor con el usuario del agente, que podría falsificar el autor de un commit o la caché de resultados. Evita errores, no ataques. Hay que revisar el diff antes de subir a GitHub.
