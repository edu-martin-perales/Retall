# 5 · Segunda opinión literal sobre A4b y A10 (SIN APROBAR)

# Segunda opinión sobre A4b y A10 (bloque 5)

La decisión de fondo es buena: las 500 × 4 en cada push y la descarga en la CI. Hay que corregir siete puntos antes de aplicarla. Los más graves son un caso en que el job de la CI se compara consigo mismo (1), la pérdida del bloqueo de O5 (2) y pendientes que quedan sin destino (4).

No he ejecutado nada: solo he leído los archivos y las fuentes.

## 1. Lo que aceptaría

**Decisiones**
- **A4b, 500 × 4 en el `pre-receive` y la CI.** Cumple C7 y C12. La plantilla 5.4 ya llama a `regression.sh` sin `--muestra`.
- **A10, descarga con `descargar-class.sh`, sin cachés, artefactos ni logs subidos.** Cumple C15. El job `juez` ya lo hace, y `pedidos/` contiene de verdad las instancias (`juez.rs`).
- **Contradicción con 3.8.** Está bien señalada; la segunda opinión de 3.8 ya avisó de lo mismo.

**Textos de SPEC.md**
- Las nueve ubicaciones existen y lo que se sustituye o amplía aparece literalmente en SPEC.md.
- Acepto tal cual los textos 1, 2, 4, 5 y 9. El 9 quita la frase sobre `RETALL_CLASS`, pero §4.2 ya la cubre.

**Job `regresion`**
- El sitio y la sangría son correctos.
- `RETALL_SOLVER` y los códigos 0/1/2 coinciden con `comun.sh` y `main.rs`.
- Si el solver nuevo no compila, `regression.sh` sale con 1 sin JSON, pero `compare.sh` da 2 y el job falla. No hay falso verde por ahí.

**Afirmaciones [Oficial]**

| Afirmación | Resultado |
| --- | --- |
| «Deny rules block in every mode, including `bypassPermissions`» | Confirmada, literal (permission-modes) |
| Cachés legibles desde un PR de un fork | Confirmada (GitHub, dependency caching) |
| 6 horas por job | Confirmada (GitHub, limits) |
| Carlini: CI más estricta y submuestra `--fast` | Confirmada. De la cita he visto literal «new commits can't break existing code»; el «so that» inicial, no |

## 2. Lo que corregiría

**1. `ci.yml`: la rama `else` puede comparar el commit consigo mismo.**
- En el primer push de `main`, o tras reescribir su historia, `origin/main` ya es `HEAD`. Entonces `merge-base` devuelve `HEAD` y salen `regresiones=0` sin haber comprobado nada.
- La propuesta usa justo ese primer push como prueba de que el job funciona.

Sustituir `base=$(git merge-base HEAD "origin/$RAMA_POR_DEFECTO")` por:

```yaml
            base=$(git merge-base HEAD "origin/$RAMA_POR_DEFECTO")
            if [ "$base" = "$(git rev-parse HEAD)" ]; then
              # Primer push o historia reescrita de la rama por defecto.
              echo "::warning::Sin commit anterior conocido: solo se compara con HEAD^"
              base=$(git rev-parse --verify HEAD^)
            fi
```

El primer push solo vale como prueba de que el job arranca. La prueba real es la de la rama con un par que empeora.

**2. SPEC texto 6 (O5): debilita una barrera (C12).**
- Cambia un bloqueo de los push por una acción manual. Además, `STOP` solo se mira entre vueltas (5.3): el agente en curso aún puede hacer push.
- El bloqueo se puede imponer con poco. Texto 6 corregido:

```text
en el `pre-receive` y la CI, sobre las 500 × 4 en cada push. Si la CI detecta una regresión que el `pre-receive` aceptó, Edu crea el archivo `BLOQUEADO` en el repositorio compartido y para los bucles (`STOP`). Mientras exista, el `pre-receive` rechaza los commits de agentes. Edu lo borra cuando la regresión esté corregida o revertida y se sepa por qué pasó.
```

En `judge-hooks/pre-receive` y en la plantilla 5.4, añadir justo después de `a=$(git log -1 --format=%an "$c")`:

```bash
    if [[ "$a" == agente-* ]] && [ -f BLOQUEADO ]; then
      echo "RECHAZADO: push de agentes bloqueado hasta resolver una regresión" >&2; exit 1
    fi
```

Si Edu prefiere el paro manual, que lo apruebe sabiendo que pierde esa barrera.

**3. SPEC texto 7 (A4a): los 10 minutos no miden lo que espera el agente.**
- El `pre-receive` también ejecuta Clippy y compila desde cero, en carpetas temporales, los validadores, el ejecutor y el solver.
- Si solo la no regresión tarda 10 minutos, el push supera los 600000 ms. Texto corregido:

```text
 Se elige de modo que un push completo al repositorio compartido (Clippy, compilación del juez y no regresión sobre las 500 × 4, con el commit anterior ya en la caché) no pase de 10 minutos en el contenedor, medido con el solver de la línea base (A4b).
```

