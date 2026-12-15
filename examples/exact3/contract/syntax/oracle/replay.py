"""Frame the generated Rust vectors as read-only K bytes."""
from pathlib import Path
import struct

# Prefer a short input for every named test producer. Include handpicked
# boundary cases and a deterministic sample of the rest of the corpus.
shortest = {}
with open("harvest.bin","rb") as f:
    while header := f.read(20):
        tn, size, line, col, sid = struct.unpack("<5I",header)
        name = f.read(tn)
        row = (size, f.read(size), line, col, sid)
        shortest[name] = min(row, shortest.get(name, row))
wanted = set(shortest.values())
data = Path("cases.bin").read_bytes()
pos = case = chunk = count = 0
batch = bytearray()

def emit(f):
    global chunk
    f.write('const CS_BATCH_'+str(chunk)+': Slice[u8]=b"'+''.join('\\x%02x'%i for i in batch)+'"\n')
    f.write(f'pub fn test_cs_vector_{chunk}() -> bool:\n  return cs_replay(CS_BATCH_{chunk})\n')
    chunk += 1
    batch.clear()

with Path('replay_data.lsrk').open('w') as f:
    while pos < len(data):
        size,line,col,sid,n,t,e,b = struct.unpack_from('<8I',data,pos)
        width = 32+size+n*20+t*40+e*28+b
        row = (size,data[pos+32:pos+32+size],line,col,sid)
        if size<=1024 and n<=344 and (row in wanted or case<24 or 4163<=case<4190 or case%257==0):
            if len(batch)+width>24000 and batch:
                emit(f)
            batch.extend(struct.pack('<I',width))
            batch.extend(data[pos:pos+width])
            wanted.discard(row)
            count += 1
        pos += width
        case += 1
    if batch:
        emit(f)
assert pos==len(data)
names = [name.decode() for name,row in shortest.items() if row not in wanted]
print(count,"three-arm vectors in",chunk,"batches covering",len(names),"producer names")

data = Path('types.bin').read_bytes()
pos = case = chunk = 0
with Path('type_data.lsrk').open('w') as f:
    while pos < len(data):
        root,r,c,q,e,b,n = struct.unpack_from('<7I',data,pos)
        width = 28+4*(r+c+q+e)+b+n
        batch.extend(struct.pack('<I',width))
        batch.extend(data[pos:pos+width])
        pos += width
        case += 1
        if case%10==0 or pos==len(data):
            f.write('const CS_TYPES_'+str(chunk)+': Slice[u8]=b"'+''.join('\\x%02x'%i for i in batch)+'"\n')
            f.write(f'pub fn test_cs_display_{chunk}() -> bool:\n  return cs_type_batch(CS_TYPES_{chunk})\n')
            chunk += 1
            batch.clear()
assert pos==len(data)
print(case,"three-arm type vectors in",chunk,"batches")
