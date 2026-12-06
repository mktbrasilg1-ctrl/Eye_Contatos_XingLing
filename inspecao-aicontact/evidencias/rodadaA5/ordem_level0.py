# A5 (A70): ordem dos objetos no level0 — byte offset de cada objeto.
# O Unity carrega os objetos na ordem do arquivo e chama Awake/Start
# nessa mesma ordem (para objetos ativos na carga, sem Script
# Execution Order). Se o GO 297 (UI Manager) vem antes do GO 427
# (MainScreenScreen), o UIManager.Start roda primeiro e desativa a
# tela principal antes do MainScreenHandler.Start — cenário (a) da A4.
import UnityPy

LEVEL0 = "/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0"
env = UnityPy.load(LEVEL0)

# nome de cada GameObject
go_name = {}
for obj in env.objects:
    if obj.type.name == "GameObject":
        try:
            d = obj.read_typetree()
            go_name[obj.path_id] = (d.get("m_Name"), d.get("m_IsActive"))
        except Exception:
            go_name[obj.path_id] = ("?", None)

# MonoBehaviour -> GO
mb_go = {}
for obj in env.objects:
    if obj.type.name == "MonoBehaviour":
        try:
            d = obj.read_typetree()
            mb_go[obj.path_id] = d.get("m_GameObject", {}).get("m_PathID")
        except Exception:
            pass

# ordem por byte_start (ordem do arquivo)
ordered = sorted(env.objects, key=lambda o: o.byte_start)

ALVOS = {297, 427, 174, 592, 372, 162, 84, 327, 594, 601, 31, 278, 157, 457, 508, 557}
print("== GameObjects em ordem de arquivo (byte_start) ==")
idx = 0
go_positions = {}
for obj in ordered:
    if obj.type.name == "GameObject":
        idx += 1
        name, active = go_name.get(obj.path_id, ("?", None))
        if obj.path_id in ALVOS:
            go_positions[obj.path_id] = idx
            print(f"  #{idx:3d} GO {obj.path_id:5d} byte_start={obj.byte_start:9d} size={obj.byte_size:6d} active={active} {name!r}")

print()
print("== Posições na ordem de carga (só GameObjects) ==")
for pid in sorted(go_positions, key=lambda p: go_positions[p]):
    print(f"  GO {pid}: posição #{go_positions[pid]} — {go_name[pid][0]!r}")

print()
print("== MonoBehaviours dos GOs 297 e 427 (ordem de arquivo) ==")
for obj in ordered:
    if obj.type.name == "MonoBehaviour" and mb_go.get(obj.path_id) in (297, 427):
        print(f"  MB {obj.path_id} byte_start={obj.byte_start} GO={mb_go[obj.path_id]} ({go_name[mb_go[obj.path_id]][0]})")

print()
print("== Script (m_Script) dos MBs de 297 e 427 ==")
# lê o PPtr m_Script de cada MB (offset: m_GameObject 12B + m_Enabled 4B + m_Script 12B)
import struct
with open(LEVEL0, "rb") as f:
    data = f.read()
for obj in ordered:
    if obj.type.name == "MonoBehaviour" and mb_go.get(obj.path_id) in (297, 427):
        start = obj.byte_start
        # cabeçalho: m_GameObject (12B) + m_Enabled (4B, alinhado) + m_Script (12B)
        go_fid, go_pid = struct.unpack_from("<iq", data, start)
        enabled = struct.unpack_from("<i", data, start + 12)[0]
        scr_fid, scr_pid = struct.unpack_from("<iq", data, start + 16)
        print(f"  MB {obj.path_id}: GO={go_pid} enabled={enabled} script=(file {scr_fid}, pathID {scr_pid})")

print()
print("== Primeiros 40 GameObjects em ordem de arquivo ==")
n = 0
for obj in ordered:
    if obj.type.name == "GameObject":
        n += 1
        if n <= 40:
            name, active = go_name.get(obj.path_id, ("?", None))
            print(f"  #{n:3d} GO {obj.path_id:5d} byte_start={obj.byte_start:9d} active={active} {name!r}")
        else:
            break
print("total de GameObjects:", n if n < 40 else sum(1 for o in ordered if o.type.name == "GameObject"))
