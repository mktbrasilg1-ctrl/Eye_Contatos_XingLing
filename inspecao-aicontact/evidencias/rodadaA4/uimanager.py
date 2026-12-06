# A4: acha o MB do UIManager no level0 e lê o array UIScreens (tela -> GO).
import UnityPy
env = UnityPy.load("/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0")
# globalgamemanagers tem o MonoScript -> nome da classe; aqui usamos o map da A3: scripts
# Em vez disso: varre os MBs e tenta ler o typetree; o UIManager tem campo UIScreens (array) e UIScreensReferences (dict)
for obj in env.objects:
    if obj.type.name != "MonoBehaviour":
        continue
    try:
        d = obj.read_typetree()
    except Exception:
        continue
    if isinstance(d, dict) and "UIScreens" in d:
        print("UIManager MB:", obj.path_id, "GO:", d.get("m_GameObject", {}).get("m_PathID"))
        for e in d["UIScreens"]:
            print("  tela", e.get("screenName"), "-> GO", e.get("screen", {}).get("m_PathID"))
# estados dos GOs das telas
gos = {}
for obj in env.objects:
    if obj.type.name == "GameObject":
        try:
            d = obj.read_typetree()
            gos[obj.path_id] = (d.get("m_Name"), d.get("m_IsActive"))
        except Exception:
            pass
for pid in [508, 557]:
    print(pid, gos.get(pid))
