#!/usr/bin/env python3
"""Rodada A3 — para cada linha-alvo do IL, dizer em qual classe/metodo
ela esta e qual ldc.i4 foi carregado antes (para mapear qual tela o
DisplaySpecificScreen mostra e onde o appVersion desvia o fluxo)."""
import re

IL = "/home/hatch/workspace/icontact/rodadaA2/Assembly-CSharp.il"
lines = open(IL).read().splitlines()
targets = [34706, 34868, 34880, 38314, 40282, 57826,
           41868, 41884, 41996, 42000, 42210, 42214, 42518, 42522,
           42583, 42587, 44499, 44682, 45379, 45713, 45718, 45973, 45977]
cur_cls = "?"
cur_meth = "?"
for i, ln in enumerate(lines, 1):
    m = re.match(r"\s*\.class\s+.*\b([A-Za-z_][\w`]*)\s*$", ln)
    if m and "nested" not in ln and "extends" not in ln:
        cur_cls = m.group(1)
    if ".method" in ln:
        nxt = lines[i] if i < len(lines) else ""
        mm = re.search(r"([A-Za-z_][\w`.]*)\s*\(", ln + " " + nxt)
        if mm:
            cur_meth = mm.group(1)
    if i in targets:
        ldc = None
        for j in range(max(0, i - 13), i):
            mm2 = re.search(r"ldc\.i4(?:\.s)?\s+(-?\d+|0x[0-9a-fA-F]+)", lines[j])
            if mm2:
                ldc = mm2.group(1)
        print(f"L{i}: {cur_cls}::{cur_meth}  ldc_antes={ldc}  | {ln.strip()[:90]}")
