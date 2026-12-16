from pathlib import Path
import json
import struct
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','definition_'+name+'.rs').read_text()+'\n' for name in names)


def region(code):
    a=code.index('    if !measuring && unit.readings_ms')
    b=code.index('\n}',a)
    return a,b


def reference(code):
    a,b=region(code)
    body=code[a:b]
    for before,after in [
        ('crate::hourly::artifacts::Plan::key(t, None).is_none()', '!valid_tool'),
        ('!settings.hourly_builds.contains_key(&unit.check)', '!hourly_build'),
        ('crate::gate::build_command(&unit.check).as_deref() != Some(unit.check.as_str())', '!warm_match')]:
        assert body.count(before)==1
        body=body.replace(before,after)
    return '''fn lo_definition_reference(mut unit:Unit, flags:[bool;5])->Result<Unit,String>{
    let [has_requires,measuring,hourly_build,valid_tool,warm_match]=flags;
    let id=unit.id.clone();
'''+body+'\n}\n'


def instrument(tree,dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a,b=region(code)
    p.write_text(code[:a]+'''    let valid_tool=unit.tool_build.as_ref().is_some_and(|t|crate::hourly::artifacts::Plan::key(t,None).is_some());
    let warm_match=unit.warm && crate::gate::build_command(&unit.check).as_deref()==Some(unit.check.as_str());
    let data=lo_definition_data(&unit,has_requires,measuring,settings.hourly_builds.contains_key(&unit.check),valid_tool,warm_match);
    let result=(||{
'''+code[a:b]+'''
    })();
    lo_definition_log(&id,&data,&result);
    result'''+code[b:]+'\n'+helper('data','sample','log')+reference(code))


def adapter(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a,b=region(code)
    p.write_text(code[:a]+'    lo_definition_port(unit,has_requires,measuring,settings)'+code[b:]+'\n'+helper('data','adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    p.write_text(code+'\n'+helper('data','sample','adapter','compare')+reference(code))


def vectors(paths):
    rows = sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=state=out=1
    calls=[]
    def pack(items):
        return encode(struct.pack('<'+'Q'*len(items),*items))
    for line in rows:
        ident,info,readings,keys,(np,ne),text,paths,error=json.loads(line)
        words=info+readings+keys
        width=max(width,len(words))
        state=max(state,np)
        expected=(error or '').encode()
        out=max(out,len(expected))
        args=f'id: {encode(ident.encode())}, text: {encode(text.encode())}, raw: {pack(words)}, k: {5+len(readings)}, np: {np}, ne: {ne}'
        args+=f', ends: {pack([len(v.encode()) for v in paths or []])}, error: {encode(expected)}'
        calls.append(f'lo_definition_case({args})')
    header=f"""fn lo_definition_case(id,text,raw: Slice[u8], k,np,ne: u32, ends,error: Slice[u8]) -> bool:
	facets no_gc, fuel
	var data: FixedArray[u64, {width}]=fixed_new()
	var sizes: FixedArray[u32, {state}]=fixed_new()
	var dst: FixedArray[u8, {out}]=fixed_new()
	let count=raw.len/8
	for i in 0..<count:
		data[i]=raw.read_u64_le(i*8)
	let rows=data.as_slice().take(count)
	let info=rows.take(5)
	let readings=rows.take(k).tail(5)
	let keys=rows.tail(k)
	let words=keys.take(6)
	let paths=keys.tail(6).take(np)
	let exclusive=keys.tail(6+np).take(ne)
	let requires=keys.tail(6+np+ne)
	let value=lo_units_definition(info:, readings:, words:, paths:, exclusive:, requires:, text:, edit ends: sizes.as_mut_slice().take_mut(np))
	if value==0:
		if error.len!=0 or ends.len/8!=np: return false
		for i in 0..<np:
			if as_u64(sizes[i])!=ends.read_u64_le(i*8): return false
		return true
	if error.len==0: return false
	let code=as_u32(value)
	var key: u64=0
	if code==2:
		key=paths[as_u32(value>>32)-1]
	let path=text.tail(as_u32(key>>32)).take(as_u32(key))
	let n=lo_units_definition_message(code:, id:, path:, edit dst: dst.as_mut_slice().take_mut(error.len))
	return n==as_u64(error.len) and dst.as_slice().eq_at(0,error)
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),8):
        tests.extend([f'pub fn test_lo_definition_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+8],1):
            tests.append(f'\tif not {call}: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    sources=['catalog','resource_lines','diagnostic','escapes','command','definition_paths','definition','definition_message']
    parts=[Path(stem+'.lsrk').read_text() for stem in sources]
    parts[2]=parts[2][parts[2].index('// The table'):]
    parts[4]=parts[4][parts[4].index('// The caller'):parts[4].index('fn lo_units_allowed')]
    source='from "base.lsrk" import base_scalar, base_whitespace\n'+''.join(parts)
    changes={
        'path': ('path[0]==47','path[0]!=47'),
        'dot': ('path[1]==47','path[1]!=47'),
        'readings': ('measured==largest','measured!=largest'),
        'tool': ('word: b"cargo build "', 'word: b"cargo Build "'),
        'time': ('info[3]>=0x7ff0000000000000','info[3]>0x7ff0000000000000'),
        'warm': ('flags&16384)==0','flags&16384)!=0'),
        'format': ('word: b"cargo fmt --all -- --check"', 'word: b"cargo fmt --all --check"'),
        'budget': ('info[1]>60000','info[1]>=60000'),
        'diagnostic': ('c==10 or c==13','c==10 and c==13'),
        'exit': ('info[4]>255', 'info[4]>=255'),
        'short': ('ends.len<paths.len','ends.len<=paths.len'),
    }
    for i in range(1,23):
        changes['line_'+str(i)]=(f'if code=={i}:',f'if code=={i+30}:')
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/definition.js',path/'fault.wasm','oracle/definition.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/definition.js fault.wasm oracle/definition.jsonl',
                refused=rejected)
