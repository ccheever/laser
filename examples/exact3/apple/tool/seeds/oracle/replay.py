import ast, json
from pathlib import Path
from join import join

def lit(data):
    if isinstance(data,str):
        data=data.encode()
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in data)+'"'

def replay(w, vectors, small=False):
    join(w)
    files,*cases=map(json.loads,vectors.read_text().splitlines())
    tests=[]
    constants={}
    def view(s):
        if len(s)<48: return lit(s)
        if s not in constants: constants[s]=f'at_test_text_{len(constants)}'
        return constants[s]
    for i,(file,source,seed,err,result,*custom) in enumerate(cases):
        if small and len(source)>50 and file!='Head.swift': continue
        data='at_seeds_table' if not custom else lit(custom[0])
        size=max(len(source.encode()),len(result.encode()),1)+4096
        want=len(result.encode())+(int(err)<<32)
        func='at_seed_registry_apply_to_source(data: '+data+', ' if custom or i%2 else 'at_apply_to_source('
        tests.append(f'''
pub fn test_apply_{i}() -> bool:
	var dst: FixedArray[u8,{size}]=fixed_new()
	let n={func}file: {lit(file)}, source: {view(source)}, seed: {lit(seed or '')}, only: {str(seed is not None).lower()}, edit dst: dst.as_mut_slice())
	return n=={want} and dst.as_slice().eq_at(0,{view(result)})
''')
    tests.append(f'''
pub fn test_files() -> bool:
	var slots: FixedArray[u32,248]=fixed_new()
	if at_seed_registry_files(data: at_seeds_table, edit indices: slots.as_mut_slice().take_mut(247))!= -248: return false
	if at_seed_registry_files(data: at_seeds_table, edit indices: slots.as_mut_slice())!={len(files)}: return false
'''+''.join(f'\tif not at_seeds_equal(data: at_seeds_table, at: slots[{i}], s: {lit(file)}): return false\n' for i,file in enumerate(files))+'\treturn true\n')
    tests.append('''
pub fn test_registry() -> bool:
	var dst: FixedArray[u8,120922]=fixed_new()
	if at_registry(edit dst: dst.as_mut_slice().take_mut(120921))!= -120922: return false
	if at_registry(edit dst: dst.as_mut_slice())!=120922: return false
	if not dst.as_slice().eq_at(0,at_seeds_table): return false
	if not at_seed_registry_contains_seed(data: dst.as_slice(), seed: b"head-drops-title"): return false
	return not at_seed_registry_contains_seed(data: dst.as_slice(), seed: b"")
''')
    text=(w/'seeds.lsrk').read_text()
    text+=''.join(f'\nconst {name}: Slice[u8]={lit(s)}' for s,name in constants.items())
    return text+'\n'+''.join(tests)

if __name__=='__main__':
    from bootstrap import w
    import sys
    (w/'replay.lsrk').write_text(replay(w,w/'quick.jsonl','small' in sys.argv))
