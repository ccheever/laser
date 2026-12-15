"""Small test-only trie window so that Pilot can replay real ASCII and Latin weights."""
import struct,sys
from pathlib import Path
def leb(n):
    if n<128:return bytes([n])
    return bytes([128|(n&127)])+leb(n>>7)
def field(b):
    return leb(len(b))+b
def read(t):
    x=0
    for i in range(10):
        c=next(t)
        x|=(c&127)<<(7*i)
        if c<128:return x
    raise ValueError()
def get(t):
    return bytes(next(t) for _ in range(read(t)))
t=iter(Path(sys.argv[1]).read_bytes()[8:])
payloads=[get(t) for _ in range(read(t))]
data={}
for _ in range(read(t)):
    marker=bytes(next(t) for _ in range(4)).hex()
    if next(t):read(t)
    single=next(t)
    for j in range(read(t)):
        locale,attr=get(t),get(t)
        raw=payloads[read(t)]
        if locale in (b'',b'und',b'sv') and not attr:data[marker,locale]=raw
def trie(marker,loc,n):
    t=iter(data[marker,loc])
    hdr=[read(t) for _ in range(6)]
    index,values=get(t),get(t)
    decoded=[]
    for cp in range(n):
        pos=struct.unpack_from('<H',index,2*(cp>>6))[0]+(cp&63)
        decoded.append(struct.unpack_from('<I',values,4*pos)[0])
    extra=b''
    if marker!='c26da1f2':
        ces,ce32,ctx=get(t),get(t),get(t)
        digits=[]
        for i,v in enumerate(decoded):
            if v&255==202:
                decoded[i]=(len(digits)<<13)|(v&8191)
                digits.append(ce32[4*(v>>13):][:4])
        extra=field(ces if loc else b'')+field(b''.join(digits))+field(ctx if loc else b'')
    decoded.extend([hdr[4],0])
    return b''.join(leb(x) for x in [n,0,0,0,hdr[4],1])+field(b''.join(struct.pack('<H',i) for i in range(0,n,64)).ljust(128,b'\0'))+field(b''.join(struct.pack('<I',v) for v in decoded))+extra
out=[]
for m,loc in [('ee2aab00',b''),('96bbc16b',b'sv'),('c26da1f2',b''),('232d47c9',b'und'),('6819b266',b''),('011ad855',b''),('77f84ee8',b'und'),('be508063',b'')]:
    raw=data[m,loc]
    if m in ('ee2aab00','96bbc16b','c26da1f2'):raw=trie(m,loc,256 if m=='c26da1f2' else 128)
    if m=='6819b266':raw=b'\0'
    if m=='011ad855':raw=b'\0\0'
    out.append((m,loc,raw))
blob=b'EXICU02\0'+leb(len(out)+1)+b''.join(field(raw) for m,loc,raw in out)+field(data['77f84ee8',b'sv'])+leb(len(out))
for i,(m,loc,raw) in enumerate(out):
    if m=='77f84ee8':
        blob+=bytes.fromhex(m)+bytes([0,0,2])+field(b'sv')+b'\0'+leb(len(out))+field(loc)+b'\0'+leb(i)
        continue
    blob+=bytes.fromhex(m)+bytes([0,not loc,1])+field(loc)+b'\0'+leb(i)
print('const JC_WINDOW: Slice[u8]=b"'+''.join(f'\\x{x:02x}' for x in blob)+'"')
