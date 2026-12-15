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
        else: raise ValueError(line)
    return code
