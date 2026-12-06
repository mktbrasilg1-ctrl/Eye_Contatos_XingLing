import UnityPy
env = UnityPy.load("/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0")
for obj in env.objects:
    if obj.type.name == "GameObject":
        try:
            d = obj.read_typetree()
            n = d.get("m_Name", "")
            if "screen" in n.lower() or "main" in n.lower() or "splash" in n.lower() or "trial" in n.lower() or "terms" in n.lower() or "solution" in n.lower() or "manager" in n.lower() or "canvas" in n.lower():
                print(obj.path_id, repr(n), "active=", d.get("m_IsActive"))
        except Exception:
            pass
