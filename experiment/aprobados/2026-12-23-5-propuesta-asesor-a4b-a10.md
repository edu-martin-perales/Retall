# 5 · Propuesta literal del asesor sobre A4b y A10 (SIN APROBAR)

## Recomendación

**A4b: resuelta. El `pre-receive` y la CI comprueban las 500 × 4, y la periodicidad es «en cada push».**
- La plantilla 5.4 ya lo hace, porque llama a `regression.sh` sin `--muestra`. No hay que cambiarla.
- La muestra `--fast` queda para el hook `Stop`.
- En la CI falta un job. Hoy no ejecuta ni la no regresión ni el juez rápido, aunque SPEC §2.6 los exige.

**A10: resuelta. La CI descarga las instancias de su fuente con `judge/datos/descargar-class.sh`, como ya hace el job «juez».**
- No hacen falta runner propio ni secreto.
- No se guardan en cachés ni en artefactos. Tampoco se suben los logs del juez, porque `pedidos/` contiene las instancias.

**Lo que no se puede decidir hasta medirlo: cuánto tarda la no regresión completa.** Depende del coste de una iteración (A4a), y el solver está vacío.
- **Cuándo:** en el bloque 6.3, al fijar A4a.
- **Cómo:** `time judge/regression.sh <salida.json> --iteraciones N` en el contenedor, con el solver de la línea base.
- **Objetivo:** 10 minutos como mucho por ejecución. Son 300 ms de media por par, en secuencia. Es el tiempo límite por defecto de Bash en `.claude/settings.json` (`BASH_DEFAULT_TIMEOUT_MS` = 600000), y el push del agente espera al hook.
- **Si no cabe:** primero se baja N. Pasar a la muestra en el `pre-receive` y a una completa periódica sería una decisión nueva de Edu.

**Contradicción que señalo:** en 3.8 el Asesor recomendó no ejecutar el juez con CLASS en la CI (`experiment/aprobados/2026-12-06-3.8-propuesta-asesor.md`, A10). Lo cambio por dos razones: chocaba con SPEC §2.5, §2.6 y O5, y la CI es la única de las dos barreras que el agente no puede manipular (viñeta 2).

**Avisos fuera de A4b y A10**
1. **Bloquea la puerta del bloque 5.** `.claude/settings.json` deniega `Bash(git push*)`, y [Oficial] «Deny rules block in every mode, including `bypassPermissions`». Los agentes no podrán hacer push desde el contenedor. Hay que resolverlo antes de la vuelta manual; no propongo texto porque no entra en este encargo.
2. **El push de Edu desde el Mac (6.1) también pasa por el `pre-receive`.** Si se activa la línea de 5.4 que exige `RETALL_CLASS`, necesita esa variable con ruta absoluta. Conviene ponerlo en `docs/HARNESS.md`: `RETALL_CLASS="$PWD/judge/datos/instancias/CLASS" git push ../retall-upstream.git`.

## Por qué

- **La completa en cada push elimina el hueco (C7, C12).** Con la muestra, una regresión en los otros 1960 pares entraría y se vería más tarde. Carlini usa el submuestreo para el trabajo del agente y una CI más estricta «so that new commits can't break existing code» [Oficial, Anthropic]. Exigir las 500 × 4 en cada push es [Adaptación].
- **La CI da una comprobación independiente (C11).** El `pre-receive` corre con el usuario y el entorno de quien hace push, así que un agente podría falsificar `regression-cache/` o el propio hook [Deducción, ya anotada en 3.8]. La CI recalcula los dos lados fuera de su alcance. Solo actúa cuando Edu sube a GitHub: detecta, no impide.
- **La CI usa el juez del commit nuevo para los dos solvers [Deducción].** Así los resultados son siempre comparables, también si cambia A4a. No abre un hueco: solo Edu cambia `judge/`, y el job `protegidas` lo comprueba.
- **Descargar cumple C15.** En la página de 2DPackLib no he encontrado licencia ni prohibición de descarga; no he leído sus «Legal notes». Las cachés de GitHub las puede leer un `pull_request` desde un fork [Oficial, GitHub], y por eso no se usan. Si la web de Bolonia falla, la CI falla y se repite.
- **Hoy todas las soluciones son inválidas.** El job admite el código 1 hasta cerrar la capa 1. `compare.sh` ya trata como «no regresión» un par inválido antes y después.

