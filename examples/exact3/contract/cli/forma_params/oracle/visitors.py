from extra import Packet

def tests(oracle,literal):
    p=Packet(0)
    txt=p.strings(['hi'])
    two=p.strings(['!','é'])
    empty=p.ids([])
    a,b,c,d,e=[p.string(x) for x in ('src','new','old','other','new')]
    x,y,z=[p.string(key) for key in ('a','c','e')]
    s=f'''
@export_abi
pub fn test_cli_fp_visit() -> bool:
	let b={literal(p.buf)}
	var rows16: FixedArray[CliFpOperand,16]=fixed_new()
	var ids: FixedArray[u32,16]=fixed_new()
	var dst: FixedArray[u8,64]=fixed_new()
'''
    def visit(size,motion,out,cap=16,width=64,expect=None):
        nonlocal s
        n=len(out) if expect is None else expect
        s+=f'\tif cli_fp_visit(rows: rows{size}.as_slice(),b:,motion: {str(motion).lower()},edit ids: ids.as_mut_slice().take_mut({cap}),edit dst: dst.as_mut_slice().take_mut({width}))!={n}: return false\n'
        for i,value in enumerate(out):
            s+=f'\tif ids[{i}]!={value}: return false\n'
    rows=[(5,5,0),(3,3,0),(5,1,0),(1,0,txt),(1,0,txt),(2,0,two),
          (4,3,0),(1,0,txt),(1,0,txt),(2,0,empty),(0,1,0),(1,0,txt),(2,1,two),(1,0,txt),(1,0,txt)]
    for i,(tag,arity,parts) in enumerate(rows):
        s+=f'\trows16[{i}]=CliFpOperand(tag: {tag},arity: {arity},parts: {parts})\n'
    for size in (14,15):
        s+=f'\tvar rows{size}: FixedArray[CliFpOperand,{size}]=fixed_new()\n\tfor i in 0..<{size}: rows{size}[i]=rows16[i]\n'
    visit(14,False,[],expect=-2)
    visit(16,True,[],expect=-2)
    visit(15,True,[],cap=9,expect=-1)
    visit(15,True,[3,4,5,7,8,9,11,12,13,14],cap=10)
    visit(15,False,[],cap=4,expect=-1)
    visit(15,False,[],width=8,expect=-1)
    visit(15,False,[2,5,7,7,9],cap=5,width=9)
    s+=f'\tif not dst.as_slice().eq_at(0,{literal("hi!é hihi".replace(" ","").encode())}): return false\n'
    s+='''	return true

@export_abi
pub fn test_cli_fp_digests() -> bool:
	var src: FixedArray[CliFpDigest,3]=fixed_new()
	var seen: FixedArray[CliFpDigest,3]=fixed_new()
	var dst: FixedArray[u8,64]=fixed_new()
'''
    for name,pairs in [('src',[(a,c),(a,b),(d,e)]),('seen',[(c,d),(a,e),(d,c)])]:
        for i,(x,y) in enumerate(pairs):
            s+=f'\t{name}[{i}]=CliFpDigest(file: {x},digest: {y})\n'
    s+=f'\tlet b={literal(p.buf)}\n'
    for name,size in [('src',1),('src',2),('seen',2)]:
        s+=f'\tvar {name}{size}: FixedArray[CliFpDigest,{size}]=fixed_new()\n\tfor i in 0..<{size}: {name}{size}[i]={name}[i]\n'
    for n,m,result in [(1,3,1),(2,3,'CLI_FP_NONE'),(3,2,'CLI_FP_NONE'),(3,3,2)]:
        s+=f'\tif cli_fp_changed(b:,compiled: src{n}.as_slice(),loaded: seen{m}.as_slice())!={result}: return false\n'
    s+=f'''
	src2[0]=CliFpDigest(file: {x},digest: {b})
	src2[1]=CliFpDigest(file: {y},digest: {b})
	seen2[0]=CliFpDigest(file: {z},digest: {c})
	seen2[1]=CliFpDigest(file: {y},digest: {c})
	if cli_fp_changed(b:,compiled: src2.as_slice(),loaded: seen2.as_slice())!=1: return false
'''
    msg=b'a changed while it was read: ask again'
    for width,n in [(len(msg)-1,-1),(len(msg),len(msg))]:
        s+=f'\tif cli_fp_changed_text(file: b"a",edit dst: dst.as_mut_slice().take_mut({width}))!={n}: return false\n'
    return s.replace('seen3.','seen.').replace('src3.','src.')+f'\treturn dst.as_slice().eq_at(0,{literal(msg)})\n'
