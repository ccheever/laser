def literal(b):
    return 'b"'+''.join(f'\\x{n:02x}' for n in b)+'"'

def generate(trace, which=None):
    result=''
    for i,line in enumerate(trace.splitlines()):
        tag,*x=line.split()
        if which and tag not in which:continue
        s=f'\n@export_abi\npub fn test_eo_{tag}_{i}() -> bool:\n'
        if tag=='catalog':
            schema,app,dst=map(bytes.fromhex,x)
            n=len(dst)//4
            s+=f'''	let schema={literal(schema)}
	let app={literal(app)}
	let want={literal(dst)}
	var dst: FixedArray[u32, {n}]=fixed_new()
	let shape=eo_shape_id(schema)
	if shape!=want.read_u32_le(4): return false
	let size=eo_catalog(s: schema, app:, shape:, edit dst: dst.as_mut_slice())
	if size!={n}: return false
	for i in 0..<{n}:
		if dst[i]!=want.read_u32_le(i*4): return false
	return true
'''
        elif tag=='sets':
            events,reads,placed=x
            b=bytes.fromhex(events)
            n=len(b)//6
            s+=f'''	let events={literal(b)}
	var offsets: FixedArray[u32, {n}]=fixed_new()
	var sets: FixedArray[u8, {n}]=fixed_new()
	var table: FixedArray[u32, {2*n+1}]=fixed_new()
	var first: FixedArray[u32, {n}]=fixed_new()
	for j in 0..<{n}:
		offsets[j]=events.read_u32_le(j*6)
		sets[j]=events[j*6+4]
	let reads=eo_set_places(offsets: offsets.as_slice(), sets: sets.as_slice(), edit table: table.as_mut_slice(), edit first: first.as_mut_slice())
	if reads!={reads}: return false
	var got: u32=0
	for j in 0..<{n}:
		if (first[j]==0)!=(sets[j]==0): return false
		if first[j]!=0:
			let k=first[j]-1
			if k>j or offsets[k]!=offsets[j] or sets[k]==0: return false
			if events[k*6+5]!=events[j*6+5]: return false
			got+=as_u32(events[k*6+5])
	return got=={placed}
'''
        elif tag=='links':
            f,l,a,ok=x
            s+=f'\treturn eo_for_admitted_plan({f})=={a} and eo_select(facts: {f}, links: {l})=={ok}\n'
        elif tag=='turn':
            d,a,r,w,ok,write=x
            flags=int(ok=='true')+2*int(write=='true')
            s+=f'\treturn eo_turn(delivery: {d}, accepted: {a}, refused: {r}, writes: {w})=={flags}\n'
        elif tag=='next':
            n,m,more,seen,answer=x
            s+=f'\treturn eo_next(number: {n}, limit: {m}, more: {more}, repeated: {seen})=={answer}\n'
        else: raise ValueError(line)
        result+=s
    return result
