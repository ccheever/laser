def children(line):
    _,raw,*steps=line.split()
    method="new" if raw=="1" else "measured"
    s=f"""pub fn test_la_tree_{method}() -> bool:
	var start: FixedArray[u32, 5]=fixed_new()
	var walk: FixedArray[u32, 8]=fixed_new()
	var state: FixedArray[u64, 9]=fixed_new()
	var text: FixedArray[u8, 16385]=fixed_new()
	for i in 0..<16384:
		text[i]=32
	text[16384]=120
	if not la_box_children_{method}(edit walk: start.as_mut_slice(), index: 0, generation: 0): return false
	if not la_box_children_restarted(walk: start.as_slice(), edit other: walk.as_mut_slice(), index: 0, generation: 0): return false
	if la_box_children_has_raw_text(walk: walk.as_slice(), length: 1)!={str(raw=="1").lower()}: return false
"""
    for step in steps+["done"]:
        want={"done":100,"-":0}.get(step)
        if want is None:
            i,g=map(int,step.split(":"))
            want=i+10*(g>>31)
        s+=f"\tif la_tree_fixture_child(edit walk: walk.as_mut_slice(), edit state: state.as_mut_slice(), bytes: text.as_slice())!={want}: return false\n"
    return s+"\treturn true\n"

def order(n,digest):
    return f"""pub fn test_la_tree_order_{n}() -> bool:
	var nodes: FixedArray[u64, {24+(n+1)*56}]=fixed_new()
	var heap: FixedArray[u64, {n*6+64}]=fixed_new()
	return la_tree_order_trace(edit m: nodes.as_mut_slice(), edit h: heap.as_mut_slice(), n: {n})=={digest}
"""

def trace(line):
    s="""pub fn test_la_tree_trace() -> u32:
	var m: FixedArray[u64, 512]=fixed_new()
	var h: FixedArray[u64, 2048]=fixed_new()
	var c: FixedArray[u64, 64]=fixed_new()
	var seen: FixedArray[u64, 11]=fixed_new()
	let err=la_tree_trace(edit m: m.as_mut_slice(), edit h: h.as_mut_slice(), edit crossed: c.as_mut_slice(), edit seen: seen.as_mut_slice())
	if err!=0: return err
"""
    for i,x in enumerate(line.split()[1:]):
        s+=f"\tif seen[{i}]!={x}: return {i+10}\n"
    return s+"\treturn 0\n"

def lengths(line,i):
    kind,*vals=line.split()
    s=f"pub fn test_la_tree_length_{i}() -> bool:\n"
    if kind=="length":
        tag,w,has,b,px,f,lo,hi,exp,answer=vals
        s+=f"\tlet p=LaAuthoredPercentage(coeff_lo: {lo}, coeff_hi: {hi}, exponent: {exp})\n"
        s+=f"\treturn la_tree_fixture_length(tag: {tag}, word: {w}, definite: {str(has=='1').lower()}, basis: {b}, px: {px}, fraction: {f}, p:)=={answer}\n"
    else:
        mode,*words=vals
        for j,word in enumerate(words):
            s+=f"\tif la_tree_fixture_edge(i: {j}, signed: {str(mode=='1').lower()}, invalid: {str(word=='nan').lower()})!={4294967297 if word=='nan' else word}: return false\n"
        s+="\treturn true\n"
    return s

def undo(line):
    _,units,*values=line.split()
    s=f"""pub fn test_la_tree_undo_{units}() -> u32:
	var m: FixedArray[u64, 512]=fixed_new()
	var h: FixedArray[u64, 2048]=fixed_new()
	var c: FixedArray[u64, 64]=fixed_new()
	var dst: FixedArray[u8, 4096]=fixed_new()
	var seen: FixedArray[u32, 9]=fixed_new()
	let err=la_tree_fixture_undo(edit m: m.as_mut_slice(), edit h: h.as_mut_slice(), edit c: c.as_mut_slice(), edit dst: dst.as_mut_slice(), units: {units}, edit seen: seen.as_mut_slice())
	if err!=0: return err
"""
    for i,x in enumerate(values):
        s+=f"\tif seen[{i}]!={x}: return {i+10}\n"
    return s+"\treturn 0\n"