**Sin verificar**
- El YAML no se ha ejecutado, y la bitácora de 3.10 dice que la CI tampoco se había ejecutado aún en GitHub. Se comprueba en el primer push: el job debe acabar en verde con `regresiones=0`. Después, en una rama de prueba con un solver que resuelva algo, un commit que empeore un par debe dejarlo en rojo.
- El juez rápido depende del reloj, y un runner compartido puede dar falsos inválidos a 1 s. Se mide en 6.3, antes de poner `CODIGO_MAX` a 0.
- No sé si el repositorio es privado. Si lo es, comprueba los minutos incluidos en tu plan. Cada job tiene un máximo de 6 horas [Oficial, GitHub].

## Textos para SPEC.md

**1. §2.5, fila «Juez rápido (`--fast`)». Sustituye** «Para evitar el sobreajuste a la muestra, la no regresión sobre las 500 instancias se ejecuta periódicamente (cuestión A4b).» **por:**

```text
Para evitar el sobreajuste a la muestra, el `pre-receive` y la CI ejecutan la no regresión sobre las 500 × 4 en cada push (A4b).
```

**2. §2.6, «Bucle sin supervisión». Sustituye** «comprueba la no regresión de forma determinista» **por:**

```text
comprueba la no regresión de forma determinista sobre las 500 × 4
```

**3. §2.6, «CI». Sustituye** «juez rápido y no regresión según A4b.» **por:**

```text
juez rápido y no regresión sobre las 500 × 4 frente al commit anterior (en una PR, frente a su base). Recalcula los dos resultados con el juez del commit nuevo, sin usar la caché del `pre-receive`.
```

**4. §4.2, primera viñeta. Sustituye** «las descarga Edu fuera del contenedor con `judge/datos/descargar-class.sh` a `judge/datos/instancias/` (ignorada por git) o a la carpeta que indique `RETALL_CLASS`, y llegan en solo lectura al contenedor, al entorno del `pre-receive` y al runner de la CI (cuestión A10).» **por:**

```text
las descarga Edu fuera del contenedor con `judge/datos/descargar-class.sh` a `judge/datos/instancias/` (ignorada por git) o a la carpeta que indique `RETALL_CLASS`, y llegan en solo lectura al contenedor y al entorno del `pre-receive`. La CI las descarga con el mismo script en cada ejecución, y no las guarda en cachés ni en artefactos, tampoco dentro de los logs del juez (A10).
```

**5. §4.2, segunda viñeta. Sustituye** «La única excepción es que `cargo` descargue crates de la lista blanca.» **por:**

```text
Las únicas excepciones son que `cargo` descargue crates de la lista blanca y que la CI descargue las instancias antes de ejecutar el juez.
```

**6. §5, O5. Sustituye** «en el `pre-receive` y la CI, sobre el conjunto que fije A4b; y periódicamente sobre las 500 × 4. Si la ejecución periódica detecta una regresión, se bloquean los push de agentes hasta que se corrija o se revierta el commit causante.» **por:**

```text
en el `pre-receive` y la CI, sobre las 500 × 4 en cada push. Si la CI detecta una regresión que el `pre-receive` aceptó, Edu para el bucle hasta que se corrija o se revierta el commit causante y se sepa por qué pasó.
```

Este texto cambia «se bloquean los push» por «Edu para el bucle» (`STOP`), porque ningún mecanismo conecta hoy la CI de GitHub con el repositorio compartido.

**7. §8, fila A4a. Añade** al final de la celda «Cuestión», tras «sobre ese commit).»:

```text
 Se elige de modo que la no regresión sobre las 500 × 4 no pase de 10 minutos en el contenedor, medida con el solver de la línea base (A4b).
```

**8. §8, fila A4b. Sustituye la fila entera** («| A4b | Conjunto que comprueban el `pre-receive` y la CI (muestra `--fast` o las 500 × 4), y periodicidad de la no regresión completa para detectar sobreajuste a la muestra. | Bucle sin supervisión |») **por:**

```text
| A4b | ~~Conjunto que comprueban el `pre-receive` y la CI (muestra `--fast` o las 500 × 4), y periodicidad de la no regresión completa para detectar sobreajuste a la muestra.~~ Resuelta: las 500 × 4 en los dos, en cada push, así que no hace falta otra ejecución periódica. El tiempo se mide al fijar A4a; si no cabe en su límite ni bajando el presupuesto, Edu vuelve a decidir el conjunto. Hasta cerrar la capa 1 (§3), la CI admite soluciones inválidas que ya lo eran; después, ninguna (`CODIGO_MAX` en `.github/workflows/ci.yml`). | Bucle sin supervisión |
```

