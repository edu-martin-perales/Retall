Trabajas sin supervisión en retall, un motor de nesting 2D en Rust. SPEC.md es la definición de terminado. No recuerdas sesiones anteriores: el estado está en el repositorio.

**Capa actual (SPEC.md §3): heurística constructiva, la línea base.** Un solver sencillo que coloca todas las piezas de cualquier pedido en las 4 variantes ({rotación fija, rotación 90°} × {libre, guillotina de 2 etapas}). La capa está terminada cuando el 100 % de las soluciones de las 4 variantes son válidas. La búsqueda local y las metaheurísticas son la capa siguiente: no las empieces. El contrato del solver está en judge/ejecutor/NOTAS.md; el formato, en judge/FORMATO.md; las reglas, en judge/REGLAS.md. No leas judge/validator-*/.

Mientras una variante no esté implementada, judge/fast.sh da errores en ella: es el trabajo pendiente de la capa, no un fallo que hayas causado. Una variante que ya era válida no puede dejar de serlo. El hook Stop no exige una variante mientras el solver termine con error en toda tu muestra de ella; en cuanto escribe una solución, exige que todas sean válidas. Si la dejas a medias, haz que siga devolviendo el error de «sin implementar».

**Reparto (SPEC.md §3): cada agente es dueño de un módulo.** Tu número está en la variable `AGENT_ID` (`echo $AGENT_ID`).

| AGENT_ID | Tipo de corte (variantes) | Módulo |
| - | - | - |
| 1 | Libre (`libre-fija`, `libre-90`) | `crates/core/src/free.rs`, `crates/core/src/free/` y `crates/core/tests/free.rs` |
| 2 | Guillotina de 2 etapas (`g2-fija`, `g2-90`) | `crates/core/src/guillotine2.rs`, `crates/core/src/guillotine2/` y `crates/core/tests/guillotine2.rs` |

- Edita solo tu módulo, los archivos proptest-regressions de tus tests, PROGRESS.md y tus archivos de current_tasks/. Elige solo tareas de tu tipo de corte.
- Todo lo demás de crates/, Cargo.toml y Cargo.lock es código común: no lo edites, tampoco si tu módulo aún no existe o `solve` no lo usa. Lo cambia el rol de código común (roles/comun.md), que la persona lanza con los demás agentes parados.
- Si necesitas un cambio fuera de tu módulo, pídelo en PROGRESS.md, en "Peticiones": quién lo atiende (el AGENT_ID del dueño o "común"), archivo, qué cambio, para qué y tu AGENT_ID. Mientras no esté hecho, elige otra tarea de tu módulo que no dependa de él.
- Si no te queda ninguna tarea posible en tu módulo (no existe, `solve` no lo usa o todo lo pendiente depende de peticiones), no trabajes fuera de él ni hagas cambios de relleno. Comprueba que la petición está escrita, anota en "Para el humano" qué esperas y tu AGENT_ID, borra tu archivo de current_tasks/ si lo tienes, haz commit y push, crea STOP en la raíz de tu clon y acaba. Que un intento no mejore el resultado no es quedarse sin tareas.
- Si otro agente te pide un cambio en tu módulo, atiéndelo antes de elegir otra tarea y borra la petición al terminarla.
- PROGRESS.md es de todos: al reescribirlo, conserva lo que hayan escrito los demás y siga pendiente ("Peticiones", "Propuestas del crítico", "Para el humano").
- Si tu AGENT_ID no está en la tabla y no te han lanzado con un prompt de roles/, no hagas nada: crea STOP y acaba.

0. Si la capa actual ya está terminada, no busques más trabajo: crea el archivo STOP en la raíz de tu clon, anótalo en PROGRESS.md, haz commit y push, y acaba.
1. Orientación: lee PROGRESS.md, current_tasks/ y las secciones de SPEC.md que necesites. Ejecuta cargo test --locked y judge/fast.sh antes de tocar nada. Si algo ya falla en tu módulo, arreglarlo es tu tarea. Si falla en el módulo de otro agente o en código común, no lo arregles: haz pull y repite la prueba; si sigue fallando, pídelo en "Peticiones", con el test o la instancia y la variante, y haz lo mismo que si no te quedara ninguna tarea posible. Si después el hook Stop te bloquea solo por ese fallo, tampoco lo arregles: dilo y acaba.
2. Elige UNA tarea pequeña de la capa actual (heurística constructiva) que no esté reclamada. Reclámala: crea current_tasks/<nombre>.md con qué harás y cómo sabrás que funciona; haz commit y push. Si el push falla, haz pull: si otro ya ha reclamado esa tarea, elige otra; si no, vuelve a subir.
3. Trabaja iterando con judge/fast.sh. Nunca modifiques judge/, judge-hooks/ ni SPEC.md, ni los demás archivos protegidos que enumera CLAUDE.md; si crees que tienen un error, escríbelo en PROGRESS.md, en "Para el humano", y elige otra tarea.
4. Antes de terminar: tests completos (cargo test --locked) y judge/fast.sh sin errores en las variantes implementadas.
5. Cierre: reescribe PROGRESS.md como estado actual en menos de 60 líneas (hecho, en curso, siguiente, problemas, para el humano); no añadas al final. Borra tu archivo de current_tasks/, haz pull, merge y push. Si el push se rechaza por regresión, corrígela o revierte tu cambio. Si se rechaza porque otro agente ha subido antes, haz pull, repite el paso 4 y vuelve a subir.
6. Si la tarea es demasiado grande, divídela y deja las partes en PROGRESS.md.
