#!/usr/bin/env python3
"""Rodada A3 — mapear scripts (MonoScript) e MBs do level0.

MonoScript: extrai strings ASCII do intervalo de bytes do objeto
(o nome da classe aparece como string). Depois mapeia cada
MonoBehaviour pelo m_Script PPtr -> classe.
"""
import re
import struct
import UnityPy

LEVEL0 = "/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0"
env = UnityPy.load(LEVEL0)
f = list(env.files.values())[0]
objs = f.objects
data = open(LEVEL0, "rb").read()

STR_RE = re.compile(rb"[\x20-\x7e]{4,}")


def ascii_strings(buf):
    return [m.group(0).decode() for m in STR_RE.finditer(buf)]


def read_pptr(buf, off):
    file_id, path_id = struct.unpack_from("<iq", buf, off)
    return file_id, path_id, off + 12


def read_string(buf, off):
    (n,) = struct.unpack_from("<i", buf, off)
    off += 4
    s = buf[off:off + n]
    off += n
    off += (-off) % 4
    return s, off


# MonoScripts: pathID -> strings (classe aparece nelas)
print("=== MonoScripts (pathID -> strings) ===")
script_names = {}
for pid, o in objs.items():
    if o.type.name == "MonoScript":
        buf = data[o.byte_start:o.byte_start + o.byte_size]
        strs = ascii_strings(buf)
        # o nome da classe costuma ser a 1a string longa apos m_Name
        script_names[pid] = strs
        interesting = [s for s in strs if s in (
            "PayPalSubscriptionScreenHandler", "InAppPurchaseScreenHandler",
            "ScreenRecordingManager", "BuyingSubscription", "VideoCaptureCtrl",
            "VideoCaptureCtrlBase", "Button", "AICONTACTManager", "UIManager",
            "VideoCapture", "DatabaseManager", "MainScreenHandler")]
        if interesting:
            print(f"  script {pid}: {interesting} | todas={strs[:8]}")

# MBs: pathID -> classe via m_Script
print("\n=== MonoBehaviour -> classe ===")
mb_class = {}
for pid, o in objs.items():
    if o.type.name != "MonoBehaviour":
        continue
    buf = data[o.byte_start:o.byte_start + o.byte_size]
    off = 0
    _, _, off = read_pptr(buf, off)   # m_GameObject
    off += 4                          # m_Enabled
    sfile, spid, off = read_pptr(buf, off)  # m_Script
    name_b, off = read_string(buf, off)
    cls = "?"
    if spid in script_names:
        strs = script_names[spid]
        # a classe e em geral a string mais longa que parece nome de classe
        cands = [s for s in strs if s and s[0].isupper() and " " not in s]
        cls = cands[0] if cands else (strs[0] if strs else "?")
    mb_class[pid] = cls
    if cls in ("PayPalSubscriptionScreenHandler", "InAppPurchaseScreenHandler",
               "ScreenRecordingManager", "BuyingSubscription", "VideoCaptureCtrl",
               "VideoCaptureCtrlBase", "Button"):
        print(f"  MB {pid}: {cls} (script file {sfile}, pathID {spid}, m_Name={name_b.decode('utf-8','replace')})")

# GO 583: strings dos 3 MBs (onClick aparece como nome de metodo)
print("\n=== GO 583 — strings nos 3 MBs (2467, 2466, 2493) ===")
for cpid in (2467, 2466, 2493):
    o = objs.get(cpid)
    if o is None:
        print(f"  comp {cpid}: nao existe")
        continue
    buf = data[o.byte_start:o.byte_start + o.byte_size]
    print(f"  comp {cpid}: classe={mb_class.get(cpid, '?')} size={o.byte_size} strings={ascii_strings(buf)[:20]}")

# A57: PayPal MB — so booleano, sem valores
print("\n=== A57 — PayPal MB (sem valores) ===")
paypal = [pid for pid, c in mb_class.items() if c == "PayPalSubscriptionScreenHandler"]
print("  MBs PayPalSubscriptionScreenHandler:", paypal)
for pid in paypal:
    o = objs[pid]
    buf = data[o.byte_start:o.byte_start + o.byte_size]
    off = 0
    _, _, off = read_pptr(buf, off)
    off += 4
    _, _, off = read_pptr(buf, off)
    _, off = read_string(buf, off)
    for label in ("clientId", "clientSecretKey"):
        s, off = read_string(buf, off)
        print(f"  MB {pid} {label}: presente e nao-vazio = {len(s) > 0}")
print("  (valores NAO lidos, NAO registrados, NAO impressos)")
