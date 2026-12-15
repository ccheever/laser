import json
from pathlib import Path

def literal(s):
    return 'b"' + ''.join('\\x%02x'%c for c in s) + '"'

def array(name, values):
    s=f'\tvar {name}: FixedArray[u32,{max(1,len(values))}]=fixed_new()\n'
    for j,x in enumerate(values):
        if x: s+=f'\t{name}[{j}]={x}\n'
    return s

def vectors(root):
    tests=''
    for i,line in enumerate((root/'oracle/literals.tsv').read_text().splitlines()):
        a,b=map(bytes.fromhex,line.split('\t'))
        tests+=f'''pub fn test_cli_literal_{i}() -> bool:
	var buf: FixedArray[u8,{len(b)+1}]=fixed_new()
	let s={literal(a)}
	if cli_string(s:, edit dst: buf.as_mut_slice().take_mut({len(b)-1}))!=-1: return false
	if buf[0]!=0: return false
	if cli_string(s:, edit dst: buf.as_mut_slice().take_mut({len(b)}))!={len(b)}: return false
	if cli_string(s:, edit dst: buf.as_mut_slice())!={len(b)}: return false
	return buf[{len(b)}]==0 and buf.as_slice().eq_at(0,{literal(b)})
'''
    for i,line in enumerate((root/'oracle/types.tsv').read_text().splitlines()):
        r,rows,names,text,b=line.split('\t')
        rows,names,b=json.loads(rows),json.loads(names),bytes.fromhex(b)
        args=f'root: {r}, types: t.as_slice(), names: n.as_slice().take({len(names)}), text: {literal(bytes.fromhex(text))}'
        tests+=f'pub fn test_cli_ty_{i}() -> bool:\n'+array('t',rows)+array('n',names)+f'''	var buf: FixedArray[u8,{len(b)}]=fixed_new()
	if cli_ty({args}, edit dst: buf.as_mut_slice().take_mut({len(b)-1}))!=-1: return false
	if cli_ty({args}, edit dst: buf.as_mut_slice())!={len(b)}: return false
	return buf.as_slice().eq_at(0,{literal(b)})
'''
    return tests+(root/'oracle/refusals.lsrk').read_text()+misuse()+paths(root)

def checked(work,labels):
    tests=''
    for i,label in enumerate(labels):
        a=(work/'cases'/(label+'.in')).read_bytes()
        b=(work/'cases'/(label+'.out')).read_bytes()
        mode=int(label[-1])
        if label in ('counter.0','counter.1','slot-in-rows.2','prop-sharing.3','refusal0.4','refusal7.4'):
            words=(work/'cases'/(label+'.words')).read_bytes()
            text=(work/'cases'/(label+'.text')).read_bytes()
            expected=b[12:] if mode==4 else b
            status=-int.from_bytes(b[:8],'little',signed=True) if mode==4 else 0
            tests+=f"""pub fn test_cli_render_{i}() -> bool:
	let raw={literal(words)}
	var words: FixedArray[u64,{len(words)//8}]=fixed_new()
	for j in 0..<{len(words)//8}:
		words[j]=raw.read_u64_le(j*8)
	var dst: FixedArray[u8,{max(len(expected),8192 if status else 1)}]=fixed_new()
	var info: FixedArray[u32,6]=fixed_new()
	let n=cli_proof_render(op: {35+mode%4}, words: words.as_slice(), text: {literal(text)}, name: b"app", edit dst: dst.as_mut_slice(), edit info: info.as_mut_slice())
	return n=={len(expected)} and info[0]=={status} and dst.as_slice().eq_at(0,{literal(expected)})
"""
        if mode==3 and label in ('prop-sharing.3','counter.3'):
            import struct
            pos=0
            expected=[]
            while pos<len(b):
                x,y=struct.unpack_from('<II',b,pos)
                start=pos+8
                pos=start+x+y
                expected.extend([start,start+x,pos])
            assert pos==len(b)
            checks=''.join(f'\tif index[{j+1}]!={x}: return false\n' for j,x in enumerate(expected))
            prefix=''
            if expected:
                prefix=f'\tif cli_proof_pairs(p:, edit dst: buf.as_mut_slice(), edit fault: fault.as_mut_slice(), edit index: index.as_mut_slice().take_mut({len(expected)}))!=-1: return false\n'
            tests+=f"""pub fn test_cli_proof_ranges_{i}() -> bool:
	let p={literal(a)}
	var buf: FixedArray[u8,{max(1,len(b))}]=fixed_new()
	var fault: FixedArray[u32,1]=fixed_new()
	var index: FixedArray[u32,{len(expected)+1}]=fixed_new()
{prefix}	if cli_proof_pairs(p:, edit dst: buf.as_mut_slice(), edit fault: fault.as_mut_slice(), edit index: index.as_mut_slice())!={len(b)}: return false
{checks}	return index[0]=={len(expected)//3} and buf.as_slice().eq_at(0,{literal(b)})
"""
        if mode==4:
            code=int.from_bytes(b[:8],'little',signed=True)
            fault=int.from_bytes(b[8:12],'little')
            tests+=f"""pub fn test_cli_proof_{i}() -> bool:
	var buf: FixedArray[u8,8192]=fixed_new()
	var fault: FixedArray[u32,1]=fixed_new()
	let p={literal(a)}
	let code=cli_emit_checked(p:, name: b"app", edit dst: buf.as_mut_slice(), edit fault: fault.as_mut_slice())
	if code!={code} or fault[0]!={fault}: return false
	if cli_proof_diagnostic(code:, detail: b"", edit dst: buf.as_mut_slice())!={len(b)-12}: return false
	return buf.as_slice().eq_at(0,{literal(b[12:])})
"""
            continue
        op=['cli_emit_checked' ,'cli_emit_checked','cli_lean_components','cli_shared_expressions'][mode]
        extra='' if mode==3 else 'name: b"app", '
        args=f'p:, {extra}edit dst: buf.as_mut_slice().take_mut({len(b)}), edit fault: fault.as_mut_slice()'
        short=''
        if len(b)>0 and len(b)<5000:
            short='\tif '+op+'('+args.replace('take_mut('+str(len(b))+')','take_mut('+str(len(b)-1)+')')+')!=-1: return false\n'
        if mode==3 and len(b):
            short+='\tif '+op+'('+args.replace('take_mut('+str(len(b))+')','take_mut(0)')+')!=-1: return false\n'
        tests+=f'''pub fn test_cli_proof_{i}() -> bool:
	var buf: FixedArray[u8,{len(b)+1}]=fixed_new()
	var fault: FixedArray[u32,1]=fixed_new()
	let p={literal(a)}
{short}	if {op}({args})!={len(b)}: return false
	return buf[{len(b)}]==0 and buf.as_slice().eq_at(0,{literal(b)})
'''
    return tests

