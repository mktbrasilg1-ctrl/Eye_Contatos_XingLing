# A5 (A70): ordem na HIERARQUIA (Transform: pai/filhos) + componentes
# dos GOs 297 e 427 + ordem dos MBs no arquivo.
# (Versão corrigida: o typetree do UnityPy devolve os PPtrs como
# {'component': {'m_FileID':..,'m_PathID':..}} e os filhos como
# {'m_FileID':..,'m_PathID':..} diretos; Transforms sem typetree
# legível são ignorados com aviso.)
import UnityPy

LEVEL0 = "/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0"
env = UnityPy.load(LEVEL0)

go_name = {}
go_comp = {}
transforms = {}
for obj in env.objects:
    if obj.type.name == "GameObject":
        try:
            d = obj.read_typetree()
            go_name[obj.path_id] = (d.get("m_Name"), d.get("m_IsActive"))
            go_comp[obj.path_id] = [
                (c.get("component", {}).get("m_FileID"), c.get("component", {}).get("m_PathID"))
                for c in d.get("m_Component", [])
            ]
        except Exception:
            pass
    elif obj.type.name in ("Transform", "RectTransform"):
        try:
            d = obj.read_typetree()
            transforms[obj.path_id] = (
                d.get("m_GameObject", {}).get("m_PathID"),
                d.get("m_Father", {}).get("m_PathID"),
                [c.get("m_PathID") for c in d.get("m_Children", [])],
            )
        except Exception:
            pass

t2go = {tid: g for tid, (g, f, c) in transforms.items()}
go2t = {g: tid for tid, (g, f, c) in transforms.items()}

def parent_go(pid):
    tid = go2t.get(pid)
    if tid is None:
        return None
    f = transforms[tid][1]
    return t2go.get(f) if f else None

def path(pid):
    names, cur, seen = [], pid, set()
    while cur and cur not in seen:
        seen.add(cur)
        names.append(f"{go_name.get(cur, ('?',))[0]} [{cur}]")
        cur = parent_go(cur)
    return " / ".join(reversed(names))

print("== Caminho na hierarquia ==")
for pid in [297, 427, 174, 592, 372, 327, 594, 601]:
    print(f"  GO {pid}: {path(pid)}")

print()
print("== Componentes dos GOs 297 e 427 ==")
for pid in [297, 427]:
    print(f"  GO {pid} {go_name[pid][0]!r}:")
    for fid, cpid in go_comp.get(pid, []):
        t = next((o.type.name for o in env.objects if o.path_id == cpid), None)
        print(f"    componente pathID {cpid} (file {fid}) tipo={t}")

print()
print("== Ordem dos MBs no arquivo (byte_start) ==")
ordered = sorted(env.objects, key=lambda o: o.byte_start)
for obj in ordered:
    if obj.type.name == "MonoBehaviour":
        go = next((g for g, comps in go_comp.items()
                   if any(c == obj.path_id for _, c in comps)), None)
        if go in (297, 427):
            print(f"  MB {obj.path_id} byte_start={obj.byte_start} GO={go} ({go_name[go][0]})")

print()
print("== Ordem na hierarquia (depth-first, ordem dos filhos) ==")
roots = [tid for tid, (g, f, c) in transforms.items() if not f]
roots.sort(key=lambda tid: next(o.byte_start for o in env.objects if o.path_id == tid))
order = []
def visit(tid):
    g = t2go.get(tid)
    if g is not None:
        order.append(g)
    for child in transforms[tid][2]:
        if child in transforms:
            visit(child)
for tid in roots:
    visit(tid)
pos = {pid: i + 1 for i, pid in enumerate(order)}
print("total de GOs na hierarquia:", len(order))
for pid in [297, 427, 174, 592, 372, 327, 594, 601, 31, 84, 162, 278]:
    print(f"  GO {pid} {go_name[pid][0]!r}: posição #{pos.get(pid, '?')} na hierarquia")
