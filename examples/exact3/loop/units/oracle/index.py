from pathlib import Path
import json
import struct
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','index_'+name+'.rs').read_text()+'\n' for name in names)


def trace(s):
    mark='        count_selection!(units.work.steps(1));'
    assert s.count(mark)==1
    s=s.replace(mark,mark+'''
        paths.visits+=1;
        let lo_before=paths.names.len();''')
    mark='        for child in self.children.values() {'
    s=s.replace(mark,'''        if let Some(name)=self.name {
            paths.trace.push((name,owner,declared,paths.names.len()!=lo_before));
        }
'''+mark)
    return s.replace("struct Paths<'a> {","""struct Paths<'a> {
    visits:u64,
    trace:Vec<(&'a str,Option<&'a str>,bool,bool)>,""")


def inject(s,adapt):
    a=s.index('        let mut prefixes = Prefix::default();')
    b=s.index('        let all = 0..paths.names.len();',a)
    body=s[a:b]
    for old,new in [
        ('let mut prefixes = Prefix::default();','let mut lo_keys=Vec::new();'),
        ('prefixes.at(&package.directory).owner = Some(name);',
         'lo_keys.push((package.directory.as_str(),Some(name.as_str())));'),
        ('prefixes.at(path).declared = true;', 'lo_keys.push((path.as_str(),None));')]:
        assert body.count(old)==1
        body=body.replace(old,new if adapt else old+'\n                '+new)
    if adapt:
        body=body[:body.index('        let mut paths = Paths::default();')]
        body+='        let mut paths = lo_index(self,&lo_keys);\n'
    else:
        body+='        lo_index_log(self,&lo_keys,&paths);\n'
    return s[:a]+body+s[b:]


def instrument(dest):
    p=dest/'loop/src/units/budget.rs'
    code=trace(inject(p.read_text(),False))
    p.write_text(code+'\n'+helper('data','sample','log'))


def adapter(dest):
    p=dest/'loop/src/units/budget.rs'
    s=inject(p.read_text(),True)
    a=s.index('#[derive(Default)]\nstruct Prefix')
    b=s.index('#[derive(Default)]\nstruct Paths',a)
    p.write_text(s[:a]+s[b:]+'\n'+helper('data','adapter'))


def generator(dest):
    p=dest/'loop/src/units/budget.rs'
    p.write_text(p.read_text()+'\n'+helper('data','sample','adapter','compare'))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=1
    calls=[]
    def pack(seq):
        return encode(struct.pack('<'+'Q'*len(seq),*seq))
    for line in rows:
        words,text,expected=json.loads(line)
        width=max(width,len(words))
        calls.append(f'lo_index_case(words: {pack(words)}, text: {encode(text.encode())}, expected: {pack(expected)})')
    header=f"""fn lo_index_case(words, text, expected: Slice[u8]) -> u32:
	facets no_gc, fuel
	var data: FixedArray[u64, {width}]=fixed_new()
	var actual: FixedArray[u64, {3+4*width}]=fixed_new()
	let n=words.len/8
	for i in 0..<n:
		data[i]=words.read_u64_le(i*8)
	let keys=data.as_slice().take(n)
	let size=3+4*n
	let small=lo_units_ranges(keys:, text:, edit cells: actual.as_mut_slice().take_mut(size-1))
	if small!=as_u64(size): return 1
	let exact=lo_units_ranges(keys:, text:, edit cells: actual.as_mut_slice().take_mut(size))
	if exact!=as_u64(size): return 2
	for i in 0..<expected.len/8:
		if actual[i]!=expected.read_u64_le(i*8): return 3
	return 0
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),8):
        tests.extend([f'pub fn test_lo_index_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+8],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','index_order','index_ranges'))
    changes={
        'order': ('if x[i]==47: return false','if x[i]==47: return true'),
        'duplicate': ('return left>right','return left<right'),
        'visits': ('var nodes: u64=1','var nodes: u64=2'),
        'control': ('if lo_units_control(path:): return false','if lo_units_control(path:): return true'),
        'partial': ('b"copied/"','b"copieD/"'),
        'depth': ('if n==0: return true','if n==0: return false'),
        'owner': ('owner=index+1','owner=index'),
        'inherited': ('flags=cells[parent+4]&5','flags=cells[parent+4]&4'),
        'excluded': ('if flags!=0 and', 'if flags==0 and'),
        'merge': ('cells[last+3]!=owner','cells[last+3]==owner'),
        'short': ('if size>as_u64(cells.len)', 'if size>=as_u64(cells.len)'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/index.js',path/'fault.wasm','oracle/index.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/index.js fault.wasm oracle/index.jsonl',
                refused=rejected)