def state(line):
    _,answer,*values=line.split()
    assert len(values)==30
    s="""pub fn test_la_tree_debug_text() -> bool:
	facets fuel
	var fields: FixedArray[u64, 30]=fixed_new()
	var cursor: FixedArray[u32, 2]=fixed_new()
	var buf: FixedArray[u8, 80]=fixed_new()
	var tiny: FixedArray[u8, 8]=fixed_new()
	if la_tree_state_step(edit cursor: cursor.as_mut_slice(), edit dst: tiny.as_mut_slice(), count: 2, generation: 0, live: true, unsupported: 0, refusing: 0)!=255: return false
"""
    for i,x in enumerate(values):
        s+=f"\tfields[{i}]={x}\n"
    return s+"""	var hash: u64=0
	for k in 0..<18:
		let index=cursor[0]
		let op=la_tree_state_step(edit cursor: cursor.as_mut_slice(), edit dst: buf.as_mut_slice(), count: 2, generation: index, live: index==0, unsupported: 0, refusing: 0)
		let n=op>>8
		for i in 0..<n:
			hash=(hash*%65599)+%as_u64(buf[i])
		let tag=op&255
		if tag>16: return false
		if tag>=2:
			let at=(tag-2)*2
			hash=(hash*%fields[at])+%fields[at+1]
"""+f"\treturn hash=={answer}\n"

def admission(line):
    values=line.split()[1:]
    assert len(values)==105
    s="""pub fn test_la_tree_admission() -> u32:
	facets fuel
	var data: FixedArray[u32, 27]=fixed_new()
	var answers: FixedArray[u32, 105]=fixed_new()
"""
    for i,x in enumerate(values):
        if x!='0':
            s+=f"\tanswers[{i}]={x}\n"
    return s+"""	for d in 0..<3:
		data[0]=1+d
		if d==2: data[0]=14
		for i in 0..<7:
			for j in 0..<5:
				let at=d*35+i*5+j
				data[5+i]=j+1
				if la_tree_project_admission(data.as_slice())!=answers[at]: return 1+at
			data[5+i]=0
	return 0
"""

def state_values(line):
    values=line.split(" ",1)[1].split("|")
    pairs=[(2,[(4294967295,2147483647)]),(3,[None]),(4,[(4294967295,2147483647)]*2+[None]),
           (5,[2**64-1]),(6,[0]),(10,[0,64,None]),(11,[None]),(11,[0]),(11,[0x1af002]),(11,[0x9]),(11,[0x89abcdef]),
           (13,[2**32-1]),(16,[None]),(16,[2**32-1,0,None]),(3,[0])]
    s="""fn la_tree_fixture_compare_bytes(expected, actual: Slice[u8], edit pos: u32) -> bool:
	for x in 0..<actual.len:
		if pos>=expected.len or expected[pos]!=actual[x]: return false
		pos=pos+1
	return true

pub fn test_la_tree_state_values() -> u32:
	facets fuel
	var buf: FixedArray[u8, 80]=fixed_new()
	var pos: u32=0
	if la_tree_state_value(edit dst: buf.as_mut_slice().take_mut(79), tag: 11, first: true, present: true, value: 1, generation: 0)!=0: return 1
	if la_tree_state_value(edit dst: buf.as_mut_slice(), tag: 17, first: true, present: true, value: 1, generation: 0)!=0: return 2
"""
    assert len(pairs)==len(values)
    for i,((tag,args),want) in enumerate(zip(pairs,values)):
        s+=f'\tlet ref{i}=b"{want}"\n\tpos=0\n'
        for j,arg in enumerate(args):
            a,b=arg if isinstance(arg,tuple) else (arg or 0,0)
            s+=f"""	let n{i}_{j}=la_tree_state_value(edit dst: buf.as_mut_slice(), tag: {tag}, first: {str(j==0).lower()}, present: {str(arg is not None).lower()}, value: {a}, generation: {b})
	if not la_tree_fixture_compare_bytes(expected: ref{i}, actual: buf.as_slice().take(n{i}_{j}), edit pos:): return {i+3}
"""
        s+=f"\tif pos!=ref{i}.len: return {i+3}\n"
    return s+"\treturn 0\n"
