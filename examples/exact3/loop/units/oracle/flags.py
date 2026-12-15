from pathlib import Path


def source(dest):
    return dest/'loop/src/units/table_checks.rs'


def helper(name):
    return Path('oracle','flag_'+name+'.rs').read_text()+'\n'


def instrument(dest):
    p=source(dest)
    code=p.read_text()
    i=code.index('fn flags(')
    j=code.index('{',i)
    p.write_text(code[:j]+'''{
    let mut seen=Vec::new();
    let answer=stock_flags(words,switches,values,|v|{seen.push(v.to_string());positional(v)},kind);
    lo_flags_log(kind,words,&seen,&answer);
    answer
}

'''+code[i:].replace('fn flags(', 'fn stock_flags(',1)+'\n'+helper('data')+helper('log'))


def vectors(paths):
    import json
    import struct
    from budget import encode
    cases=sorted({line for p in paths for line in p.read_text().splitlines()})
    assert cases
    width=limit=1
    calls=[]
    for line in cases:
        kind,keys,text,visits,message=map(json.loads,line.split('\t'))
        width=max(width,len(keys))
        limit=max(limit,len(message))
        slots=struct.pack('<'+'Q'*len(keys),*keys)
        calls.append(f'lo_flag_case(kind: {kind}, slots: {encode(slots)}, text: {encode(bytes(text))}, visits: {encode(bytes(visits))}, expected: {encode(bytes(message))})')
    header=f"""fn lo_flag_case(kind: u32, slots, text, visits, expected: Slice[u8]) -> u32:
	facets no_gc, fuel
	var words: FixedArray[u64, {width}]=fixed_new()
	var state: FixedArray[u32, {2+width}]=fixed_new()
	var dst: FixedArray[u8, {limit}]=fixed_new()
	let n=slots.len/8
	for i in 0..<n:
		words[i]=slots.read_u64_le(i*8)
	let short=lo_units_flags(kind:, words: words.as_slice().take(n), text:, edit state: state.as_mut_slice().take_mut(1+n))
	if short!=4: return 1
	let code=lo_units_flags(kind:, words: words.as_slice().take(n), text:, edit state: state.as_mut_slice().take_mut(2+n))
	var cursor: u32=0
	let count=state[1]
	if count>n: return 2
	for i in 0..<count:
		let at=state[2+i]
		if at>=n or cursor>visits.len or visits.len-cursor<4: return 3
		let size=visits.read_u32_le(cursor)
		cursor+=4
		let key=words[at]
		if size!=as_u32(key): return 4
		if not visits.eq_at(cursor,text.tail(as_u32(key>>32)).take(size)): return 5
		cursor+=size
	if cursor!=visits.len: return 6
	if expected.len==0:
		if code!=0 or state[0]!=0xffffffff: return 7
		return 0
	if (code!=1 and code!=2) or state[0]>=n: return 8
	let key=words[state[0]]
	let word=text.tail(as_u32(key>>32)).take(as_u32(key))
	let bytes=lo_units_flag_message(kind:, status: code, word:, edit dst: dst.as_mut_slice().take_mut(expected.len))
	if bytes!=as_u64(expected.len): return 9
	if not dst.as_slice().eq_at(0,expected): return 10
	return 0
"""
    tests=[]
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_flags_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(cases),header+'\n'.join(tests)+'\n'


def adapter(dest):
    p=source(dest)
    code=p.read_text()
    i=code.index('fn flags(')
    a=code.index('{',i)
    b=code.index('\n}',a)
    p.write_text(code[:a]+'''{
    let _=(switches,values);
    lo_flags_port(words,positional,kind)'''+code[b:]+'\n'+helper('data')+helper('adapter'))


def generator(dest):
    with source(dest).open('a') as f:
        f.write('\n'+helper('data')+helper('adapter')+helper('compare'))


def faults(run,laser,path):
    changes={
        'inline': ('if word[end]==61:', 'if word[end]==62:'),
        'domain': ('if kind==2:\n\t\tif lo_units_equal', 'if kind==3:\n\t\tif lo_units_equal'),
        'cargo': ('b"--locked"','b"--LOCKED"'),
        'harness': ('b"--include-ignored"', 'b"--include-ignore"'),
        'bun': ('b"--test-name-pattern"', 'b"--test-name-patterN"'),
        'blank': ('if value.len==0 or', 'if value.len<=1 or'),
        'profile': ('word: b"dev"', 'word: b"DEV"'),
        'position': ('state[2+state[1]]=i','state[2+state[1]]=0'),
        'incomplete': ('if pending!=0: return 1', 'if pending==0: return 1'),
        'message': ('blocking Cargo commands allow only', 'blocking Cargo commands never allow'),
    }
    src=''.join(Path(name+'.lsrk').read_text() for name in ['catalog','resource_lines','flags'])
    results=[]
    for label,(before,after) in changes.items():
        assert src.count(before)==1, label
        (path/'fault.lsrk').write_text(src.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/flags.js',path/'fault.wasm','oracle/flags.tsv'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        results.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/flags.js fault.wasm oracle/flags.tsv',
                refused=results)
