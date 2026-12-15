from pathlib import Path
import json
import struct
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','projection_'+name+'.rs').read_text()+'\n' for name in names)


def region(code):
    a=code.index('        let mut lo_keys=Vec::new();')
    b=code.index('        let mut paths = lo_index(',a) if '        let mut paths = lo_index(' in code[a:] else code.index('        let mut paths = Paths::default();',a)
    return a,b


def instrument(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    a,b=region(code)
    code=code[:a]+'''        let lo_before=self.work.counts().path_checks;
'''+code[a:b]+'''        let lo_input=lo_projection_keys(self);
        let (lo_expected,lo_ordinals,lo_named)=lo_projection_reference(&lo_input);
        assert_eq!(lo_expected,self.work.counts().path_checks-lo_before);
        assert_eq!(lo_keys,lo_ordinals.into_iter().map(|j|lo_input[j]).collect::<Vec<_>>());
        assert_eq!(named.iter().copied().collect::<Vec<_>>(),lo_named.into_iter().map(|j|lo_input[j].0).collect::<Vec<_>>());
        lo_projection_log(self,&lo_input);
'''+code[b:]
    p.write_text(code+'\n'+helper('data','sample','log'))


def adapter(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    a,b=region(code)
    b=code.index('        lo_events(self,paths,all)',b)
    p.write_text(code[:a]+'''        let (paths,all)=lo_projection(self);
'''+code[b:]+'\n'+helper('data','adapter'))


def generator(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    contents=helper('adapter').split("fn lo_projection<'a>")[0]
    p.write_text(code+'\n'+contents+helper('sample','compare'))


def vectors(paths):
    rows = sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=1
    calls=[]
    def pack(items):
        return encode(struct.pack('<'+'Q'*len(items),*items))
    for line in rows:
        keys,text,(count,ordinary,named)=json.loads(line)
        width=max(width,len(keys))
        args=f'text: {encode(text.encode())}, raw: {pack(keys)}, checks: {count}, ordinary: {len(ordinary)}, order: {pack(ordinary+named)}'
        calls.append(f'lo_projection_case({args})')
    header=f"""fn lo_projection_case(text,raw: Slice[u8], checks: u64, ordinary: u32, order: Slice[u8]) -> bool:
	facets no_gc, fuel
	var data: FixedArray[u64, {width}]=fixed_new()
	var dst: FixedArray[u64, {3+width//2}]=fixed_new()
	let count=raw.len/8
	for i in 0..<count:
		data[i]=raw.read_u64_le(i*8)
	let need=count/2+3
	let size=lo_units_projection(keys: data.as_slice().take(count), text:, edit cells: dst.as_mut_slice().take_mut(need))
	if size!=as_u64(need) or dst[0]!=checks or dst[1]!=as_u64(ordinary): return false
	if dst[2]!=as_u64(order.len/8): return false
	for i in 0..<order.len/8:
		if dst[3+i]!=order.read_u64_le(8*i): return false
	return true
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_projection_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif not {call}: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','timing_paths','projection'))
    changes={
        'path': ('if path[j]==47: checks','if path[j]==46: checks'),
        'dot': ('directory or not lo_units_equal', 'directory or lo_units_equal'),
        'owner': ('if not directory: bits', 'if directory: bits'),
        'named': ('named[slot]==0', 'named[slot]!=0'),
        'count': ('cells[2]=as_u64(count)', 'cells[2]=0'),
        'size': ('need>as_u64(cells.len)', 'need>=as_u64(cells.len)'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/projection.js',path/'fault.wasm','oracle/projection.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/projection.js fault.wasm oracle/projection.jsonl',
                refused=rejected)
