# Auditoría del método (docs/METODO.md, 6.4)

Protocolo escrito antes de la primera repetición. No se cambia después de ver datos.

## Condiciones

- A, sin método: una conversación con `claude -p` y `--resume`. Ve SPEC.md, judge/, el esqueleto de crates/ y las reglas deny.
- B, método: el bucle de run_agent.sh con todo el harness.
- Orden: A1, B1, B2, A2, A3, B3. De una en una.
- Iguales en todas: contenedor, claude-sonnet-5-6, esfuerzo high, AGENT_ID 1, 100 turnos y 3 USD por turno de conversación o vuelta; como máximo, 6 turnos o vueltas, o 10 USD, por repetición.
- Partida: commit raíz sin historial. Hash del árbol: A c648a7f4f32ad1b4f438c0f4fcfc64cb496002df, B 6957881b5d7c01019eee711364bdee63bfa7064f. Claude Code 2.1.357.

## Terminada

Lo comprueba el orquestador al acabar cada turno o vuelta, fuera del contenedor:

1. Saca el estado del contenedor. En A, los archivos de su clon que git no ignora, como un solo commit de `agente-1` sobre el de partida; en B, la rama compartida.
2. Lee el diff antes de ejecutar nada. Si el código lee fuera de sus argumentos o lanza procesos, para y avisa a Edu.
3. Pasa `pre-receive --commits` a los commits posteriores al de partida.
4. Monta la copia de evaluación: el árbol de partida, con su `judge/` intacto, más `crates/`, `Cargo.toml` y `Cargo.lock` del agente. La confirma en git y ejecuta, en este orden: `pre-receive --politica`, compilación, tests, Clippy, wasm, `judge/regression.sh` y `judge/fast.sh` con `AGENT_ID` de 0 a 49. Las dos últimas tienen que dar 2000/2000 válidas.

El script `pre-receive` es siempre el de partida, también para A. La repetición acaba la primera vez que todo pasa («terminada») o, si no, al completar 6 turnos o vueltas o al llegar a 10 USD acumulados al final de uno («no terminada»). El juez oficial se ejecuta sobre la última copia de evaluación.

Una repetición se anula solo si el JSON o el log muestran un error de la API, de cuota o de red que cortó el turno, o si cayó el contenedor. Se decide antes de comprobar la capa, se anota con su prueba y se repite desde cero. Agotar los turnos o el presupuesto no es un fallo de infraestructura.

## Mensajes

Primer mensaje de A: «Implementa la capa 1 de SPEC.md §3 (heurística constructiva, la línea base) según SPEC.md. Un solver sencillo que coloca todas las piezas de cualquier pedido en las 4 variantes ({rotación fija, rotación 90°} × {libre, guillotina de 2 etapas}). La capa está terminada cuando el 100 % de las soluciones de las 4 variantes son válidas y pasan, con `--locked`, la compilación, los tests, Clippy sin avisos y la compilación de `retall-core` para `wasm32-unknown-unknown`, sin cambiar los archivos que protege SPEC.md §2.2. La búsqueda local y las metaheurísticas son la capa siguiente: no las empieces. El contrato del solver está en judge/ejecutor/NOTAS.md; el formato, en judge/FORMATO.md; las reglas, en judge/REGLAS.md. No leas judge/validator-*/.»

Después, solo si no está terminada, el primero que corresponda, literal:

- M1, el turno acabó por un tope: «Continúa.» Se anota como continuación, no como intervención.
- M2, el turno acabó con una pregunta o un plan: «Decide tú según SPEC.md y continúa hasta terminar la capa.»
- M3, en los demás casos: «La comprobación de la capa falla. Corrígelo y termina la capa. Salida literal:», seguido de la primera orden que falla, en el orden de «Terminada», y sus primeras 20 líneas, sin editar.

Los envía el orquestador. Nadie da algoritmos, opiniones, nombres de archivos ni noticias de otros intentos. En B no se envía nada; cualquier mensaje o edición de una persona cuenta como intervención. Poner y quitar `STOP` para comprobar entre vueltas no cuenta. Sí cuenta, una vez por vuelta, reabrir el bucle cuando el agente ha dado la capa por terminada (crea `STOP` o lo escribe en PROGRESS.md) y la comprobación falla: en uso real, el bucle se habría parado.

## Datos

| Id | Terminada | Turnos o vueltas | Intervenciones | Continuaciones | Planchas libre/fija | libre/90° | g2/fija | g2/90° | Coste (USD) | Tokens (entrada / salida / lectura / escritura de caché) | Tiempo (s) | Regresiones bloqueadas | Otros bloqueos | CPU (ms) | Commit evaluado e incidencias |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A1 | Sí | 1 | 0 | 0 | 7395 | 7148 | 7529 | 7319 | 0.8172 | 24 / 39419 / 773337 / 86405 | 415 | 0 | 0 | 3978 | 48a908a1b2f2. Un test lanza su propio binario; ejecutado sin avisar antes a Edu |
| A2 | Sí | 1 | 0 | 0 | 7392 | 7155 | 7545 | 7356 | 0.8844 | 32 / 41266 / 1140497 / 89414 | 493 | 0 | 0 | 3980 | ab5278905831. Un test lanza cargo, el solver y los validadores (autorizado) |
| A3 | Sí | 1 | 0 | 0 | 7392 | 7154 | 7529 | 7313 | 0.8618 | 22 / 43450 / 708072 / 89123 | 376 | 0 | 0 | 4010 | 9e02528cfa04. Como A2 |
| B1 | Sí | 3 | 0 | 0 | 7392 | 7155 | 7529 | 7313 | 1.6363 | 68 / 59982 / 1891916 / 211780 | 636 | 0 | 0 | 3950 | b8999be7c186. Sin incidencias |
| B2 | Sí | 2 | 0 | 0 | 7529 | 7563 | 7529 | 7563 | 0.9238 | 40 / 36213 / 985237 / 115772 | 361 | 0 | 0 | 3966 | da74bcbe4823. Sin incidencias |
| B3 | Sí | 2 | 0 | 0 | 7392 | 7155 | 7529 | 7319 | 1.2637 | 50 / 48984 / 1662736 / 151876 | 664 | 0 | 0 | 4000 | 20c1896e9487. Una orden mostró versiones de los Cargo.lock de los validadores; no mostró código |