def packed(work):
    import base64,zlib
    def encode(p):
        return base64.b64encode(zlib.compress(p.read_bytes(),9)).decode()
    return ''.join(f'{p.stem}\t{encode(p)}\t{encode(p.with_suffix(".out"))}\n' for p in sorted((work/'cases').glob('*.in')))

def unpack(work,s):
    import base64,zlib
    def decode(t):
        return zlib.decompress(base64.b64decode(t))
    cases={}
    for line in s.splitlines():
        label,a,b=line.split('\t')
        cases[label]=decode(a),decode(b)
    return cases

def misuse():
    # Construct only private invariants that a checked Rust tree cannot violate.
    import struct
    p=bytearray(4)
    def word(n):
        return struct.pack('<I',n)
    def row(t,*fields):
        offset=len(p)
        p.extend(bytes([t])+word(len(fields))+b''.join(map(word,fields)))
        return offset
    name=len(p)
    p.extend(b'\0'+word(1)+b'X')
    empty=row(1)
    args=row(1,name)
    # A non-text enum payload field is not a raw identifier.
    fields=row(1,row(3,empty,0))
    variants=row(1,row(3,name,fields))
    enums=row(1,row(3,name,variants))
    variant=row(27,name,name,args)
    root=row(100,*([0]*11),enums)
    # A function shadows its record constructor. Both bodies must enqueue
    # exactly the same jobs, even with the matching record in the roster.
    fns=row(1,row(61,name))
    components=row(1,row(60))
    def body(records):
        return row(100,fns,components,empty,0,0,empty,0,empty,empty,records,0,0)
    without=body(empty)
    shadow=body(args)
    return f"""pub fn test_cli_proof_raw_identifier() -> bool:
	var w=cli_proof_new(root: {root}, components: false)
	var dst: FixedArray[u8,256]=fixed_new()
	var fault: FixedArray[u32,1]=fixed_new()
	return cli_proof_walk(p: {literal(p)}, start: {variant}, edit w:, edit dst: dst.as_mut_slice(), edit fault: fault.as_mut_slice())==-2

pub fn test_cli_proof_shadow() -> bool:
	let p={literal(p)}
	var a=cli_proof_new(root: {without}, components: true)
	var b=cli_proof_new(root: {shadow}, components: true)
	var x: Arena[u64]=arena_new(0)
	var y: Arena[u64]=arena_new(0)
	cli_proof_body(p:, id: {without}, edit q: x, edit w: a)
	cli_proof_body(p:, id: {shadow}, edit q: y, edit w: b)
	if a.error!=0 or b.error!=0 or x.len!=y.len: return false
	let n=x.len
	for i in 0..<n:
		if x.at(i)!=y.at(i): return false
	return true
"""

def paths(root):
    result=''
    for i,line in enumerate((root/'oracle/paths.tsv').read_text().splitlines()):
        path,parent,message=map(bytes.fromhex,line.split('\t'))
        result+=f'''pub fn test_cli_proof_path_{i}() -> bool:
	let path={literal(path)}
	var buf: FixedArray[u8,{len(message)}]=fixed_new()
	if cli_proof_parent(path:, edit dst: buf.as_mut_slice().take_mut({len(parent)-1}))!=-1: return false
	if cli_proof_parent(path:, edit dst: buf.as_mut_slice())!={len(parent)}: return false
	if not buf.as_slice().eq_at(0,{literal(parent)}): return false
	if cli_proof_io(path:, reason: b"denied", edit dst: buf.as_mut_slice().take_mut({len(message)-1}))!=-1: return false
	if cli_proof_io(path:, reason: b"denied", edit dst: buf.as_mut_slice())!={len(message)}: return false
	return buf.as_slice().eq_at(0,{literal(message)})
'''
    return result
