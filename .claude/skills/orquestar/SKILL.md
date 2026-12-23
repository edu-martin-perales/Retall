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