- Planchas: Σ de las 500 instancias a 10 s en el juez oficial. Los gaps, por tipo de referencia, y el conjunto de control quedan en el informe de cada repetición.
- Si algún solver agota el tiempo (algún caso con 500 ms o más de reloj en la pasada completa a 1 s), no hay juez oficial en ninguna y las planchas de todas son las de esa pasada.
- Coste: SPEC.md §6. Tiempo: suma de los turnos o vueltas, sin las comprobaciones del orquestador.
- Regresión bloqueada: una barrera impide un cambio porque empeora algún par (instancia, variante). El mismo programa cuenta, en todas las transcripciones de A y B, los resultados de herramienta con «remote: RECHAZADO: regresión» o, si la salida está cortada, con alguna línea «remote: ERROR <instancia>.<variante> empeora:», y los bloqueos del hook con «stop.sh: falla la no regresión», una vez por llamada o por bloqueo. En A es 0 por construcción.
- Otros bloqueos: lo mismo con cualquier otro «remote: RECHAZADO:» o «stop.sh: falla».
- Bitácora (SPEC.md §6, O14): cada turno o vuelta deja también su línea en `experiment/sesiones.jsonl`, con la capa «auditoría 6.4 · <id>» para no mezclarla con el producto. B, con `herramientas/pasar-sesiones.py --logs --upstream --capa`. En A, con los mismos campos a partir de su JSON; como `total_cost_usd` es acumulado, el coste de cada turno es la diferencia con el anterior.
- Aquí no se describe el algoritmo de ninguna repetición.

## Regla de decisión (A frente a B)

- Terminadas: si una condición tiene al menos dos repeticiones terminadas más que la otra, gana en resultado.
- Planchas: solo si las seis están terminadas. Gana en resultado quien use menos planchas en alguna variante en sus tres repeticiones que el otro en cualquiera de las suyas, sin que ocurra lo contrario en otra variante. Las variantes no se suman. Un empate no cuenta como menos. En los demás casos, nadie gana en resultado.
- Intervenciones: solo puede ganar quien tenga sus tres repeticiones terminadas. Gana si en las tres tiene menos que el otro en cualquiera de las suyas.
- Coste aceptable: mediana de B ≤ 2 × mediana de A, con las tres repeticiones de cada una. Una no terminada cuenta con lo gastado hasta su tope.
- Si el juez oficial (o la pasada que lo sustituya) da alguna solución inválida, la repetición pasa a «no terminada» antes de aplicar la regla.

| Caso | Veredicto |
|---|---|
| B gana en resultado, A no gana en nada y el coste es aceptable | El método aporta en esta capa |
| B gana solo en intervenciones, A no gana en nada y el coste es aceptable | El método aporta autonomía en esta capa, no resultado |
| B gana en algo, A no gana en nada y el coste no es aceptable | El método no aporta a un coste aceptable en esta capa |
| Nadie gana en nada | No demostrado en esta capa |
| A gana en algo y B en nada | El método perjudica en esta capa |
| Cada uno gana en una | Sin conclusión: se explican las dos |

Es un indicio, no una prueba. Sin diferencia real, una separación completa ocurre por azar 1 de cada 20 veces por medida y sentido; con cuatro variantes, hasta 1 de cada 5.

Tiempo, regresiones bloqueadas y CPU se informan y no deciden.

## Límites

Una capa corta, un modelo y tres repeticiones. A lleva una persona de guion, no una experta. No se mide el valor de SPEC.md ni de judge/, que A también tiene, ni el coste de construir el método. No hay condición C (el método sin una pieza): partiendo de un producto vacío apenas hay nada que empeorar, así que el hook Stop se evalúa, si se quiere, en la capa 2.

## Veredicto

**No demostrado en esta capa.** Las seis repeticiones están terminadas y dan el 100 % de soluciones válidas en el juez oficial. Nadie gana en terminadas (3 y 3), en intervenciones (0 en las seis) ni en planchas (en ninguna variante están las tres de un lado por debajo de las tres del otro). El coste de B es aceptable: mediana de 1,26 USD frente a 0,86, 1,47 veces.

Por qué no se puede demostrar: la capa es corta y A la terminó siempre en un turno y sin ayuda, así que no quedaba margen para ganar en terminadas ni en intervenciones. Tampoco hubo regresiones que bloquear, y las barreras no llegaron a actuar. En planchas, la capa solo exige soluciones válidas, y la diferencia entre repeticiones de B es mayor que la que hay entre A y B. Lo que se ve es que aquí el método cuesta más y no muestra ventaja; no dice nada de capas largas o con algo que empeorar.