La medida es entonces `time git push`, no solo `time judge/regression.sh`. «300 ms de media por par» pasa a ser un máximo que no se alcanza.

**4. «Textos para docs/METODO.md: Ninguno» no es correcto.** Quedan sin destino la medida de A4a, el paso de `CODIGO_MAX` a 0, la lista `AGENT_ID` y el push de Edu. El método no permite cerrar un paso así.

- **6.3.** Añadir tras «Revísalo con el Asesor y haz commit.»:

```text
 En el mismo paso, fija el presupuesto de iteraciones de la no regresión midiendo un push completo al repositorio compartido, recalcula la caché del `pre-receive` y, si la primera capa ya da el 100 % de soluciones válidas, haz que la CI no admita ninguna inválida (en `retall`, `CODIGO_MAX: 0` en `.github/workflows/ci.yml`; lo aplicas tú).
```

- **6.1.** Sustituir «(`git push ../<proyecto>-upstream.git`)» por:

```text
(`git push ../<proyecto>-upstream.git`; si los datos del juez no están en git, con la variable que los localiza y ruta absoluta: en `retall`, `RETALL_CLASS="$PWD/judge/datos/instancias/CLASS" git push ../retall-upstream.git`)
```

- **7.1.** Añadir al final del prompt:

```text
4. Dame el texto exacto para que el juez rápido de la CI use la unión de las muestras de todos los agentes activos (en retall, AGENT_ID en .github/workflows/ci.yml); lo aplico yo.
```

**5. SPEC texto 3 (§2.6, CI): «commit anterior» es inexacto.** El job compara con `github.event.before`, que puede estar varios commits atrás. Texto corregido:

```text
juez rápido y no regresión sobre las 500 × 4 frente al último commit subido antes a esa rama (en una PR, frente a su base). Recalcula los dos resultados con el juez del commit nuevo, sin usar la caché del `pre-receive`.
```

**6. SPEC texto 8 (A4b): describe mal `CODIGO_MAX`.** Con valor 1, el juez rápido admite cualquier solución inválida, no solo «las que ya lo eran». Sustituir la frase «Hasta cerrar la capa 1 (§3), […] (`CODIGO_MAX` en `.github/workflows/ci.yml`).» por:

```text
Hasta cerrar la capa 1 (§3), las soluciones inválidas no suspenden la CI, salvo que el par fuera válido en el commit con el que se compara; después, ninguna se admite (`CODIGO_MAX` en `.github/workflows/ci.yml`).
```

Y en la misma fila, «si no cabe en su límite» queda mejor como «si el push no cabe en el límite de A4a».

**7. `ci.yml`: falta un límite de tiempo.** La salvaguarda es de 300 s por instancia, así que un solver colgado gastaría las 6 horas del job. Añadir tras `runs-on: ubuntu-24.04` del job `regresion`:

```yaml
    timeout-minutes: 60
```

El 60 es una elección mía; se ajusta en 6.3.

**Justificación que matizaría (no cambia textos)**
- «Solo Edu cambia `judge/`, y el job `protegidas` lo comprueba» y «la única barrera que el agente no puede manipular» dicen demasiado.
- `protegidas` y el `pre-receive` solo miran si el autor empieza por `agente-`, y un agente puede cambiar ese nombre. Como la CI usa el juez del commit nuevo, un cambio así pasaría.
- Antes de subir a GitHub, Edu debería revisar `git diff origin/main..HEAD -- judge judge-hooks .github .claude SPEC.md`. Conviene ponerlo en `docs/HARNESS.md`.

## 3. Lo que falta por verificar

- **Push de los agentes (bloquea la puerta del bloque 5).** El aviso es correcto: `.claude/settings.json` deniega `Bash(git push*)` y está en git, así que llega a cada clon. Una salida posible es pasar esa regla a `.claude/settings.local.json` del Mac, que no se clona [Deducción, sin probar]. Lo decide y lo aplica Edu.
- **Aviso legal de la Universidad de Bolonia.** El asesor no lo leyó; yo sí. Dice «Reproduction of the website contents is subject to the prior consent of the holders of the rights» y pide mirar las condiciones de cada descarga. La página de 2DPackLib no da ninguna, solo pide citar. No veo una prohibición expresa de descargar, pero tampoco un permiso. Que Edu lo sepa al aprobar A10; preguntar a los autores lo aclararía.
- **El job en GitHub Actions.** No se ha ejecutado, y la bitácora no recoge ninguna ejecución de la CI anterior.
- **Tiempo real** del push completo y del job, que ejecuta las 500 × 4 dos veces. No se puede medir hasta tener la línea base.
- **Juez rápido en un runner compartido** con 1 s de reloj. Si da falsos inválidos, `CODIGO_MAX: 0` no debería aplicarse a ese paso: según SPEC §2.5, aceptar o rechazar lo decide la no regresión.
- **`pre-receive` en el contenedor:** que herede `RETALL_CLASS` y que `git archive` funcione con los objetos en cuarentena. Lo segundo ya figura sin verificar en el Anexo B.
- **Repositorio privado o público**, por los minutos de Actions.

Veredicto: CORREGIR
