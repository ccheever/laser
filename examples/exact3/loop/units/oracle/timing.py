from pathlib import Path
import json
import struct
import fixture
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','timing_'+name+'.rs').read_text()+'\n' for name in names)


def instrument(dest):
    p=dest/'loop/src/units.rs'
    fixture.intercept(p,'check_timing_inputs','''    let r=stock_check_timing_inputs(unit);
    lo_time_log(unit,&r);
    r''')
    p.write_text(p.read_text()+'\n'+helper('data','sample','log'))


def adapter(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a=code.index('fn check_timing_inputs(')
    b=code.index('\n}',a)+2
    p.write_text(code[:a]+code[b:].replace('check_timing_inputs(&unit)?','lo_time(&unit)?')+'\n'+helper('data','adapter'))


def generator(dest):
    p=dest/'loop/src/units.rs'
    p.write_text(p.read_text()+'\n'+helper('data','sample','adapter','compare'))


def vectors(paths):
    lines=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=limit=capacity=1
    calls=[]
    def pack(seq):
        return encode(struct.pack('<'+'Q'*len(seq),*seq))
    for line in lines:
        ident,paths,cmds,text,n,answer=json.loads(line)
        words=paths+cmds
        error=(answer or '').encode()
        width=max(width,len(words))
        limit=max(limit,n)
        capacity=max(capacity,len(error))
        args=f'id: {encode(ident.encode())}, words: {pack(words)}, text: {encode(text.encode())}, expected: {encode(error)}, split: {len(paths)}, width: {n}'
        calls.append(f'lo_timing_case({args})')
    header=f"""fn lo_timing_case(id, words, text, expected: Slice[u8], split, width: u32) -> u32:
	facets no_gc, fuel
	var data: FixedArray[u64, {width}]=fixed_new()
	var scratch: FixedArray[u8, {limit}]=fixed_new()
	var message: FixedArray[u8, {capacity}]=fixed_new()
	let n=words.len/8
	for i in 0..<n:
		data[i]=words.read_u64_le(i*8)
	let paths=data.as_slice().take(split)
	let commands=data.as_slice().take(n).tail(split)
	if width!=0:
		let short=lo_units_timing_inputs(id:, paths:, commands:, text:, edit scratch: scratch.as_mut_slice().take_mut(width-1), edit dst: message.as_mut_slice())
		if short!=0xffffffffffffffff: return 1
	let exact=lo_units_timing_inputs(id:, paths:, commands:, text:, edit scratch: scratch.as_mut_slice().take_mut(width), edit dst: message.as_mut_slice().take_mut(expected.len))
	if exact!=as_u64(expected.len): return 2
	if not message.as_slice().eq_at(0,expected): return 3
	return 0
"""
    tests=[]
    assert lines
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_timing_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(lines),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','resource_lines','timing_paths','timing_words'))
    changes={
        'absolute': ('i==value.len or value[i]==47','i==value.len or value[i]!=47'),
        'comment': ('c==35 and not active','c==35 and active'),
        'normal': ('value[start]!=46','value[start]!=45',1),
        'literal': ('quote!=39 and c==92','quote==39 and c==92'),
        'double': ('quote==0 and (c==34','quote==0 and (c==33'),
        'unfinished': ('and not escaped: mask','and escaped: mask'),
        'filter': ('if not lo_units_mentions_time(command:)', 'if lo_units_mentions_time(command:)'),
        'exact': ('value: path, exact: true','value: path, exact: false'),
        'component': ('count>path.len-matched or not path.eq_at(matched,value.tail(start).take(count))', 'false'),
        'underscore': ('c!=96 and c!=92','c!=95 and c!=92'),
        'message': ('b" exactly in paths"', 'b" exactly in path"'),
        'short': ('if as_u32(key)>scratch.len', 'if as_u32(key)>=scratch.len'),
    }
    rejected=[]
    for label,(before,after,*count) in changes.items():
        assert source.count(before)==1 or count, label
        (path/'fault.lsrk').write_text(source.replace(before,after,1))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/timing.js',path/'fault.wasm','oracle/timing.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/timing.js fault.wasm oracle/timing.jsonl',
                refused=rejected)
