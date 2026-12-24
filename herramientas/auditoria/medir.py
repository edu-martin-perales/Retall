#!/usr/bin/env python3
"""Mide una repetición de la auditoría y escribe su fila de la tabla de experiment/auditoria.md (docs/METODO.md, 6.4).

    herramientas/auditoria/medir.py <id> [--intervenciones n] [--planchas rapido] [--bitacora]

Lee ../retall-auditoria/<id>/: retall-logs/, evaluacion/ y transcripciones/. Si el contenedor existe, antes copia de
él las transcripciones. --bitacora añade a experiment/sesiones.jsonl los turnos de A que falten; las vueltas de B
las pasa herramientas/pasar-sesiones.py. Los avisos salen por stderr; con avisos, el código es 1.
"""
import argparse
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent.parent
AUD = Path(os.environ.get("RETALL_AUDITORIA", RAIZ.parent / "retall-auditoria")).resolve()
sys.dont_write_bytecode = True  # sin __pycache__ en el repositorio
_spec = importlib.util.spec_from_file_location("pasar_sesiones", AQUI.parent / "pasar-sesiones.py")
ps = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ps)
avisa = ps.avisa

VARIANTES = ["libre-fija", "libre-90", "g2-fija", "g2-90"]
# Tipos de token: nombre en la transcripción y en modelUsage, en el orden de la tabla.
TOKENS = [("input_tokens", "inputTokens"), ("output_tokens", "outputTokens"),
          ("cache_read_input_tokens", "cacheReadInputTokens"),
          ("cache_creation_input_tokens", "cacheCreationInputTokens")]
M1 = "Continúa."
RECHAZO = re.compile(r"remote: RECHAZADO:( regresión)?")
# Con la salida cortada puede faltar la línea final: bastan las del juez (experiment/auditoria.md).
EMPEORA = re.compile(rf"remote: ERROR \S+\.(?:{'|'.join(VARIANTES)}) empeora:")
HOOK = re.compile(r"stop\.sh: falla( la no regresión)?")


def leer_jsonl(ruta):
    if not ruta.exists():
        return []
    lineas = []
    for n, texto in enumerate(ruta.read_text(encoding="utf-8").splitlines(), 1):
        if texto.strip():
            try:
                lineas.append(json.loads(texto))
            except ValueError:
                avisa(f"{ruta}: la línea {n} no es JSON")
    return lineas


def copiar_transcripciones(d):
    destino = d / "transcripciones"
    r = subprocess.run(["docker", "ps", "-aq", "--filter", f"label=devcontainer.local_folder={d}/retall"],
                       capture_output=True, text=True)
    ids = r.stdout.split()
    if len(ids) == 1:
        nueva = d / "transcripciones.nueva"
        shutil.rmtree(nueva, ignore_errors=True)
        r = subprocess.run(["docker", "cp", "-q", f"{ids[0]}:/home/agente/.claude/projects", str(nueva)],
                           capture_output=True, text=True)
        if r.returncode == 0:
            shutil.rmtree(destino, ignore_errors=True)
            nueva.rename(destino)
            return destino
        avisa(f"no se pueden copiar las transcripciones: {r.stderr.strip()}")
    if not destino.is_dir():
        avisa("no hay transcripciones: los tokens no se contrastan y los bloqueos salen a 0")
    return destino


def texto(contenido):
    """Texto de un `content`: una cadena o una lista de bloques."""
    if isinstance(contenido, str):
        return contenido
    return "\n".join(b.get("text", "") for b in contenido or [] if isinstance(b, dict))


def leer_transcripciones(carpeta):
    """Tokens por sesión, bloqueos, búsquedas pedidas y lecturas de los validadores, con los subagentes."""
    mensajes, bloqueos, web, validadores = {}, {}, set(), {}
    for ruta in sorted(carpeta.rglob("*.jsonl")):
        partes = ruta.relative_to(carpeta).parts
        sesion = partes[1].removesuffix(".jsonl") if len(partes) > 1 else ruta.stem  # <proyecto>/<sesión>[/subagents/...]
        for d in leer_jsonl(ruta):
            m = d.get("message")
            if d.get("type") not in ("assistant", "user") or not isinstance(m, dict):
                continue  # Las demás líneas repiten mensajes (api-request-blob) o no los llevan.
            bloques = m["content"] if isinstance(m.get("content"), list) else []
            if d["type"] == "assistant":
                if m.get("id") and m.get("usage"):
                    mensajes.setdefault(sesion, {})[m["id"]] = m["usage"]  # Varias líneas por mensaje: vale la última.
                for b in bloques:
                    if b.get("type") == "tool_use":
                        if b.get("name") in ("WebSearch", "WebFetch"):
                            web.add(b["id"])
                        elif b.get("name") in ("Read", "Grep", "Glob", "Bash"):
                            entrada = {k: v for k, v in b["input"].items() if k != "description"}
                            if "validator-" in json.dumps(entrada):
                                validadores[b["id"]] = f"{b['name']} {json.dumps(entrada, ensure_ascii=False)}"
                continue
            # Una vez por llamada (tool_use_id) y una vez por bloqueo del hook (uuid).
            hallazgos = [(b["tool_use_id"], RECHAZO, texto(b.get("content"))) for b in bloques if b.get("type") == "tool_result"]
            if d.get("isMeta") and texto(m.get("content")).startswith("Stop hook feedback:"):
                hallazgos.append((d["uuid"], HOOK, texto(m["content"])))
            for clave, patron, t in hallazgos:
                for regresion in patron.findall(t):
                    bloqueos.setdefault(clave, set()).add("regresion" if regresion else "otro")
                if patron is RECHAZO and EMPEORA.search(t):
                    bloqueos.setdefault(clave, set()).add("regresion")
    sumas = {s: [sum(u.get(t) or 0 for u in ms.values()) for t, _ in TOKENS] for s, ms in mensajes.items()}
    cuenta = {c: sum(c in v for v in bloqueos.values()) for c in ("regresion", "otro")}
    return sumas, cuenta, len(web), list(validadores.values())


