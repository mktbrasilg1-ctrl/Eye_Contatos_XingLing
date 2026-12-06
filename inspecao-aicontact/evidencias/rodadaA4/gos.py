import UnityPy
env = UnityPy.load("/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0")
gos = {}
transforms = {}
for obj in env.objects:
    if obj.type.name == "GameObject":
        try:
            d = obj.read_typetree()
            gos[obj.path_id] = (d.get("m_Name"), d.get("m_IsActive"))
        except Exception:
            pass
    elif obj.type.name == "Transform":
        try:
            d = obj.read_typetree()
            transforms[obj.path_id] = (d.get("m_GameObject", {}).get("m_PathID"), d.get("m_Father", {}).get("m_PathID"))
        except Exception:
            pass
t2go = {tid: g for tid, (g, f) in transforms.items()}
def parent_go(pid):
    for tid, (g, f) in transforms.items():
        if g == pid:
            return t2go.get(f) if f else None
    return None
print("TOP-LEVEL GOs (sem pai):")
for pid, (name, active) in sorted(gos.items()):
    if parent_go(pid) is None:
        print(f"  {pid}: {name!r} active={active}")
