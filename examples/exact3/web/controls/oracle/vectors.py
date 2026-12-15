import json
from pathlib import Path

def literal(s):
    return 'b'+json.dumps(s)

def hooks():
    prelude = '''fn web_controls_expect(op: u32, bits: u64, node: u32, reader: u64, arg: u8, want: Slice[u8]) -> bool:
	var d: FixedArray[u8,8192]=fixed_new()
	var n: i64=-3
	if op==0: n=web_control_ordinary(bits:, edit d: d.as_mut_slice().take_mut(want.len))
	if op==1: n=web_control_bootstrap(bits:, startup: arg, edit d: d.as_mut_slice().take_mut(want.len))
	if op==2: n=web_control_text(bits:, adopt: arg, edit d: d.as_mut_slice().take_mut(want.len))
	if op==3: n=web_control_history(bits:, node:, edit d: d.as_mut_slice().take_mut(want.len))
	if op>=10 and op<20: n=web_control_ordinary_rows(bits:, part: op-10, edit d: d.as_mut_slice().take_mut(want.len))
	if op>=20: n=web_control_text_rows(bits:, reader:, part: op-20, edit d: d.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and d.as_slice().eq_at(0,want)
'''
    rows=[json.loads(s) for s in Path('oracle/hooks.jsonl').read_text().splitlines()]
    cases=[]
    for i, (op,bits,node,r,arg,want) in enumerate(rows):
        cases.append(f'pub fn test_web_controls_hook_{i}() -> bool:\n\treturn web_controls_expect(op: {op}, bits: {bits}, node: {node}, reader: {r}, arg: {arg}, want: {literal(want)})')
    return prelude+'\n'.join(cases)+'\n'

def words(ns):
    return 'b"'+''.join('\\x%02x'%b for n in ns for b in n.to_bytes(4,'little'))+'"'

def needs():
    cases=[]
    for i,line in enumerate(Path('oracle/needs.jsonl').read_text().splitlines()):
        _,doc,rows,masks,combined=json.loads(line)
        n=max(1,len(rows))
        cases.append(f'''pub fn test_web_controls_needs_{i}() -> bool:
	facets fuel
	var rows: FixedArray[u32,{n}]=fixed_new()
	var parts: FixedArray[u32,{n}]=fixed_new()
	let data={words(rows)}
	let want={words(masks)}
	for j in 0..<{len(rows)}: rows[j]=data.read_u32_le(j*4)
	let n=web_control_needs(doc: {doc}, rows: rows.as_slice().take({len(rows)}), edit parts: parts.as_mut_slice())
	if n!={combined}: return false
	for j in 0..<{len(rows)}:
		if parts[j]!=want.read_u32_le(j*4): return false
	return true
''')
    return '\n'.join(cases)

def admission():
    cases=[]
    for i,line in enumerate(Path('oracle/admit.jsonl').read_text().splitlines()):
        _,x,want=json.loads(line)
        n=len(x)
        cases.append(f'''pub fn test_web_controls_admit_{i}() -> bool:
	facets fuel
	var rows: FixedArray[u32,{n}]=fixed_new()
	var mem: FixedArray[u32,{n}]=fixed_new()
	var got: FixedArray[u32,{len(want)}]=fixed_new()
	let data={words(x)}
	let want={words(want)}
	for j in 0..<{n}: rows[j]=data.read_u32_le(j*4)
	let n=web_control_admit(x: rows.as_slice(), edit m: mem.as_mut_slice(), edit result: got.as_mut_slice())
	if n!={len(want)}: return false
	for j in 0..<{len(want)}:
		if got[j]!=want.read_u32_le(j*4): return false
	return true
''')
    return '\n'.join(cases)
