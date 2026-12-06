#!/usr/bin/env python3
"""Rodada A3 — leitura do level0 (Unity 2022.3.62f1, AICONTACT).

Objetivos:
 1. GO 583 'Graph Config Button': componentes e onClick (se houver).
 2. Achar os MonoBehaviour de PayPalSubscriptionScreenHandler,
    InAppPurchaseScreenHandler, ScreenRecordingManager,
    BuyingSubscription e VideoCaptureCtrl (RockVR).
 3. A57: confirmar que clientId/clientSecretKey existem serializados
    na cena — SOMENTE booleano presente/nao-vazio. NUNCA imprimir o
    conteudo das strings (sao segredos). O script nao imprime nenhum
    byte delas.
 4. Contexto das strings "third-party" (A35) e "Recordings"/"Videos"
    (A61) no level0 — texto de UI e caminho de pasta, seguro.
"""
import struct
import UnityPy

LEVEL0 = "/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0"

env = UnityPy.load(LEVEL0)
f = list(env.files.values())[0]
objs = f.objects

# --- 1. MonoScripts: pathID -> class name ---
scripts = {}
for pid, o in objs.items():
    if o.type.name == "MonoScript":
        try:
            t = o.read_typetree()
            scripts[pid] = t.get("m_ClassName", "?")
        except Exception as e:
            scripts[pid] = f"?erro {e}"

WANT = ["PayPalSubscriptionScreenHandler", "InAppPurchaseScreenHandler",
        "ScreenRecordingManager", "BuyingSubscription", "VideoCaptureCtrl",
        "VideoCaptureCtrlBase", "AICONTACTManager", "UIManager"]
print("=== MonoScripts de interesse ===")
for pid, name in scripts.items():
    if name in WANT:
        print(f"  script pathID {pid}: {name}")

# --- 2. GameObjects: nome + componentes ---
print("\n=== GameObjects (nome -> componentes) ===")
go_names = {}
for pid, o in objs.items():
    if o.type.name == "GameObject":
        try:
            t = o.read_typetree()
            name = t.get("m_Name", "?")
            comps = [c["component"]["m_PathID"] for c in t.get("m_Component", [])]
            go_names[pid] = name
            if name in ("Graph Config Button",) or pid == 583:
                print(f"  GO {pid} '{name}': comps {comps}")
        except Exception as e:
            print(f"  GO {pid}: erro {e}")

# --- 3. Componentes do GO 583 ---
print("\n=== GO 583 componentes (tipo + typetree resumido) ===")
for pid, o in objs.items():
    if o.type.name == "MonoBehaviour":
        pass
# encontra o GO 583 e lista os tipos dos componentes
go583 = objs.get(583)
if go583 is not None:
    t = go583.read_typetree()
    for c in t.get("m_Component", []):
        cpid = c["component"]["m_PathID"]
        co = objs.get(cpid)
        ctype = co.type.name if co else "?"
        extra = ""
        if co is not None and ctype != "MonoBehaviour":
            try:
                ct = co.read_typetree()
                if ctype == "Button":
                    oc = ct.get("m_OnClick", {})
                    calls = oc.get("m_PersistentCalls", {}).get("m_Calls", [])
                    extra = f" onClick calls={len(calls)}"
                    for call in calls:
                        m = call.get("m_MethodName", "?")
                        tgt = call.get("m_Target", {})
                        extra += f" [{m} -> pathID {tgt.get('m_PathID')}]"
                elif ctype in ("RectTransform", "Transform"):
                    pass
                else:
                    keys = list(ct.keys())[:12]
                    extra = f" keys={keys}"
            except Exception as e:
                extra = f" erro {e}"
        print(f"  comp {cpid}: {ctype}{extra}")
else:
    print("  GO 583 nao encontrado")

# --- 4. MBs das classes de interesse ---
print("\n=== MonoBehaviour por classe ===")
mb_by_class = {}
for pid, o in objs.items():
    if o.type.name != "MonoBehaviour":
        continue
    raw = open(LEVEL0, "rb").read()  # lido fora do loop na pratica; ok p/ este tamanho
    break
data = open(LEVEL0, "rb").read()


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


for pid, o in objs.items():
    if o.type.name != "MonoBehaviour":
        continue
    start, size = o.byte_start, o.byte_size
    buf = data[start:start + size]
    off = 0
    # header: m_GameObject PPtr, m_Enabled (bool+pad=4), m_Script PPtr, m_Name string
    _, _, off = read_pptr(buf, off)
    off += 4  # m_Enabled
    _, script_pid, off = read_pptr(buf, off)
    name_bytes, off = read_string(buf, off)
    cls = scripts.get(script_pid, "?")
    if cls in WANT:
        mb_by_class[cls] = (pid, start, size, off)
        print(f"  MB {pid}: classe {cls} (size {size} B, header termina em {off})")

# --- 5. A57: clientId / clientSecretKey (SOMENTE booleano) ---
print("\n=== A57 — credenciais PayPal na cena (sem valores) ===")
if "PayPalSubscriptionScreenHandler" in mb_by_class:
    pid, start, size, off = mb_by_class["PayPalSubscriptionScreenHandler"]
    buf = data[start:start + size]
    # ordem dos campos serializados (IL): clientId, clientSecretKey (strings)
    present = []
    for label in ("clientId", "clientSecretKey"):
        s, off = read_string(buf, off)
        # NUNCA imprimir s. So registrar se nao-vazio.
        present.append((label, len(s) > 0))
    for label, ok in present:
        print(f"  {label}: presente e nao-vazio na cena = {ok}")
    print("  (valores NAO lidos, NAO registrados, NAO impressos)")
else:
    print("  MB do PayPalSubscriptionScreenHandler NAO encontrado na cena")

# --- 6. Strings de contexto no level0 (texto de UI / caminho) ---
print("\n=== Contexto 'third-party' no level0 ===")
idx = 0
while True:
    idx = data.lower().find(b"third-party", idx)
    if idx < 0:
        break
    ctx = data[max(0, idx - 160):idx + 200]
    print("  ...", ctx.decode("utf-8", "replace").replace("\n", " "), "...")
    idx += 1
print("\n=== Contexto 'Recordings' no level0 ===")
idx = 0
n = 0
while True:
    idx = data.find(b"Recordings", idx)
    if idx < 0 or n >= 5:
        break
    ctx = data[max(0, idx - 120):idx + 120]
    print("  ...", ctx.decode("utf-8", "replace").replace("\n", " "), "...")
    idx += 1
    n += 1
if n == 0:
    print("  (nenhuma ocorrencia de 'Recordings' no level0)")
print("\n=== Contexto 'Videos' no level0 ===")
idx = 0
n = 0
while True:
    idx = data.find(b"Videos", idx)
    if idx < 0 or n >= 5:
        break
    ctx = data[max(0, idx - 120):idx + 120]
    print("  ...", ctx.decode("utf-8", "replace").replace("\n", " "), "...")
    idx += 1
    n += 1
if n == 0:
    print("  (nenhuma ocorrencia de 'Videos' no level0)")
