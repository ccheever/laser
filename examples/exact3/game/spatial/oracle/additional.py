"""Keep one real snapshot and all subsequent edits, including generation reuse."""
from pathlib import Path
import sys,struct
root=Path(sys.argv[1])
def literal(data):return 'b"'+''.join('\\x%02x'%b for b in data)+'"'
def test(name,expr):print(f'pub fn test_space_{name}() -> u32:\n\tfacets no_gc\n\treturn {expr}')
def get(prefix):return next(root.glob(prefix+'*')).read_bytes()
data=get('bounds-exact')
assert len(data)==2005*140
for i in range(0,2005,250):
    test('exact_'+str(i),f'game_space_placements(data: {literal(data[140*i:140*(i+250)])})')
data=get('extremes-what')
assert len(data)==13*52+4*28
test('refusals',f'game_space_invalid(data: {literal(data)})')
for prefix in ['bounds-a_point','bounds-a_box_about','history-what','history-a_tick','filtered-masks','walks-a_ball','dense-a_dense']:
    data=get(prefix)
    at=world=0
    size='4.0' if prefix=='bounds-a_point' else '2.0'
    def word(at):return struct.unpack_from('<I',data,at)[0]
    while at<len(data):
        cmds=bytearray()
        expected=bytearray()
        prior=None
        for i in range(4 if prefix.startswith('dense') else 50):
            if at==len(data):break
            assert word(at)==0xffffffff,(prefix,at)
            n=word(at+4)
            at+=8
            rows={word(at+j*36):data[at+36*j:at+36*(j+1)] for j in range(n)}
            at+=36*n
            if prior is None:initial=b''.join(rows.values())
            else:
                for key in prior.keys()-rows.keys():cmds+=struct.pack('<I',7)+prior[key]+bytes(12)
                for key,row in rows.items():
                    if prior.get(key)!=row:cmds+=struct.pack('<I',8)+row+bytes(12)
            prior=rows
            while at<len(data) and word(at)!=0xffffffff:
                kind=word(at)
                cmds+=data[at:at+52]
                at+=52
                length=4+word(at)*[8,8,12,36,36][kind]
                expected+=data[at:at+length]
                at+=length
        test(prefix.replace('-','_')+str(world),f'game_space_script_at(rows: {literal(initial)}, requests: {literal(cmds)}, expected: {literal(expected)}, size: {size}, coarse: 8)')
        world+=1
    if prefix.startswith('dense'):assert world==24
for prefix,num,refused in [('extremes-a_nearest',1,1),('extremes-rays',16,2)]:
    data=get(prefix)
    at=rejects=0
    for i in range(num):
        size,marker,count=struct.unpack_from('<III',data,at)
        assert marker==0xffffffff
        at+=12
        rows=data[at:at+count*36]
        at+=len(rows)
        q=data[at:at+52]
        at+=52
        n=struct.unpack_from('<I',data,at)[0]
        if n==0xffffffff:rejects+=1
        length=4+(0 if n==0xffffffff else n*(12 if q[0]==2 else 36))
        out=data[at:at+length]
        at+=length
        test(prefix.replace('-','_')+str(i),f'game_space_narrow(rows: {literal(rows)}, requests: {literal(q)}, expected: {literal(out)}, size: f32_from_bits({size}))')
    assert at==len(data) and refused==rejects