**9. §8, fila A10. Sustituye la fila entera** («| A10 | Las instancias de 2DPackLib no son redistribuibles (A8): ¿cómo las obtiene la CI (runner propio, secreto cifrado o excluirlo de la CI y ejecutarlo solo en `pre-receive`)? El ejecutor las lee de `RETALL_CLASS` y verifica sus checksums, así que la respuesta no le afecta. | Bucle sin supervisión (con A4b) |») **por:**

```text
| A10 | ~~Las instancias de 2DPackLib no son redistribuibles (A8): ¿cómo las obtiene la CI (runner propio, secreto cifrado o excluirlo de la CI y ejecutarlo solo en `pre-receive`)?~~ Resuelta: las descarga de 2DPackLib en cada ejecución con `judge/datos/descargar-class.sh`, que verifica los checksums, sin guardarlas en cachés ni en artefactos (§4.2). Si la descarga falla, la CI falla y se repite. | Bucle sin supervisión (con A4b) |
```

## Textos para .github/workflows/ci.yml

Es un archivo protegido: lo aplica Edu. **Añade** al final, después del job `juez`:

```yaml

  regresion:
    name: No regresión sobre las 500 × 4 y juez rápido (A4b)
    runs-on: ubuntu-24.04
    env:
      # 1 = admite soluciones inválidas mientras la capa 1 no esté cerrada
      # (SPEC.md §3 y A4b). Al cerrarla (bloque 6.3), pasa a 0.
      CODIGO_MAX: 1
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
      - name: Toolchain de rust-toolchain.toml
        run: rustup toolchain install
      - name: Instancias CLASS (A10; sin cachés ni artefactos, tampoco judge/logs)
        run: bash judge/datos/descargar-class.sh
      - name: No regresión frente al commit anterior
        env:
          EVENTO: ${{ github.event_name }}
          ANTES: ${{ github.event.before }}
          BASE: ${{ github.event.pull_request.base.sha }}
          RAMA_POR_DEFECTO: ${{ github.event.repository.default_branch }}
        run: |
          if [ "$EVENTO" = pull_request ]; then
            base=$BASE
          elif [ -n "$ANTES" ] && ! [[ "$ANTES" =~ ^0+$ ]] && git cat-file -e "$ANTES^{commit}" 2>/dev/null; then
            base=$ANTES
          else
            # Rama nueva o historia reescrita: donde se separó de la rama por defecto.
            base=$(git merge-base HEAD "origin/$RAMA_POR_DEFECTO")
          fi
          echo "Se compara con $base"
          d=$(mktemp -d)
          # juez <código máximo> <log> <orden...>: enseña solo los fallos del juez y el resumen.
          juez() {
            local max=$1 log=$2 r=0
            shift 2
            "$@" >"$log" 2>&1 || r=$?
            grep '^ERROR JUEZ' "$log" || true
            tail -n 16 "$log"
            [ "$r" -le "$max" ]
          }
          # Los dos solvers se miden con el juez de este commit, para que sean comparables.
          mkdir "$d/base"
          git archive "$base" | tar -x -C "$d/base"
          cargo build --release --locked --quiet --manifest-path "$d/base/Cargo.toml" -p retall
          juez 1 "$d/antes.log" env RETALL_SOLVER="$d/base/target/release/retall" bash judge/regression.sh "$d/antes.json"
          juez "$CODIGO_MAX" "$d/despues.log" bash judge/regression.sh "$d/despues.json"
          bash judge/compare.sh "$d/antes.json" "$d/despues.json"
      - name: Juez rápido (unión de las muestras de los agentes activos)
        env:
          AGENT_ID: "1" # lista separada por comas; se amplía en el bloque 7
        run: |
          r=0
          bash judge/fast.sh || r=$?
          [ "$r" -le "$CODIGO_MAX" ]
```

## Textos para docs/METODO.md

Ninguno. La plantilla 5.4 ya ejecuta las 500 × 4 y guarda el resultado por commit, así que en régimen normal cada push cuesta una sola ejecución completa. `judge/ejecutor/NOTAS.md` y los scripts de `judge/` tampoco cambian.
