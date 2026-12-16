import shutil
from group_runner import rustc,run,oracle,rust,work

def entry(replay,vectors):
    src=(rust/'contract/cli/src/snapshot/entry.rs').read_text()
    start=src.index('    let mut reached =')
    body=src[start:src.index('    file.components.retain',start)]
    (work/'reach.rs').write_text('fn reachable(file:&File,root:&contract_syntax::Component)->HashSet<String>{\n'+body+'reached\n}\n')
    shutil.copyfile(oracle/'adapter/entry.rs',work/'entry_adapter.rs')
    shutil.copyfile(oracle/'entry.rs',work/'entry.rs')
    rustc('entry','graphs',deps=('contract_syntax',))
    data=run(2,'graphs',['./graphs'])
    vectors('entry/graphs',data)
    program='from "entry.lsrk" import cli_snapshot_components\n'
    for i,line in enumerate(data.splitlines()):
        raw,want=line.split('\t')
        edges=raw.split(',') if raw else []
        n=len(want)
        program+=f"""
pub fn test_cli_graph_{i}() -> bool:
	var edges: FixedArray[u32, {max(1,len(edges))}]=fixed_new()
	var reached: FixedArray[u8, {n}]=fixed_new()
	for j in 0..<{n}:
		reached[j]=9
"""
        for j,x in enumerate(edges):
            if int(x): program+=f'\tedges[{j}]={x}\n'
        program+=f"""	if not cli_snapshot_components(root: 0, edges: edges.as_slice().take({len(edges)}), edit reached: reached.as_mut_slice()): return false
	let want=b"{want}"
	for j in 0..<{n}:
		if reached[j]+48!=want[j]: return false
	return true
"""
    program+="""
pub fn test_cli_graph_refuses() -> bool:
	var edges: FixedArray[u32, 2]=fixed_new()
	var reached: FixedArray[u8, 2]=fixed_new()
	reached[0]=7
	if cli_snapshot_components(root: 2, edges: edges.as_slice(), edit reached: reached.as_mut_slice()): return false
	if cli_snapshot_components(root: 1, edges: edges.as_slice().take(1), edit reached: reached.as_mut_slice()): return false
	edges[1]=2
	if cli_snapshot_components(root: 1, edges: edges.as_slice(), edit reached: reached.as_mut_slice()): return false
	if reached[0]!=7: return false
	edges[1]=1
	if not cli_snapshot_components(root: 1, edges: edges.as_slice(), edit reached: reached.as_mut_slice()): return false
	return reached[0]==0 and reached[1]==1
"""
    replay('entry',program)
