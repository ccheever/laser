from pathlib import Path
import json
import struct
from budget import encode


def instrument(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a=code.index('        let dead: Vec<_> = units')
    b=code.index('        if !dead.is_empty()',a)
    original=code[a:b]
    assert original.count("root.join(p).exists()")==1
    observed=original.replace('root.join(p).exists()','lo_observe_exists(root,p,&observed)')
    p.write_text(code[:a]+'''        let dead=lo_observe_triggers(root,&units);
'''+code[b:]+'''
fn lo_observe_triggers(root:&Path,units:&[Unit]) -> Vec<String> {
    let observed=std::cell::RefCell::new(Vec::new());
'''+observed+'''
    lo_trigger_log(units,observed.into_inner(),&dead);
    dead
}
'''+Path('oracle/trigger_log.rs').read_text())


def adapter(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a=code.index('        let dead: Vec<_> = units')
    b=code.index('        let mut inputs:',a)
    p.write_text(code[:a]+'''        lo_check_triggers(root,&units)?;
'''+code[b:]+'\n'+Path('oracle/trigger_adapter.rs').read_text())


def vectors(paths):
    # A JSON line can itself contain a Unicode line separator.
    lines=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    capacity=max_message=1
    cases=[]
    messages=set()
    stats=0
    for line in lines:
        rows,probes,errors=json.loads(line)
        calls=[]
        missing=[]
        payload=bytearray()
        for i,(ident,path) in enumerate(rows):
            data=path.encode()
            payload.extend(struct.pack('<I',len(data)))
            if path!='.':
                name,exists=probes[len(calls)]
                assert name==path
                calls.append(struct.pack('<III',len(payload),len(data),0 if exists else 2))
                if not exists:
                    expected=errors[len(missing)].encode()
                    max_message=max(max_message,len(expected))
                    messages.add((ident.encode(),data,expected))
                    missing.append(struct.pack('<I',i))
            payload.extend(data)
        assert len(probes)==len(calls) and len(errors)==len(missing)
        stats+=len(calls)
        capacity=max(capacity,len(payload))
        cases.append(f'''pub fn test_lo_trigger_{len(cases)}() -> u32:
\tfacets no_gc, fuel
\treturn lo_trigger_run(input: {encode(payload)}, calls: {encode(b''.join(calls))}, missing: {encode(b''.join(missing))})
''')
    for i,(ident,path,expected) in enumerate(sorted(messages)):
        cases.append(f'''pub fn test_lo_diagnostic_{i}() -> u32:
\tfacets no_gc, fuel
\treturn lo_trigger_render(id: {encode(ident)}, path: {encode(path)}, expected: {encode(expected)})
''')
    header=f"""fn lo_trigger_render(id, path, expected: Slice[u8]) -> u32:
	facets no_gc, fuel
	var dst: FixedArray[u8, {max_message}]=fixed_new()
	let n=expected.len
	let short=lo_units_trigger_message(id:, path:, edit dst: dst.as_mut_slice().take_mut(n-1))
	if short!=as_u64(n): return 1
	for i in 0..<n:
		if dst[i]!=0: return 2
	let full=lo_units_trigger_message(id:, path:, edit dst: dst.as_mut_slice().take_mut(n))
	if full!=as_u64(n): return 3
	if not dst.as_slice().eq_at(0, expected): return 4
	return 0

fn lo_trigger_run(input, calls, missing: Slice[u8]) -> u32:
	facets no_gc, fuel
	var state: FixedArray[u64, 18]=fixed_new()
	var reply: FixedArray[u64, 6]=fixed_new()
	var dst: FixedArray[u8, {capacity}]=fixed_new()
	var op=lo_units_trigger_step(action: 0, operation: 2, input:, edit state: state.as_mut_slice(), edit bytes: dst.as_mut_slice().take_mut(0), reply: reply.as_slice())
	if input.len!=0:
		if op!=1 or state[6]!=as_u64(input.len): return 1
		reply[0]=1
		reply[4]=1
		op=lo_units_trigger_step(action: 1, operation: 2, input:, edit state: state.as_mut_slice(), edit bytes: dst.as_mut_slice().take_mut(input.len), reply: reply.as_slice())
	for i in 0..<calls.len/12:
		let at=i*12
		if op!=6 or state[1]!=as_u64(i+2): return 2
		if state[7]!=as_u64(calls.read_u32_le(at)): return 3
		if state[8]!=as_u64(calls.read_u32_le(at+4)): return 4
		reply[0]=state[1]
		reply[2]=as_u64(calls.read_u32_le(at+8))
		op=lo_units_trigger_step(action: 1, operation: 2, input:, edit state: state.as_mut_slice(), edit bytes: dst.as_mut_slice().take_mut(input.len), reply: reply.as_slice())
	if op!=0 or state[12]!=as_u64(missing.len): return 5
	if state[13]!=as_u64(calls.len/12) or state[14]!=0: return 6
	if missing.len==0:
		if state[11]!=0 or state[15]!=0: return 7
	else:
		if state[11]!=1 or state[15]!=4: return 8
	if not dst.as_slice().eq_at(0, missing): return 9
	return 0
"""
    return dict(cases=len(lines),queries=stats,messages=len(messages)),header+'\n'.join(cases)


def generator(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a=code.index('        let dead: Vec<_> = units')
    b=code.index('        let mut inputs:',a)
    with p.open('a') as f:
        f.write('\nfn lo_trigger_reference(root:&Path,units:&[Unit])->Result<(),String>{\n'+
                code[a:b]+'    Ok(())\n}\n')
        for s in ['adapter','compare']:
            f.write('\n'+Path('oracle','trigger_'+s+'.rs').read_text())


def escape_table(run,path):
    exe=path/'escapes'
    run(['rustc','--edition','2021','-O','oracle/escapes.rs','-o',exe])
    spaces=path/'whitespace.bin'
    assert run([exe,spaces])==Path('escapes.lsrk').read_text()
    expected=0x110000-0x800
    count=int(run(['node','oracle/whitespace.js',path/'units.wasm',spaces]))
    assert count==expected
    return dict(command='rustc --edition 2021 -O oracle/escapes.rs -o escapes && ./escapes whitespace.bin',
                scalars=expected,whitespace=count,
                whitespace_command='node oracle/whitespace.js units.wasm whitespace.bin')


def faults(run,laser,path):
    changes={
        'dot': ('input[start]!=46', 'input[start]!=47'),
        'stat': ('op: 6, at: start', 'op: 5, at: start'),
        'charge': ('state[13]+=1','state[13]+=2'),
        'ordered': ('as_u32(state[17])-1','as_u32(state[17])-0'),
        'cancel': ('status: 2, error: 0','status: 1, error: 0'),
        'generation': ('state[3]!=reply[4]','state[3]==reply[4]'),
        'quote': ('if x==34 or','if x==35 or'),
        'hex': ('0123456789abcdef','0123456789abcdeF'),
        'explanation': ('correct or remove it','correct or remove It'),
        'invalid': ('if code==0xffffffff: return 0xffffffffffffffff','if code==0xffffffff: return 0'),
    }
    results=[]
    for label,(before,after) in changes.items():
        src=Path('triggers.lsrk').read_text()
        mode='step'
        if before not in src:
            mode='message'
            src=Path('diagnostic.lsrk').read_text()+Path('escapes.lsrk').read_text()
        assert src.count(before)==1, label
        (path/'fault.lsrk').write_text(src.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/triggers.js',path/'fault.wasm',mode,'oracle/triggers.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        results.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/triggers.js fault.wasm $MODE oracle/triggers.jsonl',
                refused=results)
