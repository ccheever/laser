from pathlib import Path
def literal(h):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in [34,92] else f'\\x{b:02x}' for b in bytes.fromhex(h))+'"'

def vectors(stage):
    code=''
    for i,line in enumerate(Path('oracle/runtime.tsv').read_text().splitlines()):
        kind,*args=line.split(' ')
        stage[kind]=stage.get(kind,0)+1
        code+=f'pub fn test_web_windows_{kind}_{i}() -> bool:\n\tfacets fuel\n'
        if kind=='m':
            data,tag,a,b=args
            if int(tag):
                code+=f'''	var short: FixedArray[u64, 1]=fixed_new()
	if web_margin_parse(value: {literal(data)}, edit lengths: short.as_mut_slice())!= -1 or short[0]!=0: return false
'''
            code+=f'''	var dst: FixedArray[u64, 2]=fixed_new()
	let tag=web_margin_parse(value: {literal(data)}, edit lengths: dst.as_mut_slice())
	return tag=={tag} and dst[0]=={a} and dst[1]=={b}
'''
        elif kind=='r':
            flags,tag,a,b,h=args
            n=len(h)//2
            code+=f'''	var dst: FixedArray[u8, {n}]=fixed_new()
	let size=web_reach_runtime(options: {flags}, tag: {tag}, before: {a}, after: {b}, edit dst: dst.as_mut_slice())
	return size=={n} and dst.as_slice().eq_at(0,{literal(h)})
'''
        elif kind=='w':
            mask,opts,tag,a,b,h=args
            n=len(h)//2
            code+=f'''	var dst: FixedArray[u8, 65536]=fixed_new()
	let size=web_window_runtime(selection: {mask}, options: {opts}, tag: {tag}, before: {a}, after: {b}, edit dst: dst.as_mut_slice())
	return size=={n} and dst.as_slice().eq_at(0,{literal(h)})
'''
        elif kind=='t':
            opts,data,h=args
            code+=f'''	var dst: FixedArray[u8, 1024]=fixed_new()
	var detail: FixedArray[u32, 1]=fixed_new()
	var n=web_window_route_restore(s: {literal(data)}, opts: {opts}, edit detail: detail.as_mut_slice(), edit dst: dst.as_mut_slice())
	if n== -3: n=web_window_route_error(part: detail[0], edit dst: dst.as_mut_slice())
	return n=={len(h)//2} and dst.as_slice().eq_at(0,{literal(h)})
'''
        elif kind=='s':
            mask,tag,a,b=args[4:8]
            code+='\tvar state: FixedArray[u64, 4]=fixed_new()\n'
            for j,x in enumerate(args[:4]): code+=f'\tstate[{j}]={x}\n'
            merge=int(mask)&(1<<23)
            fn='web_window_merge' if merge else 'web_list_window_select'
            key='mask' if merge else 'window'
            code+=f'\tif not {fn}(edit state: state.as_mut_slice(), {key}: {mask}, tag: {tag}, before: {a}, after: {b}): return false\n'
            if not merge: code+=f'\tstate[0]=as_u64(web_window_include_lazy(mask: as_u32(state[0]), window: {mask}))\n'
            code+='\treturn '+' and '.join(f'state[{j}]=={x}' for j,x in enumerate(args[8:]))+'\n'
        else: raise ValueError(line)
    return code

def height(stage):
    import json
    fixture=json.loads(Path('oracle/height.json').read_text())
    k,d,m=fixture['config']
    x=fixture['displacement']
    code=''
    stage['spring_samples']=0
    for t,values in fixture['rows']:
        for v,y in zip(fixture['velocities'],values):
            i=stage['spring_samples']
            stage['spring_samples']+=1
            code+=f'''pub fn test_web_windows_sample_{i}() -> bool:
	facets fuel
	let diff=web_height_sample(k: {float(k)}, d: {float(d)}, m: {float(m)}, x: {float(x)}, v: {float(v)}, t: {float(t)})-({float(y)})
	return diff> -0.000000001 and diff<0.000000001
'''
    return code

def messages(text):
    import re,json
    lines=re.findall(r'^            ("[Hh]eight.*"),$',text,re.M)
    return json.dumps([json.loads(s) for s in lines],indent=2)+'\n'

def diagnostics(stage):
    import json
    messages=json.loads(Path('oracle/messages.json').read_text())
    statuses=[(10,'all'),(7,''),(9,''),(9,''),(5,''),(5,''),(4,''),(10,'all'),(11,'height')]
    assert len(messages)==len(statuses)
    stage['height_refusals']=len(messages)
    code=''
    for i,((status,field),s) in enumerate(zip(statuses,messages)):
        code+=f'''pub fn test_web_windows_refusal_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8, 256]=fixed_new()
	let n=web_height_message(code: {status}, detail: b"{field}", edit dst: dst.as_mut_slice())
	return n=={len(s.encode())} and dst.as_slice().eq_at(0,b{json.dumps(s)})
'''
    return code

def neutral_column(tree):
    import json
    schema=json.loads((tree/'kernel/tables/schema.json').read_text())
    entries=[['-exact-'+r[0],r[5]] for r in schema['metrics']
             if r[0].startswith('grouped-') and 'style' in r[1]]
    return json.dumps(entries,indent=2)+'\n'

def metrics(stage):
    import json,struct
    entries=json.loads(Path('oracle/metrics.json').read_text())
    stage['metrics']=len(entries)
    body=''
    for i,(key,value) in enumerate(entries):
        body+=f'''pub fn test_web_windows_metric_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8, 128]=fixed_new()
	var bits: FixedArray[u64, 2]=fixed_new()
	let size=web_grouped_metric(name: b"{key}", edit bits: bits.as_mut_slice(), edit dst: dst.as_mut_slice())
'''
        if isinstance(value,str):
            body+=f'\treturn bits[0]=={3 if value=="unset" else 2} and size=={len(value.encode())} and dst.as_slice().eq_at(0,b{json.dumps(value)})\n'
        else:
            payload=struct.unpack('<Q',struct.pack('<d',float(value)))[0]
            body+=f'\treturn bits[0]==1 and size==0 and bits[1]=={payload}\n'
    return body