def tokens_json(log):
    return [sum(m.get(k, 0) for m in log["modelUsage"].values()) for _, k in TOKENS]


def busquedas(log):
    return sum(m.get("webSearchRequests", 0) for m in log["modelUsage"].values())


def tipo_mensaje(ruta, n):
    """Clase del mensaje del guion: inicial, continuacion o intervencion."""
    if n == 1:
        return "inicial"
    return "continuacion" if ruta.read_text(encoding="utf-8").strip() == M1 else "intervencion"


def leer_turnos(d, es_a):
    """Un diccionario por turno o vuelta, con su JSON en `log`."""
    logs, turnos = d / "retall-logs", []
    for n, t in enumerate(leer_jsonl(logs / ("turnos.jsonl" if es_a else "sesiones.jsonl")), 1):
        if es_a:
            log = ps.leer_objeto(logs / t["log"])
            t["tipo"] = tipo_mensaje(logs / t["log"].replace(".json", ".mensaje"), n)
        else:
            fin = ps.datetime.strptime(t["fecha"], ps.FECHA).replace(tzinfo=ps.timezone.utc).timestamp()
            log = ps.log_de_sesion(logs, t["agente"], t["commit"], int(fin) - t["segundos"])
        if log is None or not log.get("modelUsage"):
            avisa(f"turno o vuelta {n}: sin JSON válido o sin uso; no cuenta en el coste ni en los tokens")
            log = None
        turnos.append({**t, "n": n, "log": log})
    return turnos


def totales(turnos, es_a):
    """Coste, tokens por sesión según el JSON y búsquedas. En A el último JSON ya acumula los turnos anteriores."""
    validos = [t["log"] for t in turnos if t["log"]]
    anterior = 0
    for t in turnos:
        if t["log"]:
            total = t["log"]["total_cost_usd"]
            t["coste"] = total - anterior if es_a else total
            if es_a:
                if t["coste"] < 0:
                    avisa(f"turno {t['n']}: el coste acumulado baja de {anterior} a {total}; --resume no lo conservó")
                anterior = total
    if es_a:
        if len({l["session_id"] for l in validos}) > 1:
            avisa("los turnos de A no son de una sola sesión")
        validos = validos[-1:]
    return (sum(l["total_cost_usd"] for l in validos), {l["session_id"]: tokens_json(l) for l in validos},
            sum(busquedas(l) for l in validos))


def ultima_evaluacion(d):
    ns = [int(p.name) for p in (d / "evaluacion").glob("[0-9]*") if (p / "resumen.json").exists()]
    return ps.leer_objeto(d / "evaluacion" / str(max(ns)) / "resumen.json") if ns else None


def planchas(ident, evaluacion, rapido):
    if rapido:
        p = ((evaluacion or {}).get("rapido") or {}).get("planchas", {})
        return [p.get(v) for v in VARIANTES]
    informe = RAIZ / "experiment" / f"oficial-auditoria-{ident}.txt"
    t = informe.read_text(encoding="utf-8") if informe.exists() else ""
    encontradas = dict(re.findall(r"^(\S+) (\d+)$", t, re.M))
    return [encontradas.get(v) for v in VARIANTES]


def linea_bitacora(ident, d, t):
    """Un turno de A con los campos de pasar-sesiones.py (SPEC.md §6, O14)."""
    log = t["log"] or {}
    uso = log.get("modelUsage")
    e = d / "evaluacion" / str(t["n"])
    reg, commit = ps.leer_objeto(e / "regresion.json"), (e / "commit")
    return {
        "id": f"{ident}_turno{t['n']}_{t['fecha']}", "fecha": t["fecha"], "agente": "1",
        "session_id": log.get("session_id"), "capa": f"auditoría 6.4 · {ident}",
        "modelo": sorted(uso) if uso else None, "esfuerzo": t["esfuerzo"],
        "coste_usd": t.get("coste"), "segundos": t["segundos"], "turnos": log.get("num_turns"),
        "error": log.get("is_error", "log no JSON"), "intervenciones_humanas": int(t["tipo"] == "intervencion"),
        "commit_inicio": ps.git(d / "retall" / ".git", "rev-parse", "HEAD"), "commits_aceptados": [],
        "no_regresion": reg and {
            "commit": commit.read_text().strip(), "modo": reg["modo"], "conjunto": reg["conjunto"],
            "semilla": reg["semilla"], "limite": reg["limite"],
            "variantes": {m["variante"]: {k: m["total"][k] for k in ps.METRICAS} for m in reg["metricas"]}},
        "tests": t["tests"], "busquedas_web": t.get("busquedas"), "fuentes_no_oficiales": None,
    }


