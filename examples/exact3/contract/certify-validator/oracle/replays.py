import json,sys,pathlib
from pathlib import Path
p=sys.argv[1]
def literal(b):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else ('\\"' if x==34 else '\\\\' if x==92 else f'\\x{x:02x}') for x in b)+'"'
src=Path(p+'.lsrk').read_text()
cases=list(zip(Path('cases.jsonl').read_bytes().splitlines(),map(json.loads,Path('answers.jsonl').read_bytes().splitlines()),strict=True))
def cells(x):
    if isinstance(x,list):return 5+sum(map(cells,x))
    if isinstance(x,str):return 5+len(x.encode(errors="surrogatepass"))
    if isinstance(x,bool) or x is None:return 5
    return 5+len(str(x))
for i,(line,answer) in enumerate(cases[:int(sys.argv[2])]):
    size=len(answer.encode()) if answer is not None else 0
    # Flatten pairs without building a dict. Duplicate keys still occupy
    # storage even in ignored fields. Preserve numeric lexemes such as -0.
    tree=json.loads(line,object_pairs_hook=lambda pairs:[x for pair in pairs for x in pair],
                    parse_float=str,parse_int=str)
    store=(cells(tree)+16)*3
    temp=1024
    src+=f'''
pub fn test_{p}_vector_{i}() -> bool:
	facets no_gc, fuel
	var s: FixedArray[u32, {store}]=fixed_new()
	var tmp: FixedArray[u8, {temp}]=fixed_new()
	var d: FixedArray[u8, {max(1,size)}]=fixed_new()
	let n={p}_run(t: {literal(line)}, edit s: s.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit d: d.as_mut_slice())
'''
    if answer is None:
        src+='\treturn n==0\n'
    else:
        src+=f'''	if n!={size+1}: return false
	let expected={literal(answer.encode())}
	for j in 0..<expected.len:
		if d.at(j)!=expected.at(j): return false
	return true
'''
Path('vectors.lsrk').write_text(src)
