import UnityPy, struct
env = UnityPy.load("/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0")
f = list(env.files.values())[0]
data = open("/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0","rb").read()
# MB header: m_GameObject PPtr (12B) + m_Enabled(4B) + m_Script PPtr (12B) + m_Name string
for pid, o in f.objects.items():
    if o.type.name != "MonoBehaviour": continue
    buf = data[o.byte_start:o.byte_start+o.byte_size]
    if len(buf) < 28: continue
    fid, goid = struct.unpack_from("<iq", buf, 0)
    if goid == 278:
        sfid, spid = struct.unpack_from("<iq", buf, 16)
        print("MB", pid, "GO 278, script pathID:", spid, "size:", o.byte_size)
