import struct
from extra import Packet

def tests(oracle,literal):
    p=Packet(1)
    x=p.string('x')
    y=p.string('y')
    z=p.string('xy')
    missing=4294967295
    rows=[p.row(*r) for r in [(x,1,0,2,0),(missing,0,0,0,0),(x,1,1,2,0),(y,1,0,2,0),(x,1,0,2,1),(z,1,0,2,0),(x,1,0,2,0),(x,missing,0,missing,0)]]
    root=p.ids(rows)
    b=p.finish(root)
    s="""
@export_abi
pub fn test_cli_fp_nodes() -> bool:
	var ids: FixedArray[u32,8]=fixed_new()
"""
    def case(b,path,l,c,n,r):
        return f'\tif cli_fp_nodes(b: {literal(b)},path: {literal(path)},line: {l},col: {c},edit ids: ids.as_mut_slice().take_mut({n}))!={r}: return false\n'
    for path,line,col,ids in [(b'x',1,2,[0,6]),(b'y',1,2,[3]),(b'xy',1,2,[5]),(b'x',missing,missing,[7]),(b'x',0,2,[]),(b'',0,0,[])]:
        s+=case(b,path,line,col,len(ids),len(ids))
        for j,i in enumerate(ids):
            s+=f'\tif ids[{j}]!={i}: return false\n'
        if ids:s+=case(b,path,line,col,len(ids)-1,-1)
    s+=case(bytes(4),b'',0,0,0,0)
    s+=case(struct.pack('<8I',4,1,12,0xffffffff,0,0,0,0),b'',0,0,0,0)
    s+=case(struct.pack('<8I',4,1,12,0xffffffff,0,0,0,0)[:-1],b'',0,0,0,-2)
    s+=case(struct.pack('<9I',4,1,12,32,0,0,0,0,0),b'',0,0,1,1)
    s+=case(b,bytes([255]),0,0,0,-2)
    for cut in [0,3,4,len(b)-1]:
        s+=case(b[:cut],b'x',1,2,8,-2)
    for at,v in [(0,len(b)-3),(root,9),(root+4,len(b)+1),(root+4,len(b)-19),(rows[0],len(b)-3),(x,len(b)-x-3)]:
        bad=b.copy()
        struct.pack_into('<I',bad,at,v)
        s+=case(bad,b'x',1,2,8,-2)
    return s+'\treturn true\n'
