from pathlib import Path
import sys,struct
root=Path(sys.argv[1])
def literal(data):return 'b"'+''.join('\\x%02x'%b for b in data)+'"'
for kind,record,step in [('spawn',100,40),('chase',36,80),('move',40,100)]:
    data=(root/kind).read_bytes()
    assert len(data)%record==0
    if kind=='spawn':assert len(data)==830*record
    if kind=='move':assert len(data)==2400*record
    if kind=='chase':assert len(data)>0
    for i in range(0,len(data),record*step):
        group=data[i:i+record*step]
        print(f'pub fn test_space_swarm_{kind}_{i}() -> u32:\n\tfacets no_gc\n\treturn game_space_check_{kind}(data: {literal(group)}, n: {len(group)//record})')
fault=struct.unpack('<Q',(root/'fault.hash').read_bytes())[0]
print(f'pub fn test_space_swarm_fault() -> u32:\n\tfacets no_gc\n\tlet h=game_space_digest(words: {literal((root/"fault.words").read_bytes())})\n\tif h!=0x{fault:016x} or not game_space_digest_accepted(value: h, axis_box: true): return 1\n\treturn 0')
