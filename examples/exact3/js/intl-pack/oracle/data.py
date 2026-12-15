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
def columns(raw,n):
    for _ in range(n):
        size=raw[0]&127
        j=1
        while raw[j-1]>=128:
            size|=(raw[j]&127)<<(7*j)
            j+=1
        yield raw[j:j+size]
        raw=raw[j+size:]
def fallback(markers):
    data=markers[0][3][0][-1]
    _,_,lr,sc,lang,sr=columns(data,6)
    table=bytearray()
    for keys,width,values,stride in [(lang,3,sr,7),(lr,6,sc,4)]:
        for i in range(len(keys)//width):
            key=keys[i*width:][:width].ljust(6,b'\0')
            table+=key.lower()+values[i*stride:][:4].lower()
    keys,parents=columns(markers[1][3][0][-1],2)
    n=len(parents)//12
    assert n==int.from_bytes(keys[:2],'little')
    offsets=[0]+[int.from_bytes(keys[2*i:2*i+2],'little') for i in range(1,n)]+[len(keys)-n*2]
    entries=bytearray()
    for i in range(n):
        k=keys[2*n+offsets[i]:2*n+offsets[i+1]].lower()
        x=parents[12*i:][:12]
        v=x[:3]+x[4:8]+x[9:12]
        entries+=k.ljust(12,b'\0')+v.lower()
    return literal('SCRIPTS',table)+literal('PARENTS',entries)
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
