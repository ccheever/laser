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
