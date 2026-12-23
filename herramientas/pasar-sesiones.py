#!/usr/bin/env python3
"""Pasa las sesiones del bucle a la bitácora experiment/sesiones.jsonl (SPEC.md §6 y O14).

Se ejecuta en tu ordenador, no en el contenedor:
    herramientas/pasar-sesiones.py [--esfuerzo high] [--intervenciones 0] ...

Lee ../retall-logs/sesiones.jsonl, el JSON de cada sesión y los resultados de la no regresión de
../retall-upstream.git/regression-cache/. Solo añade las sesiones que faltan: no cambia las líneas
que ya están. Lo que los datos no dicen queda como null, salvo que lo des como argumento.
"""
import argparse
import json
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
FECHA = "%Y-%m-%dT%H:%M:%SZ"
METRICAS = [
    "instancias", "validas", "grupos_completos", "gap_optimo", "gap_mejor_conocida", "gap_l",
    "gap_relajada_l", "gap_relajada_area", "gap_area", "secundaria_optimo",
    "secundaria_mejor_conocida",
]
avisos = 0


def avisa(texto):
    global avisos
    avisos += 1
    print(f"AVISO: {texto}", file=sys.stderr)


def git(repo, *args):
    """Salida de git, o None si falla."""
    r = subprocess.run(["git", f"--git-dir={repo}", *args], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else None


def leer_objeto(ruta):
    """El objeto JSON de un archivo, o None si no se puede leer."""
    try:
        dato = json.loads(ruta.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None
    return dato if isinstance(dato, dict) else None


def log_de_sesion(logs, agente, commit, inicio):
    """JSON de la sesión. `fecha` se toma un instante después de medir `segundos`: 2 s de margen."""
    for s in range(inicio, inicio - 3, -1):
        ruta = logs / f"agente{agente}_{commit}_{s}.json"
        if ruta.exists():
            return leer_objeto(ruta)
    return None


def capa_del_prompt(repo, commit):
    """Capa que anunciaba AGENT_PROMPT.md en el commit de partida."""
    texto = git(repo, "show", f"{commit}:AGENT_PROMPT.md") or ""
    m = re.search(r"\*\*Capa actual[^:*]*:\s*(.+?)\.?\*\*", texto)
    return m.group(1) if m else None


def commits_aceptados(repo, agente, inicio, fin):
    """Commits del agente en la rama compartida, hechos durante la sesión, del más nuevo al más viejo."""
    salida = git(repo, "log", "--format=%H%x09%ct%x09%an", "HEAD")
    if salida is None:
        return None
    filas = (f.split("\t", 2) for f in salida.splitlines())
    return [h for h, t, autor in filas if autor == f"agente-{agente}" and inicio <= int(t) <= fin]


def no_regresion(repo, commits):
    """Métricas del último de los commits que tenga resultados guardados."""
    for c in commits:
        ruta = repo / "regression-cache" / f"{c}.json"
        if not ruta.exists():
            continue  # Solo se evalúa el último commit de cada push.
        d = leer_objeto(ruta)
        if d is None or d.get("formato") != "retall-resultados/1" or d.get("modo") != "regresion":
            avisa(f"{ruta} no es un resultado de la no regresión; métricas en null")
            return None
        return {
            "commit": c,  # El campo `commit` del archivo dice «desconocido».
            "modo": d["modo"], "conjunto": d["conjunto"], "semilla": d["semilla"], "limite": d["limite"],
            "variantes": {m["variante"]: {k: m["total"][k] for k in METRICAS} for m in d["metricas"]},
        }
    return None


def convertir(linea, clave, a):
    agente, commit, fecha = linea["agente"], linea["commit"], linea.get("fecha")
    log = commits = inicio = None
    if fecha is None:
        avisa(f"{clave}: sesión sin JSON; run_agent.sh no guardó fecha, coste ni tiempo")
    else:
        fin = int(datetime.strptime(fecha, FECHA).replace(tzinfo=timezone.utc).timestamp())
        inicio = fin - linea["segundos"]
        log = log_de_sesion(a.logs, agente, commit, inicio)
        if log is None:
            avisa(f"{clave}: no se encuentra o no se puede leer el JSON de la sesión; modelo en null")
        commits = commits_aceptados(a.upstream, agente, inicio, fin)
    uso = (log or {}).get("modelUsage")
    return {
        "id": clave,
        "fecha": fecha,
        "agente": agente,
        "session_id": (log or {}).get("session_id"),
        "capa": a.capa or capa_del_prompt(a.upstream, commit),
        "modelo": sorted(uso) if uso else None,
        "esfuerzo": a.esfuerzo or linea.get("esfuerzo"),
        "coste_usd": linea.get("coste_usd"),
        "segundos": linea.get("segundos"),
        "turnos": linea.get("turnos"),
        "error": linea.get("error"),
        "intervenciones_humanas": a.intervenciones,
        "commit_inicio": git(a.upstream, "rev-parse", "--verify", "--quiet", f"{commit}^{{commit}}") or commit,
        "commits_aceptados": commits,
        "no_regresion": no_regresion(a.upstream, commits or []),
        "tests": a.tests or linea.get("tests"),
        "busquedas_web": sum(m.get("webSearchRequests", 0) for m in uso.values()) if uso else None,
        "fuentes_no_oficiales": a.fuentes,
    }


def main():
    p = argparse.ArgumentParser(
        description="Añade a experiment/sesiones.jsonl las sesiones del bucle que falten.",
        epilog="Los datos que des como argumento se aplican a todas las sesiones que se añadan en esta ejecución.")
    p.add_argument("--esfuerzo", help="nivel de esfuerzo")
    p.add_argument("--intervenciones", type=int, help="intervenciones humanas en cada sesión")
    p.add_argument("--tests", help="estado de los tests al acabar la sesión")
    p.add_argument("--fuentes", help="fuentes no oficiales usadas")
    p.add_argument("--capa", help="fase o capa; por defecto, la de AGENT_PROMPT.md en el commit de partida")
    p.add_argument("--logs", type=Path, default=RAIZ.parent / "retall-logs")
    p.add_argument("--upstream", type=Path, default=RAIZ.parent / "retall-upstream.git")
    p.add_argument("--salida", type=Path, default=RAIZ / "experiment" / "sesiones.jsonl")
    a = p.parse_args()

    if git(a.upstream, "rev-parse", "HEAD") is None:
        sys.exit(f"No se puede leer el repositorio compartido: {a.upstream}")
    try:
        origen = (a.logs / "sesiones.jsonl").read_text(encoding="utf-8").splitlines()
        previo = a.salida.read_text(encoding="utf-8") if a.salida.exists() else ""
        hechas = {json.loads(l).get("id") for l in previo.splitlines() if l.strip()}
    except (OSError, ValueError, AttributeError) as e:
        sys.exit(f"No se puede leer el origen o la bitácora; no se ha escrito nada: {e}")

    nuevas, sin_fecha = [], {}
    for n, texto in enumerate(origen, 1):
        if not texto.strip():
            continue
        try:
            linea = json.loads(texto)
            clave = f"agente{linea['agente']}_{linea['commit']}_"
            if linea.get("fecha"):
                clave += linea["fecha"]
            else:  # Las líneas de error no llevan fecha: se numeran por agente y commit.
                sin_fecha[clave] = sin_fecha.get(clave, 0) + 1
                clave += f"error{sin_fecha[clave]}"
            if clave in hechas:
                continue
            nueva = convertir(linea, clave, a)
        except (ValueError, KeyError, TypeError) as e:
            avisa(f"línea {n} de sesiones.jsonl sin pasar: {type(e).__name__} {e}")
            continue
        hechas.add(clave)
        nuevas.append(nueva)

    if nuevas:
        with a.salida.open("a", encoding="utf-8") as f:
            if previo and not previo.endswith("\n"):
                f.write("\n")
            f.writelines(json.dumps(s, ensure_ascii=False) + "\n" for s in nuevas)
    for s in nuevas:
        faltan = [k for k, v in s.items() if v is None]
        print(f"{s['id']}: añadida; en null: {', '.join(faltan) or 'nada'}")
    print(f"{len(nuevas)} sesiones añadidas a {a.salida}; {avisos} avisos.")
    return 1 if avisos else 0


if __name__ == "__main__":
    sys.exit(main())
