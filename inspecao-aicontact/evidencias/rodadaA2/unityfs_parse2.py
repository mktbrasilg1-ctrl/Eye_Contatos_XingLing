import struct, lz4.block, lzma

path = "/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/StreamingAssets/mediapipe"
data = open(path,'rb').read()
print("file size:", len(data))
# Header (empirically verified, fields big-endian):
# 0-6 "UnityFS", 7-10 zeros, 11=0x08, 12-17 "5.x.x\0", 18-28 "2022.3.6f1\0",
# 29-36 fileSize BE u64, 37-40 compSize BE u32, 41-44 uncompSize BE u32, 45-48 flags BE u32
fsize = struct.unpack('>Q', data[29:37])[0]
comp_sz = struct.unpack('>I', data[37:41])[0]
uncomp_sz = struct.unpack('>I', data[41:45])[0]
flags = struct.unpack('>I', data[45:49])[0]
print(f"fileSize={fsize} blocksInfoCompressed={comp_sz} blocksInfoUncompressed={uncomp_sz} flags=0x{flags:x}")
print(f"compression type={flags & 0x3f} (3=LZ4HC), BlocksInfoAtTheEnd={bool(flags & 0x40)}, UseBlockCompression={bool(flags & 0x200)}")
# blocks info is at the END of the file
raw = data[len(data)-comp_sz:]
ct = flags & 0x3f
if ct in (2,3):
    info = lz4.block.decompress(raw, uncompressed_size=uncomp_sz)
elif ct == 1:
    info = lzma.decompress(raw)
else:
    info = raw
print("blocks info decompressed len:", len(info))
p = 0
guid = info[:16]; p += 16
nblocks = struct.unpack('<I', info[p:p+4])[0]; p += 4
print("guid:", guid.hex(), "numBlocks:", nblocks)
blocks = []
for i in range(nblocks):
    u, c, f = struct.unpack('<IIH', info[p:p+10]); p += 10
    blocks.append((u, c, f))
    print(f"block {i}: uncompressed={u} compressed={c} flags=0x{f:x}")
nfiles = struct.unpack('<I', info[p:p+4])[0]; p += 4
print("numFiles:", nfiles)
files = []
for i in range(nfiles):
    o, s, f = struct.unpack('<QQI', info[p:p+20]); p += 20
    end = info.index(b'\x00', p)
    name = info[p:end].decode(); p = end + 1
    files.append((o, s, f, name))
    print(f"file {i}: offset={o} size={s} flags=0x{f:x} name={name}")
# block data starts after header, aligned to 16 bytes (header ends at 49 -> 64)
data_start = 64
print("block data starts at:", data_start, "first bytes:", data[data_start:data_start+8].hex())
pos = data_start
decomp = bytearray()
for (u, c, f) in blocks:
    chunk = data[pos:pos+c]; pos += c
    bf = f & 0x3f
    if bf in (2,3):
        decomp += lz4.block.decompress(chunk, uncompressed_size=u)
    elif bf == 1:
        decomp += lzma.decompress(chunk)
    else:
        decomp += chunk
print("total decompressed:", len(decomp), "blocks info at file offset:", len(data)-comp_sz, "block data end:", pos)
for (o, s, fl, name) in files:
    chunk = bytes(decomp[o:o+s])
    print(f"{name}: size={s} TFL3={chunk[:4]==b'TFL3'} first8={chunk[:8]}")
    open(f"/tmp/unityfs_{name.split('/')[-1]}", 'wb').write(chunk)
