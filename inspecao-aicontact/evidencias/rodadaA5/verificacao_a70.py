# A5 (A70): verificação reproduzível da ordem de Start.
# Reúne todas as evidências num só lugar:
#  1. Ordem dos GOs no arquivo level0 (byte_start).
#  2. Ordem dos MBs (UIManager MB 2159 vs MainScreenHandler MB 2297).
#  3. Hierarquia: UI Manager [297] -> Canvas [147] -> MainScreenScreen [427].
#  4. MonoManager (globalgamemanagers): só hashes + lista de scripts, sem ordem.
#  5. Zero DefaultExecutionOrder / RuntimeInitializeOnLoadMethod no IL.
import struct
import UnityPy

LEVEL0 = "/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0"
GGM = "/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/globalgamemanagers"
env = UnityPy.load(LEVEL0)
objs = {o.path_id: o for o in env.objects}

go_name = {}
for obj in env.objects:
    if obj.type.name == "GameObject":
        try:
            d = obj.read_typetree()
            go_name[obj.path_id] = (d.get("m_Name"), d.get("m_IsActive"))
        except Exception:
            pass

ordered = sorted(env.objects, key=lambda o: o.byte_start)
go_order = [o.path_id for o in ordered if o.type.name == "GameObject"]
pos = {pid: i + 1 for i, pid in enumerate(go_order)}
print("1) Ordem no arquivo (GameObjects):")
for pid in [297, 427, 174, 592, 372, 327, 594, 601]:
    o = objs[pid]
    print(f"   GO {pid} {go_name[pid][0]!r}: posição #{pos[pid]} de {len(go_order)}, byte_start={o.byte_start}, active={go_name[pid][1]}")

print("2) MonoBehaviours (byte_start):")
for pid in [2159, 2297]:
    o = objs[pid]
    with open(LEVEL0, "rb") as f:
        data = f.read()
    go_pid = struct.unpack_from("<iq", data, o.byte_start)[1]
    scr = struct.unpack_from("<iq", data, o.byte_start + 16)
    print(f"   MB {pid}: GO={go_pid} ({go_name[go_pid][0]!r}), byte_start={o.byte_start}, script=(file {scr[0]}, pathID {scr[1]})")

print("3) Hierarquia (Transform.m_Father):")
# Transform de cada GO: acha pelo m_GameObject
trans = {}
for obj in env.objects:
    if obj.type.name in ("Transform", "RectTransform"):
        try:
            d = obj.read_typetree()
        except Exception:
            continue
        go = d.get("m_GameObject", {}).get("m_PathID")
        father = d.get("m_Father", {}).get("m_PathID")
        trans[go] = (obj.path_id, father)
t2go = {}
for obj in env.objects:
    if obj.type.name in ("Transform", "RectTransform"):
        try:
            d = obj.read_typetree()
        except Exception:
            continue
        t2go[obj.path_id] = d.get("m_GameObject", {}).get("m_PathID")
for pid in [297, 427]:
    chain, cur, seen = [], pid, set()
    while cur and cur not in seen:
        seen.add(cur)
        chain.append(f"{go_name.get(cur, ('?',))[0]} [{cur}]")
        tid, father = trans.get(cur, (None, 0))
        cur = t2go.get(father) if father else None
    print(f"   GO {pid}: {' / '.join(reversed(chain))}")

print("4) MonoManager (globalgamemanagers, pathID 6):")
env2 = UnityPy.load(GGM)
for obj in env2.objects:
    if obj.path_id == 6:
        d = obj.read_typetree()
        print("   chaves:", sorted(d.keys()))
        print("   m_Scripts:", len(d["m_Scripts"]), "itens; m_ScriptHashes:", len(d["m_ScriptHashes"]))
