from extra import Packet

def tests(oracle,literal):
    p=Packet(4)
    items=[p.row(p.string(key),p.string(owner+'.x'),0,p.string(owner))
           for key,owner in zip(['t','i','absent'],['f#A','B','f#A'])]
    lines=p.ids([p.row(p.string(x)) for x in ['B.x','A.x','B.x']])
    tokens=p.strings(['x','t','t'])
    icons=p.strings(['i','t'])
    homes=p.strings(['a','B'])
    b=p.finish(0,p.ids(items),p.ids([]),p.row(0,0,lines))
    s=f'''
@export_abi
pub fn test_cli_fp_projection() -> bool:
	let b={literal(b)}
	var g: FixedArray[u32,3]=fixed_new()
	var h: FixedArray[u32,3]=fixed_new()
	var r: FixedArray[u32,12]=fixed_new()
	var e: FixedArray[u32,3]=fixed_new()
'''
    for cap,group,end,result in [(11,3,3,-1),(12,2,3,-1),(12,3,1,-1),(12,3,2,2)]:
        s+=f'\tif cli_fp_projection(b:,tokens: {tokens},icons: {icons},edit groups: g.as_mut_slice().take_mut({group}),edit shorts: h.as_mut_slice(),edit rows: r.as_mut_slice().take_mut({cap}),edit ends: e.as_mut_slice().take_mut({end}))!={result}: return false\n'
    for i,value in enumerate([1,1,1,0,'CLI_FP_NONE',0,'CLI_FP_NONE','CLI_FP_NONE','CLI_FP_NONE',0,2,1]):
        s+=f'\tif r[{i}]!={value}: return false\n'
    s+='''
	if e[0]!=2 or e[1]!=3: return false
	var dst: FixedArray[u8,16]=fixed_new()
'''
    for offset,owner,name,cap,expect in [(2,b'f#A',b'b',3,b'A.b'),(0,b'',b'',1,b'.'),(2,b'ab',b'',1,b'.'),(2,b'f#A',b'b',2,-1),(3,b'ab',b'',1,-2),(1,b'\xc2\x80',b'x',8,-2),(0,b'a',b'\xff',8,-2),('CLI_FP_NONE',b'',b'',1,-4)]:
        n=len(expect) if isinstance(expect,bytes) else expect
        s+=f'\tif cli_fp_short(owner: {literal(owner)},name: {literal(name)},offset: {offset},edit dst: dst.as_mut_slice().take_mut({cap}))!={n}: return false\n'
        if n>=0:s+=f'\tif not dst.as_slice().eq_at(0,{literal(expect)}): return false\n'
    s+='\tg[0]=2\n\tg[1]=4\n'
    for pos,src,line,cap,n,expected in [(0,2,1,8,-1,0),(1,5,3,1,1,3),(1,2,1,1,1,268435457),(1,4,1048576,3,-1,1048576),(1,4,1048576,4,4,1048576)]:
        s+=f'\tif cli_fp_package_text(b:,homes: {homes},ids: g.as_slice().take(2),source: {src},line: {line},message: b"x",edit pos: e.as_mut_slice().take_mut({pos}),edit dst: dst.as_mut_slice().take_mut({cap}))!={n}: return false\n'
        if pos:s+=f'\tif e[0]!={expected}: return false\n'
        if n>0:s+=f'\tif not dst.as_slice().eq_at(0,{literal(b"x" if n==1 else b"B: x")}): return false\n'
    return s+'\treturn true\n'