def escribir_bitacora(ident, d, turnos, salida):
    previo = salida.read_text(encoding="utf-8") if salida.exists() else ""
    hechas = {json.loads(l).get("id") for l in previo.splitlines() if l.strip()}
    anterior = 0
    for t in turnos:  # modelUsage también acumula con --resume.
        if t["log"]:
            t["busquedas"], anterior = busquedas(t["log"]) - anterior, busquedas(t["log"])
    nuevas = [l for l in (linea_bitacora(ident, d, t) for t in turnos) if l["id"] not in hechas]
    with salida.open("a", encoding="utf-8") as f:
        if nuevas and previo and not previo.endswith("\n"):
            f.write("\n")
        f.writelines(json.dumps(l, ensure_ascii=False) + "\n" for l in nuevas)
    print(f"{len(nuevas)} turnos añadidos a {salida}", file=sys.stderr)


def main():
    p = argparse.ArgumentParser(description="Mide una repetición de la auditoría del método.")
    p.add_argument("id")
    p.add_argument("--intervenciones", type=int, help="en B, las de la repetición; en A salen de los mensajes")
    p.add_argument("--planchas", choices=["oficial", "rapido"], default="oficial",
                   help="rapido: las de la pasada a 1 s, si algún solver agota el tiempo")
    p.add_argument("--bitacora", action="store_true", help="solo en A: añade sus turnos a la bitácora")
    p.add_argument("--salida", type=Path, default=RAIZ / "experiment" / "sesiones.jsonl", help="bitácora")
    a = p.parse_args()
    d, es_a = AUD / a.id, a.id.startswith("A")
    if not re.fullmatch(r"[AB]\d+", a.id) or not d.is_dir():
        sys.exit(f"No existe la repetición {d}")
    if a.bitacora and not es_a:
        sys.exit("Las vueltas de B se pasan con herramientas/pasar-sesiones.py --logs --upstream --capa")

    turnos = leer_turnos(d, es_a)
    if not turnos:
        avisa("no hay ningún turno o vuelta en retall-logs/")
    coste, json_por_sesion, web_json = totales(turnos, es_a)
    trans, bloqueos, web_trans, validadores = leer_transcripciones(copiar_transcripciones(d))
    for sesion, esperado in json_por_sesion.items():
        if trans.get(sesion) != esperado:
            avisa(f"sesión {sesion}: tokens de la transcripción {trans.get(sesion)}, del JSON {esperado}")
    for sesion in trans.keys() - json_por_sesion.keys():
        avisa(f"la sesión {sesion} está en las transcripciones y no en los JSON: {trans[sesion]}")
    if web_json or web_trans:
        avisa(f"búsquedas web: {web_json} hechas, {web_trans} llamadas a WebSearch o WebFetch")
    for v in validadores:
        avisa(f"menciona judge/validator-*/: {v[:300]}")

    intervenciones, continuaciones = a.intervenciones, 0
    if es_a:
        cuenta = [t["tipo"] for t in turnos]
        continuaciones = cuenta.count("continuacion")
        if intervenciones is None:
            intervenciones = cuenta.count("intervencion")
    ev = ultima_evaluacion(d)
    if ev is None:
        avisa("no hay ninguna evaluación comprobada (evaluar.sh)")
    ev = ev or {}
    tokens = [sum(c) for c in zip(*json_por_sesion.values())] or [0] * 4
    dato = lambda x: "pendiente" if x is None else x
    fila = [
        a.id, {True: "Sí", False: "No"}.get(ev.get("terminada"), "pendiente"), len(turnos), dato(intervenciones),
        continuaciones, *map(dato, planchas(a.id, ev, a.planchas == "rapido")), f"{coste:.4f}",
        " / ".join(map(str, tokens)), sum(t["segundos"] for t in turnos), bloqueos["regresion"], bloqueos["otro"],
        dato((ev.get("regresion") or {}).get("cpu_ms")),
        f"{ev['commit'][:12]} ({web_json} búsquedas web, {len(validadores)} menciones de validator-)" if ev else "pendiente",
    ]
    print("| " + " | ".join(map(str, fila)) + " |")
    if a.bitacora:
        escribir_bitacora(a.id, d, turnos, a.salida)
    return 1 if ps.avisos else 0


if __name__ == "__main__":
    sys.exit(main())
