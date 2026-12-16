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
	if eo_layout(schema)!={n}: return false
	if eo_position(schema)!={int.from_bytes(dst[12:16],"little") if int.from_bytes(schema[:4],"little")&4 else 0}: return false
	let size=eo_catalog(s: schema, app:, shape:, edit dst: dst.as_mut_slice())
	if size!={n}: return false
	for i in 0..<{n}:
		if dst[i]!=want.read_u32_le(i*4): return false
		dst[i]=0
	let written=eo_descriptor(s: schema, app:, edit dst: dst.as_mut_slice())
	if written!={n}: return false
	for i in 0..<{n}:
		if dst[i]!=want.read_u32_le(i*4): return false
	return true
'''
        elif tag=='bound':
            is_list,present,elem,shape,valid=x
            s+=f'\treturn eo_bound(list: {is_list}, has_elem: {present}, elem: {elem}, shape: {shape})=={valid}\n'
        elif tag=='identity':
            session,built,valid=x
            s+=f'\treturn eo_matches(session: {session}, built: {built})=={valid}\n'
        elif tag=='header':
            banned,header=x
            s+=f'\treturn eo_prohibited({literal(bytes.fromhex(header[1:]))})=={banned}\n'
        elif tag=='column':
            present,web=x
            s+=f'\treturn eo_web(dynamic: false, configured: {present})=={web}\n'
        elif tag=='clocks':
            wake,wall,elapsed,want,ops,resources=x
            buf=bytes.fromhex(resources[1:])
            s+='\tvar wall=false\n'
            while buf:
                n=int.from_bytes(buf[:4],'little')
                s+=f'\tif eo_wall({literal(buf[4:4+n])}): wall=true\n'
                buf=buf[4+n:]
            s+=f'\tlet elapsed=eo_elapsed({literal(bytes.fromhex(ops[1:]))})\n'
            s+=f'\treturn wall=={wall} and elapsed=={elapsed} and eo_clocks(wall:, elapsed:, wake: {wake})=={want}\n'
        elif tag=='boot':
            raw,start=x
            s+=f'\treturn f64_to_bits(eo_launch(f64_from_bits({raw})))=={start}\n'
        elif tag=='scroll':
            scroll,accepted,queued,want=x
            s+=f'\treturn eo_scroll(scroll: {scroll}, accepted: {accepted}, queued: {queued})=={want}\n'
        elif tag=='debt':
            was,taken,now=x
            s+=f'''	var pair: FixedArray[u64, 2]=fixed_new()
	pair[1]={int(was=='true')}
	if eo_debt(edit pair: pair.as_mut_slice(), action: 2, ticket: 0, due: false)!={taken}: return false
	return pair[1]=={int(now=='true')}
'''
        elif tag=='publish':
            accepted,restored=x
            s+=f'''	if eo_publish(phase: 0, present: true, accepted: false)!=1: return false
	if eo_publish(phase: 1, present: true, accepted: false)!=2: return false
'''
            if restored=='true':
                s+='\tif eo_publish(phase: 2, present: true, accepted: false)!=3: return false\n'
            s+=f'\treturn eo_publish(phase: 3, present: true, accepted: {accepted})=={4 if accepted=="true" else 6}\n'
        elif tag=='cursor':
            repeated,buf,needle=x
            s+=f'\treturn eo_cursor(log: {literal(bytes.fromhex(buf[1:]))}, token: {literal(bytes.fromhex(needle[1:]))})=={1 if repeated=="true" else 2}\n'
        elif tag=='row':
            shape,actual,version,ranked,answer,kinds,tags=x
            kinds,tags=bytes.fromhex(kinds[1:]),bytes.fromhex(tags[1:])
            s+=f'''	var converted: FixedArray[u8, {max(1,len(kinds))}]=fixed_new()
	let valid=eo_row(shape: {shape}, actual: {actual}, version: {version}, ranked: {ranked}, kinds: {literal(kinds)}, tags: {literal(tags)}, edit converted: converted.as_mut_slice())
	if valid!={answer}: return false
'''
            if answer=='true':
                want=bytes(t|(k&8) for t,k in zip(tags,kinds))
                s+=f'''	let want={literal(want)}
	for i in 0..<want.len:
		if want[i]!=converted[i]: return false
'''
            s+='\treturn true\n'
        elif tag in ('measure','window'):
            data=bytes.fromhex(x[-1].removeprefix('x'))
            n=len(data)//4
            s+=f'''	let buf={literal(data)}
	var words: FixedArray[u32, {max(1,n)}]=fixed_new()
	for i in 0..<{n}: words[i]=buf.read_u32_le(i*4)
'''
            if tag=='measure':
                offer,raw,size,width,_=x
                s+=f'\treturn eo_measure(sizes: words.as_slice().take({n}), offer: {offer}, raw: {raw})=={(int(width)<<32)|int(size)}\n'
            else:
                shape,slot,index,code,_=x
                s+=f'''	var code: FixedArray[u8, 6]=fixed_new()
	let want={literal(bytes.fromhex(code))}
	if eo_window(elems: words.as_slice().take({n}), shape: {shape}, slot: {slot}, edit code: code.as_mut_slice())!={index}: return false
	return code.as_slice().eq_at(0,want)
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
                size=max(1,n//2)
                want=int(x[2])+1 if int(x[2])<n//2 else (1<<63)|int(x[0])
                s+=f"""
	var keys: FixedArray[u64, {size}]=fixed_new()
	var heads: FixedArray[u32, {size}]=fixed_new()
	var links: FixedArray[u32, {size}]=fixed_new()
	for j in 0..<{n//2}:
		if eo_prepare(edit keys: keys.as_mut_slice(), edit heads: heads.as_mut_slice(), edit links: links.as_mut_slice(), count: j, offset: ids[2*j], size: ids[2*j+1])!=2: return false
	return eo_executable(keys: keys.as_slice(), heads: heads.as_slice(), links: links.as_slice(), offset: {x[0]}, size: {x[1]})=={want}
"""
            else:
                s+=f'\treturn eo_override(ids: {view}, slot: {x[0]})=={x[1]}\n'
        elif tag=='admit':
            kind,cap,answer,op,has,equal,want=x
            counter=7 if equal=='true' else 8
            s+=f'''	var book=EoDoor(issued: 0)
	var log: FixedArray[EoIssued, 1]=fixed_new()
	let t=eo_mint(edit book:, edit log: log.as_mut_slice(), page: 0, kind: {kind}, epoch: 3, counter: 7, read: 0)
	return eo_admit(log: log.as_slice(), ticket: t, owner: 1, kind: {cap}, answer: {answer}, has_op: {has}, epoch: 3, counter: {counter})=={want}
'''
        elif tag=='style':
            count,at,valid=x
            after=int(at)+1
            end=4294967299 if valid=='false' else (after+1 if after<int(count) else 4294967296)
            s+=f'''	if eo_style_host(dynamic: false, configured: false, sites: {count}, checked: {at}, ok: true)!={after}: return false
	return eo_style_host(dynamic: false, configured: false, sites: {count}, checked: {after}, ok: {valid})=={end}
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
