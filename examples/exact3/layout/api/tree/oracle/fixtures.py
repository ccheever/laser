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
