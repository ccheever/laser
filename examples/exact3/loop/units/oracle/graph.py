"""Capture the private package query in a disposable copy."""
from pathlib import Path
import json
import struct
from budget import encode
import fixture


def add(dest,*helpers):
    units=dest/'loop/src/units.rs'
    budget=dest/'loop/src/units/budget.rs'
    source=budget.read_text()
    assert source.count('fn lo_empty()')==1
    budget.write_text(source.replace('fn lo_empty()', 'pub(super) fn lo_empty()'))
    with units.open('a') as f:
        for name in ['data','sample',*helpers]:
            f.write('\n'+Path('oracle','graph_'+name+'.rs').read_text())


def instrument(dest):
    add(dest,'log')
    fixture.intercept(dest/'loop/src/units.rs','closure','''
        let cached=self.packages.get(name).is_some_and(|p|p.closure.get().is_some());
        let before=self.work.counts().dependency_edges;
        let result=self.stock_closure(name);
        if !cached {
            lo_graph_log(self,name,result,self.work.counts().dependency_edges-before);
        }
        result''')


def adapter(dest):
    add(dest,'adapter','contract')
    p=dest/'loop/src/units.rs'
    src=p.read_text()
    at=src.index('let mut seen = BTreeSet::new();',src.index('fn closure(&self'))
    end=src.index('\n            })',at)
    p.write_text(src[:at]+'''let (names,_edges)=LoGraph::new(self).reach(name);
                count_selection!(self.work.dependency_edges(_edges));
                names'''+src[end:])


def replay(paths):
    lines=sorted({s for p in paths for s in p.read_text().splitlines()})
    calls=[]
    size=limit=1
    def words(values):
        return encode(struct.pack('<'+'I'*len(values),*values))
    for line in lines:
        offsets,edges,root,visits,answer=json.loads(line)
        size=max(size,len(offsets))
        limit=max(limit,len(edges))
        calls.append(f'''pub fn test_lo_graph_{len(calls)}() -> u32:
\tfacets no_gc, fuel
\treturn lo_graph_case(starts: {words(offsets)}, arcs: {words(edges)}, root: {root}, visits: {visits}, answer: {words(answer)})
''')
    assert lines
    header=f"""fn lo_graph_case(starts, arcs: Slice[u8], root: u32, visits: u64, answer: Slice[u8]) -> u32:
	facets no_gc, fuel
	var offsets: FixedArray[u32, {size}]=fixed_new()
	var edges: FixedArray[u32, {limit}]=fixed_new()
	var state: FixedArray[u64, {2*size}]=fixed_new()
	let n=starts.len/4
	let m=arcs.len/4
	for i in 0..<n:
		offsets[i]=starts.read_u32_le(4*i)
	for i in 0..<m:
		edges[i]=arcs.read_u32_le(4*i)
	let short=lo_units_closure(offsets: offsets.as_slice().take(n), edges: edges.as_slice().take(m), root:, edit cells: state.as_mut_slice().take_mut(2*n-1))
	if short!=2*as_u64(n): return 5
	let need=lo_units_closure(offsets: offsets.as_slice().take(n), edges: edges.as_slice().take(m), root:, edit cells: state.as_mut_slice().take_mut(2*n))
	if need!=2*as_u64(n): return 1
	if state[0]!=as_u64(answer.len/4): return 2
	if state[1]!=visits: return 3
	for i in 0..<answer.len/4:
		if state[2+i]!=as_u64(answer.read_u32_le(4*i)): return 4
	return 0
"""
    return len(lines),header+'\n'.join(calls)


def faults(run,laser,path,src):
    changes={
        'absent': ('if root>=n: return need','if root>=n: return 0'),
        'short': ('if need>as_u64(cells.len)', 'if need>=as_u64(cells.len)'),
        'self': ('cells[stack]=as_u64(root)','cells[stack]=as_u64(root)\n\tcells[2+root]=1'),
        'edges': ('visits+=1','visits+=2'),
        'leaf': ('size+=1','size+=0'),
        'order': ('cells[2+count]=as_u64(i)','cells[2+count]=as_u64(n-i)'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert src.count(before)==1, label
        (path/'fault.lsrk').write_text(src.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/graph.js',path/'fault.wasm','oracle/graph.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/graph.js fault.wasm oracle/graph.jsonl',
                refused=rejected)
