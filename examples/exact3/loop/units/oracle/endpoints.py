from pathlib import Path
import json
import struct
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','endpoints_'+name+'.rs').read_text()+'\n' for name in names)


def region(s):
    a=s.index('        let mut cases =\n            Cases { names: Vec::new(), events:')
    b=s.index('\n    }',a)
    return a,b


def reference(s,logging):
    a,b=region(s)
    body=s[a:b]
    if logging:
        body="""        let before=self.work.counts();
        let mut observed=vec![Vec::<u64>::new();self.units.len()];
        let mut kinds=vec![0u32;self.units.len()];
"""+body
        body=body.replace('            for path in &unit.paths {','''            kinds[i]=if workspace{1}else{2};
            for path in &unit.paths {''').replace('                    cases.add(span, i);','''                    observed[i].push(lo_event_key(span.start,span.end));
                    cases.add(span, i);''')
        body=body.replace('        cases.names = paths.names;', '''        let after=self.work.counts();
        lo_event_log(self,&paths,&all,&cases,observed,kinds,after.steps-before.steps,after.path_checks-before.path_checks);
        cases.names = paths.names;''')
    return """impl Units {
    fn lo_event_ref<'a>(&'a self,paths:Paths<'a>,all:Range<usize>)->Cases<'a>{
"""+body+'\n    }\n}\n'


def instrument(dest):
    p=dest/'loop/src/units/budget.rs'
    s=p.read_text()
    a,b=region(s)
    p.write_text(s[:a]+'        self.lo_event_ref(paths,all)'+s[b:]+'\n'+reference(s,True)+helper('data','sample','log'))


def adapter(dest):
    p=dest/'loop/src/units/budget.rs'
    s=p.read_text()
    a,b=region(s)
    s=s[:a]+'        lo_events(self,paths,all)'+s[b:]
    a=s.index("impl Cases<'_> {")
    b=s.index('\n}',a)+2
    p.write_text(s[:a]+s[b:]+'\n'+helper('data','adapter'))


def generator(dest):
    p=dest/'loop/src/units/budget.rs'
    s=p.read_text()
    p.write_text(s+'\n'+reference(s,False)+helper('data','sample','adapter','compare'))


def vectors(paths):
    lines=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=limit=1
    calls=[]
    def pack(seq):
        return encode(struct.pack('<'+'Q'*len(seq),*seq))
    for line in lines:
        all_count,count,rows,keys,owners,text,kinds,expected,events=json.loads(line)
        words=rows+keys+owners
        width=max(width,len(words))
        limit=max(limit,6+2*count+len(keys)+2*len(owners))
        args=f'ordinary: {all_count}, count: {count}, a: {len(rows)}, b: {len(keys)}, words: {pack(words)}, text: {encode(text.encode())}, kinds: {encode(bytes(kinds))}, expected: {pack(expected)}, events: {pack(events)}'
        calls.append(f'lo_event_case({args})')
    header=f"""fn lo_event_case(ordinary, count, a, b: u32, words, text, kinds, expected, events: Slice[u8]) -> u32:
	facets no_gc, fuel
	var data: FixedArray[u64, {width}]=fixed_new()
	var actual: FixedArray[u64, {limit}]=fixed_new()
	let n=words.len/8
	for i in 0..<n:
		data[i]=words.read_u64_le(i*8)
	let rows=data.as_slice().take(a)
	let paths=data.as_slice().tail(a).take(b)
	let owners=data.as_slice().take(n).tail(a+b)
	let offset=6+2*count
	let size=offset+b+2*owners.len
	for i in 0..<kinds.len:
		let key=rows[3*i+1]
		let names=paths.tail(as_u32(key>>32)).take(as_u32(key))
		if lo_units_event_kind(gate: as_u32(rows[3*i]), paths: names, text:)!=as_u32(kinds[i]): return 1
	let small=lo_units_endpoints(ordinary:, count:, rows:, paths:, owners:, text:, edit cells: actual.as_mut_slice().take_mut(size-1))
	if small!=as_u64(size): return 2
	let exact=lo_units_endpoints(ordinary:, count:, rows:, paths:, owners:, text:, edit cells: actual.as_mut_slice().take_mut(size))
	if exact!=as_u64(size): return 3
	for i in 0..<expected.len/8:
		if actual[i]!=expected.read_u64_le(i*8): return 4
	for i in 0..<events.len/8:
		if actual[i+offset]!=events.read_u64_le(i*8): return 5
	return 0
"""
    tests=[]
    assert lines
    for i in range(0,len(calls),8):
        tests.extend([f'pub fn test_lo_events_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+8],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(lines),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','endpoints'))
    changes={
        'gate': ('if not lo_units_gate(setting: gate)', 'if lo_units_gate(setting: gate)'),
        'workspace': ('==46: return 1','==46: return 2'),
        'timing': ('b"loop/src/hourly/recorded.jsonl"', 'b"loop/src/hourly/Recorded.jsonl"'),
        'empty': ('if start>=end: return','if start>end: return'),
        'enter': ('as_u64(row)*2+1','as_u64(row)*2+0'),
        'leave': ('as_u64(row)*2\n','as_u64(row)*2+1\n'),
        'steps': ('cells[0]+=as_u64(owners.len)','cells[0]+=as_u64(owners.len)+1'),
        'checks': ('cells[1]+=as_u64(paths.len/2)','cells[1]+=as_u64(paths.len/2)+1'),
        'ordinary': ('span: as_u64(ordinary)','span: as_u64(count)'),
        'short': ('if size>as_u64(cells.len)', 'if size>=as_u64(cells.len)'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/endpoints.js',path/'fault.wasm','oracle/endpoints.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/endpoints.js fault.wasm oracle/endpoints.jsonl',
                refused=rejected)
