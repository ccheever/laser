"""Turn baked ICU records into immutable K byte tables. Run only on a data update."""
from pathlib import Path
import struct,sys
def encode(n):
    return struct.pack('<I',n)
def parse(path):
    data=iter(path.read_bytes())
    def take(n):
        return bytes(next(data) for _ in range(n))
    def var():
        n=0
        for i in range(10):
            b=next(data)
            n|=(b&127)<<(i*7)
            if b<128:return n
        raise ValueError()
    def string():
        return take(var())
    markers=[]
    for i in range(var()):
        h=take(4)
        single=next(data)
        checksum=var() if next(data) else None
        rows=[(string(),string(),string()) for _ in range(var())]
        markers.append((h,single,checksum,rows))
    assert next(data,None)==None
    return markers
def literal(name,b):
    return 'const JP_'+name+': Slice[u8]=b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in b)+'"\n'
def fallback(markers):
    # Read-only lookup view for locale closure. The production writer always
    # encodes both singleton markers afresh from their typed records.
    def var(n):
        if n<128:return bytes([n])
        return bytes([128|(n&127)])+var(n>>7)
    frame=b"EXICU02\0"+var(2)
    for h,s,c,r in markers[:2]:
        raw=r[0][2]
        value=b''
        while raw:
            if raw[0]==0:
                value+=raw[1:2]
                raw=raw[2:]
                continue
            assert raw[0]==3
            length=int.from_bytes(raw[1:5],'little')
            value+=var(length)+raw[5:5+length]
            raw=raw[5+length:]
        frame+=var(len(value))+value
    frame+=var(2)
    for i,(h,s,c,r) in enumerate(markers[:2]):
        frame+=h+bytes([0,1,1,0,0,i])
    return literal('FALLBACK',frame)
def bake(markers):
    # Constant dictionary slots describe unique immutable provider payloads.
    # An output ID is assigned by K on the first *selected* occurrence.
    header=bytearray(32*len(markers))
    rows=bytearray()
    bank=bytearray()
    slots={}
    for i,(h,s,c,r) in enumerate(markers):
        a=i*32
        rank=sorted(range(len(markers)),key=lambda j:markers[j][0])[i]
        header[a:a+32]=struct.pack('<4sIIIIIQ',h,s,rank,len(rows)//16,len(r),int(c!=None),c or 0)
        order=sorted(range(len(r)),key=lambda j:r[j][:2])
        for j,(l,t,p) in enumerate(r):
            if p not in slots:
                slots[p]=(len(slots),len(bank))
                bank+=encode(len(p))+p
            pid,off=slots[p]
            rows+=struct.pack('<IIII',locales.index(l),attr.index(t),pid,order[j])
    assert len(slots)<10000
    return encode(len(markers))+encode(len(slots))+header+rows,b''.join(encode(o) for _,o in slots.values())+bank
if __name__=='__main__':
    base,coll=[parse(Path(sys.argv[1])/(f+'.records')) for f in ['base','collation']]
    locales=sorted({l for h,s,c,r in base+coll for l,t,p in r})
    attr=sorted({t for h,s,c,r in base+coll for l,t,p in r})
    def fixed(keys,n):
        assert max(map(len,keys))<n
        return b''.join((bytes([len(x)])+x).ljust(n,b'\0') for x in keys)
    Path('tables.lsrk').write_text(fallback(base)+literal('LOCALES',fixed(locales,12))+literal('ATTR',fixed(attr,8)))
    with open('baked.lsrk','w') as f:
        for name,m in [('BASE',base),('COLL',coll)]:
            index,bank=bake(m)
            f.write(literal(name+'_INDEX',index)+literal(name+'_BANK',bank))
            print(name,len(index),len(bank))
