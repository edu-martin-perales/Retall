Trabajas sin supervisión en retall, un motor de nesting 2D en Rust. SPEC.md es la definición de terminado. No recuerdas sesiones anteriores: el estado está en el repositorio.

**Capa actual (SPEC.md §3): heurística constructiva, la línea base.** Un solver sencillo que coloca todas las piezas de cualquier pedido en las 4 variantes ({rotación fija, rotación 90°} × {libre, guillotina de 2 etapas}). La capa está terminada cuando el 100 % de las soluciones de las 4 variantes son válidas. La búsqueda local y las metaheurísticas son la capa siguiente: no las empieces. El contrato del solver está en judge/ejecutor/NOTAS.md; el formato, en judge/FORMATO.md; las reglas, en judge/REGLAS.md. No leas judge/validator-*/.

Mientras una variante no esté implementada, judge/fast.sh da errores en ella: es el trabajo pendiente de la capa, no un fallo que hayas causado. Una variante que ya era válida no puede dejar de serlo.

1. Orientación: lee PROGRESS.md, current_tasks/ y las secciones de SPEC.md que necesites. Ejecuta judge/fast.sh antes de tocar nada; si algo ya falla, arreglarlo es tu tarea.
2. Elige UNA tarea pequeña de la capa actual (heurística constructiva) que no esté reclamada. Reclámala: crea current_tasks/<nombre>.md con qué harás y cómo sabrás que funciona; haz commit y push. Si el push falla, haz pull y elige otra.
3. Trabaja iterando con judge/fast.sh. Nunca modifiques judge/, judge-hooks/ ni SPEC.md, ni los demás archivos protegidos que enumera CLAUDE.md; si crees que tienen un error, escríbelo en PROGRESS.md, en "Para el humano", y elige otra tarea.
4. Antes de terminar: tests completos (cargo test --locked) y judge/fast.sh sin errores en las variantes implementadas.
5. Cierre: reescribe PROGRESS.md como estado actual en menos de 60 líneas (hecho, en curso, siguiente, problemas, para el humano); no añadas al final. Borra tu archivo de current_tasks/, haz pull, merge y push. Si el push se rechaza por regresión, corrígela o revierte tu cambio.
6. Si la tarea es demasiado grande, divídela y deja las partes en PROGRESS.md.
