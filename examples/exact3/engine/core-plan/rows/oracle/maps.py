from pathlib import Path
import json,shutil,subprocess

def harvest(rust,work,run,mode):
    state=work/'state'
    state.mkdir(exist_ok=True)
    for name in ['index.rs','readers.rs']:
        shutil.copy(rust/'engine/core-plan/src/state/rows'/name,state)
    shutil.copy('oracle/maps.rs',work)
    cmd='cargo build --offline --locked --message-format=json -p exact-core-plan'.split()
    output=subprocess.check_output(cmd,cwd=rust,text=True)
    deps=set()
    extern={}
    for line in output.splitlines():
        obj=json.loads(line)
        if obj['reason']=='compiler-artifact':
            for file in obj['filenames']:
                if file.endswith(('.rlib','.so','.dylib')):
                    deps.add(str(Path(file).parent))
                    name=obj['target']['name']
                    if name in ['exact_core','exact_core_plan']:extern[name]=file
    assert len(extern)==2
    run(2,'rustc','--edition=2021','maps.rs',*['-Ldependency='+p for p in sorted(deps)],*[f'--extern={k}={v}' for k,v in extern.items()])
    output=run(2,'./maps')
    path=Path('oracle/maps.tsv')
    if mode=='harvest':path.write_text(output)
    assert output==path.read_text()
    return len(output.splitlines())

def suite(literal):
    s=Path('oracle/maps.lsrk').read_text()
    s+='''
pub fn test_cp_rows_maps() -> u32:
	facets no_gc, fuel
	var nodes: Arena[CoreOrderedNode]=arena_new(0)
	var store=CoreOrderedStore(free: 0, available: 0)
	var r=cp_rows_blank()
	var p=cp_rows_blank()
	var sr=cp_rows_blank()
	var sp=cp_rows_blank()
'''
    for i,line in enumerate(Path('oracle/maps.tsv').read_text().splitlines()):
        cell,key,value,pos,length,cells,ids=map(json.loads,line.split('\t'))
        if i%10==0:
            s+='\tsr=cp_rows_copy(root: r, edit nodes:)\n\tsp=cp_rows_copy(root: p, edit nodes:)\n'
        if i%10==9:
            for name in 'rp':
                s+=f'\tcp_rows_discard(edit root: {name}, edit store:, edit nodes:)\n\t{name}=s{name}\n\ts{name}=cp_rows_blank()\n'
        packed=[b for a in ids for b in [len(a),*a]]
        s+=f'\tif not cp_rows_check(edit root: r, edit store:, edit nodes:, cell: {cell}, key: {literal(key)}, value: {int(value!=0)}, position: {int(any(a==key for a in ids))}, length: {length}, cells: {literal(cells,4)}, ids: {literal(packed)}, count: {len(ids)}): return {3*i+1}\n'
        s+=f'\tif cp_rows_change(edit root: p, edit store:, edit nodes:, cell: 0, key: {literal(key)}, value: {value})!=0: return {3*i+2}\n'
        s+=f'\tif cp_rows_position(tree: p.tree, nodes:, cell: 0, key: {literal(key)})!={pos} or cp_rows_count(tree: p.tree, nodes:, cell: 0)!={length}: return {3*i+3}\n'
    for name in ['p','r','sp','sr']:
        s+=f'\tcp_rows_discard(edit root: {name}, edit store:, edit nodes:)\n'
    return s+'\tif store.available!=nodes.len: return 1000\n\treturn 0\n'
