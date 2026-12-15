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
