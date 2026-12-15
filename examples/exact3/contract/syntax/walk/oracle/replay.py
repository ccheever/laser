from pathlib import Path
import struct
def blob(xs):
    return 'b"'+''.join('\\x%02x'%i for i in struct.pack('<%dI'%len(xs),*xs))+'"'
def function(i,line):
    a=list(map(int,line.split()))
    data=[]
    for name in ['rows','cells','ranges','edges','text']:
        size=a.pop(0)
        data.append(a[:size])
        del a[:size]
    print(f'pub fn test_cs_walk_fixture_{i}() -> bool:')
    print('  facets fuel')
    for name,xs in zip(['rows','cells','ranges','edges','text'],data):
        size=max(1,len(xs))
        ty={'cells':'u64','text':'u8'}.get(name,'u32')
        print(f'  var {name}: FixedArray[{ty}, {size}]=fixed_new()')
        if xs:
            print(f'  let raw_{name}={blob(xs)}')
            print(f'  for i in 0..<{len(xs)}: {name}[i]=as_{ty}(raw_{name}.read_u32_le(i*4))')
    print(f'  return cs_walk_replay(rows: rows.as_slice(), cells: cells.as_slice(), ranges: ranges.as_slice(), edges: edges.as_slice(), text: text.as_slice(), cases: {blob(a)})')
if __name__=="__main__":
    for i,line in enumerate(Path('vectors.txt').read_text().splitlines()):function(i,line)
