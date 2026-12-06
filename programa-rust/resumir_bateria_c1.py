#!/usr/bin/env python3
"""Resume a bateria C1: lê medicao_fase3_c1/<video>_<modo>.log e imprime
a tabela 7x3 (+ warp puro) com média/p90/deteção/RSS, e os totais.
Uso: python3 resumir_bateria_c1.py [dir]"""
import json
import re
import sys
from pathlib import Path

D = Path(sys.argv[1] if len(sys.argv) > 1 else "medicao_fase3_c1")
VIDEOS = ["v01", "v02", "v03", "v04", "v05", "v06", "v07"]
MODOS = ["warp-puro", "warp", "geometrico", "overlay"]


def ler(log: Path):
    t = log.read_text(errors="replace")
    def num(pat):
        m = re.search(pat, t)
        return float(m.group(1)) if m else None
    rc = re.search(r"^rc=(\d+)", t, re.M)
    rss = re.search(r"rss_pico_kib=(\d+)", t)
    return {
        "log": log.name,
        "rc": int(rc.group(1)) if rc else None,
        "quadros": num(r"quadros processados: (\d+)"),
        "ms_medio": num(r"ms/quadro medio: ([\d.]+)"),
        "p90": num(r"ms/quadro p90: ([\d.]+)"),
        "deteccao_pct": num(r"deteccao: ([\d.]+)%"),
        "detectados": num(r"deteccao: [\d.]+% \((\d+) de"),
        "rss_mib": round(int(rss.group(1)) / 1024, 1) if rss else None,
        "trocou_modo": "troquei para o modo Geometric" in t,
        "lento": len(re.findall(r"^Lento ", t, re.M)),
        "auto_off": "auto-geometrico desligado" in t,
    }


res = {}
for v in VIDEOS:
    for m in MODOS:
        log = D / f"{v}_{m}.log"
        res[f"{v}_{m}"] = ler(log) if log.exists() else {"log": None, "falta": True}

print("| Vídeo | warp-puro ms | warp-puro p90 | warp ms | warp p90 | geo ms | geo p90 | overlay ms | overlay p90 |")
print("|---|---|---|---|---|---|---|---|---|")
for v in VIDEOS:
    c = []
    for m in MODOS:
        r = res[f"{v}_{m}"]
        c.append(f"{r.get('ms_medio')} / {r.get('p90')}" if r.get("ms_medio") is not None else "—")
    print(f"| {v} | {c[0]} | {c[1]} | {c[2]} | {c[3]} |")
print()
print("| Vídeo | warp-puro det% | warp det% | geo det% | overlay det% | warp-puro RSS | warp RSS | geo RSS | overlay RSS |")
print("|---|---|---|---|---|---|---|---|---|")
for v in VIDEOS:
    c = []
    for m in MODOS:
        r = res[f"{v}_{m}"]
        c.append((r.get("deteccao_pct"), r.get("rss_mib")))
    print(f"| {v} | {c[0][0]} | {c[1][0]} | {c[2][0]} | {c[3][0]} | {c[0][1]} | {c[1][1]} | {c[2][1]} | {c[3][1]} |")
print()
for m in MODOS:
    ms = [res[f"{v}_{m}"].get("ms_medio") for v in VIDEOS]
    p90 = [res[f"{v}_{m}"].get("p90") for v in VIDEOS]
    det = [res[f"{v}_{m}"].get("deteccao_pct") for v in VIDEOS]
    rss = [res[f"{v}_{m}"].get("rss_mib") for v in VIDEOS]
    ms = [x for x in ms if x is not None]
    p90 = [x for x in p90 if x is not None]
    det = [x for x in det if x is not None]
    rss = [x for x in rss if x is not None]
    acima = sum(1 for x in ms if x > 33)
    acima_p90 = sum(1 for x in p90 if x > 33)
    print(f"{m}: media ms={sum(ms)/len(ms):.1f} (acima de 33: {acima}/7), "
          f"p90 medio={sum(p90)/len(p90):.1f} (acima de 33: {acima_p90}/7), "
          f"deteccao media={sum(det)/len(det):.1f}%, RSS {min(rss)}-{max(rss)} MiB")
print()
for v in VIDEOS:
    for m in MODOS:
        r = res[f"{v}_{m}"]
        if r.get("trocou_modo"):
            print(f"AVISO: {v} {m} trocou sozinho para geometrico ({r['lento']} linhas Lento)")
        if r.get("rc") not in (0, None):
            print(f"AVISO: {v} {m} rc={r['rc']}")
        if r.get("falta"):
            print(f"FALTA: {v} {m} sem log")
(D / "resumo_bateria.json").write_text(json.dumps(res, indent=1, ensure_ascii=False))
print("resumo_bateria.json escrito")
