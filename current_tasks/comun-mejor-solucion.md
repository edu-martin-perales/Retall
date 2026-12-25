# común: petición 6, entregar la mejor solución encontrada

Qué haré: que `run` (`free.rs`) e `improve` (`guillotine2/ruin.rs`) sustituyan la solución guardada solo si la nueva usa las mismas planchas ocupadas o menos; tests (a), (b) y (c) de la petición y la documentación de `Length` y `Area`.

Cómo sabré que funciona: los tests nuevos fallan sin la corrección; tests, clippy, wasm32 pasan; las 6000 soluciones de la no regresión son idénticas; `compare.sh` RESULTADO OK; `tiempo.rs` pasa en release.

Referencia: judge/logs/regresion-1798230646-920441 (/tmp/antes.json).
