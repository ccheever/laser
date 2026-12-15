"""Frame the generated Rust vectors as read-only K bytes."""
from pathlib import Path
import struct,sys
data=Path("cases.bin").read_bytes()
pos=0
case=0
batch=bytearray()
chunk=0
paths=[]
def emit(f):
    global chunk
    f.write('const CS_BATCH_'+str(chunk)+': Slice[u8]=b"'+''.join('\\x%02x'%i for i in batch)+'"\n')
    f.write(f'pub fn test_cs_vector_{chunk}() -> bool:\n  return cs_replay(CS_BATCH_{chunk})\n')
    chunk+=1
    batch.clear()
count=0
with Path('replay_data.lsrk').open('w') as f:
    while pos<len(data):
        size,line,col,sid,n,t,e,b=struct.unpack_from('<8I',data,pos)
        width=32+size+n*20+t*40+e*28+b
        if size<=1024 and n<=1024 and (case<24 or 4163<=case<4190 or case%257==0):
            if len(batch)+width>24000 and batch: emit(f)
            batch.extend(struct.pack('<I',width))
            batch.extend(data[pos:pos+width])
            count+=1
        pos+=width
        case+=1
    if batch: emit(f)
print(count,"three-arm vectors in",chunk,"batches")
