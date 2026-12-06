import struct, sys, lz4.block, lzma

path = "/home/hatch/workspace/icontact/extraido/AI Contact/AICONTACT_Data/StreamingAssets/mediapipe"
data = open(path,'rb').read()
print("file size:", len(data))
assert data[:7] == b'UnityFS', data[:7]
ver = struct.unpack('<I', data[7:11])[0]
fsize, comp_sz, uncomp_sz, flags = struct.unpack('<QIII', data[11:31])
print(f"version={ver} fileSize={fsize} blocksInfoCompressed={comp_sz} blocksInfoUncompressed={uncomp_sz} flags=0x{flags:x}")
comp_type = flags & 0x3f
print("compression type code:", comp_type, "(0=None 1=LZMA 2=LZ4 3=LZ4HC)")
off = 31
blocks_info_raw = data[off:off+comp_sz]
if comp_type == 3 or comp_type == 2:
    # LZ4 block: needs uncompressed size
    blocks_info = lz4.block.decompress(blocks_info_raw, uncompressed_size=uncomp_sz)
elif comp_type == 1:
    blocks_info = lzma.decompress(blocks_info_raw)
else:
    blocks_info = blocks_info_raw
print("blocks info len:", len(blocks_info))
# parse: guid(16) + numBlocks(u32) + per block: uncompSize(u32), compSize(u32), flags(u16)
p = 0
guid = blocks_info[:16]; p += 16
nblocks = struct.unpack('<I', blocks_info[p:p+4])[0]; p += 4
print("guid:", guid.hex(), "numBlocks:", nblocks)
blocks = []
for i in range(nblocks):
    u, c, f = struct.unpack('<IIH', blocks_info[p:p+10]); p += 10
    blocks.append((u, c, f))
    print(f"block {i}: uncompressed={u} compressed={c} flags=0x{f:x}")
# directory info: numFiles(u32) + per file: offset(u64), size(u64), flags(u32), name(null-term)
nfiles = struct.unpack('<I', blocks_info[p:p+4])[0]; p += 4
print("numFiles:", nfiles)
files = []
for i in range(nfiles):
    o, s, f = struct.unpack('<QQI', blocks_info[p:p+20]); p += 20
    end = blocks_info.index(b'\x00', p)
    name = blocks_info[p:end].decode(); p = end + 1
    files.append((o, s, f, name))
    print(f"file {i}: offset={o} size={s} flags=0x{f:x} name={name}")
# decompress blocks data
data_off = off + comp_sz
# blocks info may need padding to 16-byte alignment for block data start? UnityFS: if flags has 0x40? print alignment
print("block data starts at file offset:", data_off)
pos = data_off
decomp = bytearray()
for (u, c, f) in blocks:
    chunk = data[pos:pos+c]; pos += c
    bf = f & 0x3f
    if bf == 3 or bf == 2:
        decomp += lz4.block.decompress(chunk, uncompressed_size=u)
    elif bf == 1:
        decomp += lzma.decompress(chunk)
    else:
        decomp += chunk
print("total decompressed:", len(decomp))
# verify each file's content start: TFLite magic 'TFL3'
for (o, s, fl, name) in files:
    chunk = bytes(decomp[o:o+s])
    print(name, "size=", s, "first bytes:", chunk[:8], "TFL3?" , chunk[:4]==b'TFL3')
    open(f"/tmp/unityfs_{name.split('/')[-1]}", 'wb').write(chunk)
