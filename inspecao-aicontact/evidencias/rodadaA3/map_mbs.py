#!/usr/bin/env python3
"""Rodada A3 — mapear MBs do level0 para classes (scripts em
globalgamemanagers.assets, fileID 1) e resolver os alvos restantes.

- A57: MB do PayPalSubscriptionScreenHandler -> clientId/clientSecretKey
  SOMENTE booleano presente/nao-vazio. NUNCA imprimir conteudo.
- A58: MBs ModalButton na cena + alvo do onClick do botao 2466.
- A59: MBs InAppPurchaseScreenHandler / BuyingSubscription na cena.
- A61: MB VideoCaptureCtrl na cena (GO + campos).
"""
import re
import struct
import UnityPy

BASE = "/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/"
LEVEL0 = BASE + "level0"
GGM = BASE + "globalgamemanagers.assets"

STR = re.compile(rb"[\x20-\x7e]{4,}")


def ascii_strings(buf):
    return [m.group(0).decode() for m in STR.finditer(buf)]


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


# scripts em globalgamemanagers.assets: pathID -> m_ClassName (1a string)
genv = UnityPy.load(GGM)
gf = list(genv.files.values())[0]
gdata = open(GGM, "rb").read()
scripts = {}
for pid, o in gf.objects.items():
    if o.type.name == "MonoScript":
        buf = gdata[o.byte_start:o.byte_start + o.byte_size]
        strs = ascii_strings(buf)
        if strs:
            scripts[pid] = strs[0]

WANT = ["PayPalSubscriptionScreenHandler", "InAppPurchaseScreenHandler",
        "ScreenRecordingManager", "BuyingSubscription", "VideoCaptureCtrl",
        "VideoCaptureCtrlBase", "ModalButton", "Button", "AICONTACTManager"]

env = UnityPy.load(LEVEL0)
f = list(env.files.values())[0]
objs = f.objects
data = open(LEVEL0, "rb").read()

# GameObject names
go_names = {}
for pid, o in objs.items():
    if o.type.name == "GameObject":
        try:
            go_names[pid] = o.read_typetree().get("m_Name", "?")
        except Exception:
            go_names[pid] = "?"

print("=== MBs das classes de interesse (level0) ===")
mb_of = {}
for pid, o in objs.items():
    if o.type.name != "MonoBehaviour":
        continue
    buf = data[o.byte_start:o.byte_start + o.byte_size]
    off = 0
    go_fid, go_pid, off = read_pptr(buf, off)
    off += 4
    sfile, spid, off = read_pptr(buf, off)
    name_b, off = read_string(buf, off)
    cls = scripts.get(spid, "?") if sfile == 1 else f"?file{sfile}"
    if cls in WANT:
        mb_of.setdefault(cls, []).append(pid)
        print(f"  MB {pid}: {cls} no GO {go_pid} '{go_names.get(go_pid, '?')}' (m_Name={name_b.decode('utf-8','replace')})")

# A57
print("\n=== A57 — PayPal MB (sem valores) ===")
for pid in mb_of.get("PayPalSubscriptionScreenHandler", []):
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

# A58: ModalButton MBs + alvo do onClick do botao 2466
print("\n=== A58 — ModalButton na cena ===")
for pid in mb_of.get("ModalButton", []):
    o = objs[pid]
    buf = data[o.byte_start:o.byte_start + o.byte_size]
    off = 0
    _, go_pid, off = read_pptr(buf, off)
    print(f"  MB {pid}: ModalButton no GO {go_pid} '{go_names.get(go_pid, '?')}'")
print("  (se vazio: nenhum ModalButton instanciado na cena)")

# A61: VideoCaptureCtrl MB — strings legiveis (caminhos, nao segredos)
print("\n=== A61 — VideoCaptureCtrl MB ===")
for pid in mb_of.get("VideoCaptureCtrl", []):
    o = objs[pid]
    buf = data[o.byte_start:o.byte_start + o.byte_size]
    off = 0
    _, go_pid, off = read_pptr(buf, off)
    print(f"  MB {pid} no GO {go_pid} '{go_names.get(go_pid, '?')}' size={o.byte_size}")
    print(f"  strings: {ascii_strings(buf)[:25]}")
