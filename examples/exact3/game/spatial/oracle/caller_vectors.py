"""Combine the recorded candidate loans with the original raw components."""
from pathlib import Path
import sys,struct
root=Path(sys.argv[1])
def word(a,i): return struct.unpack_from('<I',a,i)[0]
def literal(a): return 'b"'+''.join('\\x%02x'%b for b in a)+'"'
def emit(name,body):
    print(f'pub fn test_space_{name}() -> u32:\n\tfacets no_gc\n\treturn {body}')
if sys.argv[2]=='balls':
    data=(root/'balls').read_bytes()
    queries=next(root.glob('candidates-a_caller*')).read_bytes()
    n=word(data,0)
    assert n==word(queries,4)
    pos=4+60*n
    q=8+36*n
    rows=data[:pos]+queries[8:q]
    parts=[]
    while q<len(queries):
        assert word(queries,q)==5
        end=q+56+8*word(queries,q+52)
        stop=pos+4+12*word(data,pos)
        parts.append(queries[q:end]+data[pos:stop])
        q,pos=end,stop
    assert len(parts)==200 and q==len(queries) and pos==len(data)
    for i in range(0,len(parts),20):
        chunk=rows+b''.join(parts[i:i+20])
        emit('caller_'+str(i),f'game_space_caller(data: {literal(chunk)})')
else:
    name = sys.argv[2]
    data=next(root.glob('candidates-seeded_'+name+'*')).read_bytes()
    clean=next(root.glob('candidates-candidates*')).read_bytes()
    p=world=diff=0
    while p<len(data):
        assert word(data,p)==0xffffffff
        start=p
        p+=8+word(data,p+4)*36
        rows=data[start:p]
        parts=[]
        while p<len(data) and word(data,p)!=0xffffffff:
            end=p+56+8*word(data,p+52)
            if data[p:end]!=clean[p:end]:
                assert end==len(data) and data[p:p+52]==clean[p:p+52]
                diff+=1
            parts.append(data[p:end])
            p=end
        assert parts and len(parts)<=300
        emit('seed_'+name+'_'+str(world),f'game_space_replay(data: {literal(rows+b"".join(parts))}, size: 2.0)')
        world+=1
    assert p==len(data) and diff==1
