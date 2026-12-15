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
        elif tag=='inexact':
            n,expected=x
            if n=='-9223372036854775808': n='-9223372036854775807-1'
            s+=f'\treturn eo_inexact({n})=={expected}\n'
        elif tag in ('arg','override'):
            extra=3 if tag=='arg' else 2
            if tag=='override' and len(x)==3: x[1],x[2]=x[2],x[1]
            buf=bytes.fromhex(x[extra]) if len(x)>extra else b''
            n=len(buf)//4
            s+=f'\tvar ids: FixedArray[u32, {max(1,n)}]=fixed_new()\n'
            for j in range(n):
                s+=f'\tids[{j}]={int.from_bytes(buf[j*4:j*4+4],"little")}\n'
            view=f'ids.as_slice().take({n})'
            if tag=='arg':
                s+=f'\treturn eo_argument(pairs: {view}, offset: {x[0]}, size: {x[1]})=={x[2]}\n'
            else:
                s+=f'\treturn eo_override(ids: {view}, slot: {x[0]})=={x[1]}\n'
        elif tag=='admit':
            kind,cap,answer,op,has,equal,want=x
            counter=7 if equal=='true' else 8
            s+=f'''	var log: FixedArray[u64, 6]=fixed_new()
	let t=eo_mint(edit log: log.as_mut_slice(), kind: {kind}, epoch: 3, counter: 7, read: 0)
	return eo_admit(log: log.as_slice(), ticket: t, owner: 1, kind: {cap}, answer: {answer}, has_op: {has}, epoch: 3, counter: {counter})=={want}
'''
        elif tag=='style':
            count,at,valid=x
            after=int(at)+1
            end=0xfffffffe if valid=='false' else (after+1 if after<int(count) else 0)
            s+=f'''	if eo_styled(dynamic: false, sites: {count}, checked: {at}, ok: true)!={after}: return false
	return eo_styled(dynamic: false, sites: {count}, checked: {after}, ok: {valid})=={end}
'''
        elif tag=='typing':
            count,drained=x
            s+=f'''	var step: u32=0
	for j in 0..<{drained}:
		step=eo_development(op: 1, prev: step, queued: {count}-j, accepted: true)
		if step!=1: return false
	return eo_development(op: 1, prev: step, queued: 0, accepted: true)==2
'''
        elif tag=='ack':
            closed,commit,have,load,more,value,number,last,want=x
            s+=f'''	var state: FixedArray[u64, 13]=fixed_new()
	state[6]={int(closed=='true')}
	state[7]={int(have=='true')}
	state[8]={load}
	state[9]={int(more=='true')}
	state[10]={commit}
	return eo_page(edit state: state.as_mut_slice(), event: 6, value: {value}, number: {number}, final_page: {last})=={want}
'''
        else: raise ValueError(line)
        result+=s
    return result
