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
	if op>=20 and op<30: n=web_control_text_rows(bits:, reader:, part: op-20, edit d: d.as_mut_slice().take_mut(want.len))
	if op==30: n=web_control_decision(rule: as_u32(bits), field: as_u32(arg), edit d: d.as_mut_slice().take_mut(want.len))
	if op==31:
		var row: FixedArray[u32,8]=fixed_new()
		row[0]=as_u32(bits)
		row[2]=10
		n=web_control_notes(rows: row.as_slice(), text: b"index.html", edit d: d.as_mut_slice().take_mut(want.len))
	if op>=40: n=web_control_fragment(bits:, op: op-40, arg:, edit d: d.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and d.as_slice().eq_at(0,want)
'''
    rows=[json.loads(s) for file in ['hooks','probes'] for s in Path('oracle/'+file+'.jsonl').read_text().splitlines()]
    cases=[]
    for i, (op,bits,node,r,arg,want) in enumerate(rows):
        if op==50:
            cases.append(f'pub fn test_web_controls_flags_{i}() -> bool:\n\treturn web_control_row_flags(bits: {bits}, conditional: {arg})=={want}')
            continue
        if op==51:
            m=int(want[0])
            flag='true' if want[1]=='1' else 'false'
            cases.append(f'pub fn test_web_controls_fresh_{i}() -> bool:\n\treturn web_control_fresh(bits: {bits}, known: {arg}, mounted: {(m>>1)&1}, reader: {m>>2})=={flag}')
            continue
        if op==43:
            pending='&&!(n._offer&&!run)' if bits&(1<<25) else ''
            cases.append(f'''pub fn test_web_controls_repair_{i}() -> bool:
	var d: FixedArray[u8,64]=fixed_new()
	let n=web_control_repair(bits: {bits}, only: {arg}, pending: {literal(pending)}, edit d: d.as_mut_slice())
	return n=={len(want)} and d.as_slice().eq_at(0,{literal(want)})''')
        cases.append(f'pub fn test_web_controls_hook_{i}() -> bool:\n\treturn web_controls_expect(op: {op}, bits: {bits}, node: {node}, reader: {r}, arg: {arg}, want: {literal(want)})')
    return prelude+'\n'.join(cases)+'\n'

def words(ns):
    return 'b"'+''.join('\\x%02x'%b for n in ns for b in n.to_bytes(4,'little'))+'"'

def needs():
    cases=[]
    for i,line in enumerate(Path('oracle/needs.jsonl').read_text().splitlines()):
        _,doc,rows,masks,combined=json.loads(line)
        n=max(1,len(rows))
        expected=[(i%34+1) if combined&512 else 0,0,0,0,0,0]
        for site,part in enumerate(masks):
            if part:expected.extend([site,part,0,0,0])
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
	var image: FixedArray[u32,{len(expected)}]=fixed_new()
	let compact={words(expected)}
	if web_control_index(combined: as_u32(n), decision: {i%34+1}, masks: parts.as_slice().take({len(rows)}), edit data: image.as_mut_slice())!={len(expected)}: return false
	for j in 0..<{len(expected)}:
		if image[j]!=compact.read_u32_le(j*4): return false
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

def reports():
    def encoded(s):
        return 'b"'+''.join('\\x%02x'%b for b in s.encode())+'"'
    cases=[]
    for i,line in enumerate(Path('oracle/reports.jsonl').read_text().splitlines()):
        x,s,want=json.loads(line)
        cases.append(f'''pub fn test_web_controls_report_{i}() -> bool:
	facets fuel
	var rows: FixedArray[u32,{len(x)}]=fixed_new()
	var d: FixedArray[u8,{len(want.encode())}]=fixed_new()
	let data={words(x)}
	let text={encoded(s)}
	let want={encoded(want)}
	for j in 0..<{len(x)}: rows[j]=data.read_u32_le(j*4)
	let n=web_control_json(rows: rows.as_slice(), text:, edit d: d.as_mut_slice())
	return n==as_i64(want.len) and d.as_slice().eq_at(0,want)
''')
    return '\n'.join(cases)
