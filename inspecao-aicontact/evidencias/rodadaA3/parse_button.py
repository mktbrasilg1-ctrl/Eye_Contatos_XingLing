#!/usr/bin/env python3
"""Rodada A3 — A58: parsear o onClick do Button MB 2466 (GO 583
'Graph Config Button') e confirmar o alvo da chamada persistente."""
import struct

LEVEL0 = "/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/level0"
import UnityPy

env = UnityPy.load(LEVEL0)
f = list(env.files.values())[0]
o = f.objects[2466]
data = open(LEVEL0, "rb").read()
buf = data[o.byte_start:o.byte_start + o.byte_size]
off = 0


def align4(o):
    return o + ((-o) % 4)


def pptr(b, o):
    fid, pid = struct.unpack_from("<iq", b, o)
    return (fid, pid), o + 12


def s(b, o):
    (n,) = struct.unpack_from("<i", b, o)
    o += 4
    txt = b[o:o + n].decode("utf-8", "replace")
    o += n
    return txt, align4(o)


# header
_, off = pptr(buf, off)          # m_GameObject
off += 4                          # m_Enabled
_, off = pptr(buf, off)           # m_Script
name, off = s(buf, off)           # m_Name
print("MB 2466 m_Name:", repr(name))
# Selectable.m_Navigation
(nmode,) = struct.unpack_from("<i", buf, off); off += 4
for _ in range(4):
    _, off = pptr(buf, off)
# m_Transition
off += 4
# m_Colors: 5 cores + 2 floats
off += 5 * 16 + 8
# m_SpriteState: 4 PPtrs
for _ in range(4):
    _, off = pptr(buf, off)
# m_AnimationTriggers: 5 strings
trigs = []
for _ in range(5):
    t, off = s(buf, off)
    trigs.append(t)
print("triggers:", trigs)
# m_Interactable (bool) + pad
off = align4(off + 1)
# m_TargetGraphic
tgt, off = pptr(buf, off)
print("m_TargetGraphic:", tgt)
# m_OnClick -> m_PersistentCalls -> m_Calls
(ncalls,) = struct.unpack_from("<i", buf, off); off += 4
print("onClick persistent calls:", ncalls)
for i in range(ncalls):
    target, off = pptr(buf, off)
    tname, off = s(buf, off)
    mname, off = s(buf, off)
    (mode,) = struct.unpack_from("<i", buf, off); off += 4
    # ArgumentCache
    _, off = pptr(buf, off)              # m_ObjectArgument
    _, off = s(buf, off)                 # m_ObjectArgumentAssemblyTypeName
    off += 4 + 4                          # m_IntArgument, m_FloatArgument
    _, off = s(buf, off)                 # m_StringArgument
    off = align4(off + 1)                # m_BoolArgument
    (state,) = struct.unpack_from("<i", buf, off); off += 4
    print(f"  call {i}: target={target} type={tname} method={mname} mode={mode} state={state}")
print("bytes consumidos:", off, "de", len(buf))
