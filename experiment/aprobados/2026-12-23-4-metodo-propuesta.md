# 4 · Cambios a docs/METODO.md (Edu aprueba M1, M2 y M3 el 2026-12-23)

## M1 · 5.3, run_agent.sh: stderr fuera del JSON

Motivo: sin aceptar la confianza en la carpeta, `claude -p` escribe un aviso en stderr. Con `2>&1` se mezcla con el JSON, `jq` falla y sesiones.jsonl pierde el coste y los turnos. Comprobado en el contenedor el 2026-12-23.

Antes:
```
         --max-turns 100 --output-format json > "$LOG" 2>&1
```
Después:
```
         --max-turns 100 --output-format json > "$LOG" 2> "${LOG%.json}.err"
```

## M2 · 4.2, punto 3: el firewall de la feature

Motivo: la feature de Claude Code instala su propio `/usr/local/bin/init-firewall.sh`, más permisivo, y sobrescribe el del proyecto.

Antes:
```
y el registro de paquetes del lenguaje; nada más.
```
Después:
```
y el registro de paquetes del lenguaje; nada más. Dale otro nombre y otra carpeta: la feature del punto 1 instala su propio /usr/local/bin/init-firewall.sh, más permisivo, y sobrescribiría el tuyo. sudo solo debe permitir ejecutar el tuyo.
```

## M3 · Puerta del bloque 4, punto 2: los tests del juez

Motivo: si el producto aún no tiene tests, «los tests del proyecto pasan» no comprueba nada; los del juez sí.

Antes:
```
2. Los tests del proyecto pasan y `judge/fast.sh`
```
Después:
```
2. Los tests del proyecto y los del juez pasan y `judge/fast.sh`
```
