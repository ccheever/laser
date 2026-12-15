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
    return tests+(root/'oracle/refusals.lsrk').read_text()

def checked(work,labels):
    tests=''
    for i,label in enumerate(labels):
        a=(work/'cases'/(label+'.in')).read_bytes()
        b=(work/'cases'/(label+'.out')).read_bytes()
        mode=int(label[-1])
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
