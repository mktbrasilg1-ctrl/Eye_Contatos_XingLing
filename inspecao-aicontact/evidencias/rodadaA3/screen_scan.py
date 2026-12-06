#!/usr/bin/env python3
"""Rodada A3 — mapear qual tela cada DisplaySpecificScreen mostra."""
import re

IL = "/home/hatch/workspace/icontact/rodadaA2/Assembly-CSharp.il"
lines = open(IL).read().splitlines()
targets = [41868, 41884, 41996, 42000, 42210, 42214, 42518, 42522,
           42583, 42587, 44499, 44682, 45379, 45713, 45718, 45973, 45977]
names = {0: "Splash", 1: "FreeTrial", 2: "PayPalSubscription",
         3: "InAppPurchaseSubscription", 4: "TermsAndConditions", 5: "Main"}
cur_meth = "?"
for i, ln in enumerate(lines, 1):
    if ".method" in ln:
        m = re.search(r"::([A-Za-z_][\w`]*)\s*\(", ln + " " + (lines[i] if i < len(lines) else ""))
        if m:
            cur_meth = m.group(1)
    if i in targets:
        val = None
        for j in range(max(0, i - 40), i):
            m1 = re.search(r"ldc\.i4\.(\d)\b", lines[j])
            m2 = re.search(r"ldc\.i4(?:\.s)?\s+(-?\d+)", lines[j])
            if m1:
                val = m1.group(1)
            elif m2:
                val = m2.group(1)
        print(f"L{i}: {cur_meth} -> ScreenName {val} ({names.get(int(val), '?') if val else '?'})")
