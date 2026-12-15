from vectors import records,d
import sys,struct,collections
from pathlib import Path

def pack(row):
    op,*args=row
    return bytes([op])+b''.join(struct.pack('<I',len(s))+s for s in args)

def emit(f,i,raw):
    s=''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in raw)
    print(f'\n@export_abi\nfn test_jv_batch_{i}() -> bool:\n\treturn jv_batch(b"{s}")',file=f)

def generate():
    selected=collections.Counter()
    counts=collections.Counter()
    case=''
    raw=b''
    i=0
    with (d/'batches.lsrk').open('w') as f:
        for row in records():
            op,a,b,w=row
            if op==0:
                case=a.decode()
                continue
            if op not in (1,2,3): continue
            counts[op]+=1
            data=pack(row)
            key=(case,op)
            if len(data)>16000 or selected[key]>=int(sys.argv[1]):continue
            if len(raw)+len(data)>16000:
                emit(f,i,raw)
                i+=1
                raw=b''
            raw+=data
            selected[key]+=1
        if raw:emit(f,i,raw)
    print('available',counts,'Pilot',sum(selected.values()),'batches',i+1)
if __name__=='__main__':generate()
