# A4: hierarquia de GameObjects do level0 — quem é pai de quem, e o que nasce ativo.
import UnityPy
env = UnityPy.load("/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0")
gos = {}   # pathID -> (name, is_active)
transforms = {}  # pathID -> (go_pathID, father_pathID)
for obj in env.objects:
    if obj.type.name == "GameObject":
        try:
            d = obj.read_typetree()
        except Exception as e:
            print("GO", obj.path_id, "ERRO", e); continue
        gos[obj.path_id] = (d.get("m_Name"), d.get("m_IsActive"))
    elif obj.type.name == "Transform":
        try:
            d = obj.read_typetree()
        except Exception:
            continue
        go = d.get("m_GameObject", {})
        father = d.get("m_Father", {})
        transforms[obj.path_id] = (go.get("m_PathID"), father.get("m_PathID"))

def go_name(pid):
    return gos.get(pid, ("?",))[0]

# mapa transform -> go
t2go = {tid: g for tid, (g, f) in transforms.items()}
def parent_go(pid):
    # acha o Transform deste GO e volta o pai
    for tid, (g, f) in transforms.items():
        if g == pid:
            if f == 0: return None
            return t2go.get(f)
    return None

def path(pid):
    names = []
    cur = pid
    seen = set()
    while cur and cur not in seen:
        seen.add(cur)
        names.append(f"{go_name(cur)} [{cur}]")
        cur = parent_go(cur)
    return " / ".join(reversed(names))

for pid in [592, 174, 84, 278, 508, 557, 572, 575, 579, 587, 589, 590]:
    if pid in gos:
        print(pid, gos[pid], "->", path(pid))
print("--- telas: UIManager MB ---")
# acha o MB do UIManager pelo script id? lista MBs com nome vazio e GO
for obj in env.objects:
    if obj.type.name == "MonoBehaviour":
        try:
            d = obj.read_typetree()
        except Exception:
            continue
        # printa só os que interessam pelo GO
        go = d.get("m_GameObject", {}).get("m_PathID")
        if go in (592, 174):
            print("MB", obj.path_id, "GO", go, go_name(go), "enabled:", d.get("m_Enabled"), "name:", d.get("m_Name"))
