from pathlib import Path
import fixture


def add(dest,*helpers):
    p=dest/'loop/src/units.rs'
    with p.open('a') as f:
        for name in ('data','sample',*helpers):
            f.write('\n'+Path('oracle','resource_'+name+'.rs').read_text())


def instrument(dest):
    add(dest,'log')
    fixture.intercept(dest/'loop/src/units.rs','validate_product_resources','''
    let result=stock_validate_product_resources(units,simulator_limit);
    lo_resource_log(units,simulator_limit,&result);
    result''')


def vectors(paths):
    import json
    import struct
    from budget import encode
    lines=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    sizes=[1,1,1,1]
    cases=[]
    def pack(values,kind='Q'):
        return encode(struct.pack('<'+kind*len(values),*values))
    for line in lines:
        packet,limit,error=json.loads(line)
        rows=packet['rows']
        names=packet['names']
        members=packet['members']
        text=bytearray(packet['text'].encode())
        ids=[]
        for ident in packet['ids']:
            ident=ident.encode()
            ids.append(len(text)<<32|len(ident))
            text.extend(ident)
        expected=(error or '').encode()
        sizes=[max(a,b) for a,b in zip(sizes,map(len,[rows,names,members,expected]))]
        cases.append(f'''pub fn test_lo_product_{len(cases)}() -> u32:
\tfacets no_gc, fuel
\treturn lo_product_case(data: {pack(rows)}, keys: {pack(names)}, refs: {pack(members,"I")}, ids: {pack(ids)}, text: {encode(text)}, limit: {limit}, expected: {encode(expected)})
''')
    assert lines
    header=f"""fn lo_product_case(data, keys, refs, ids, text: Slice[u8], limit: u64, expected: Slice[u8]) -> u32:
	facets no_gc, fuel
	var rows: FixedArray[u64, {sizes[0]}]=fixed_new()
	var names: FixedArray[u64, {sizes[1]}]=fixed_new()
	var members: FixedArray[u32, {sizes[2]}]=fixed_new()
	var state: FixedArray[u32, {3+sizes[1]}]=fixed_new()
	var bytes: FixedArray[u8, {sizes[3]}]=fixed_new()
	let n=data.len/8
	let k=keys.len/8
	let m=refs.len/4
	for i in 0..<n:
		rows[i]=data.read_u64_le(i*8)
	for i in 0..<k:
		names[i]=keys.read_u64_le(i*8)
	for i in 0..<m:
		members[i]=refs.read_u32_le(i*4)
	let left=rows.as_slice().take(n)
	let labels=names.as_slice().take(k)
	let index=members.as_slice().take(m)
	let short=lo_units_resources(rows: left, names: labels, members: index, text:, limit:, edit state: state.as_mut_slice().take_mut(2+k))
	if short!=6: return 1
	let code=lo_units_resources(rows: left, names: labels, members: index, text:, limit:, edit state: state.as_mut_slice().take_mut(3+k))
	if expected.len==0:
		if code!=0: return 2
		return 0
	if code==0 or code>5: return 3
	if code<=2 and state[1]!=0xffffffff: return 6
	if code<=3 and state[2]!=0xffffffff: return 7
	let id=ids.read_u64_le(state[0]*8)
	var name: u64=0
	var pub_id: u64=0
	if state[1]!=0xffffffff: name=names[state[1]]
	if state[2]!=0xffffffff: pub_id=ids.read_u64_le(state[2]*8)
	let row=text.tail(as_u32(id>>32)).take(as_u32(id))
	let label=text.tail(as_u32(name>>32)).take(as_u32(name))
	let owner=text.tail(as_u32(pub_id>>32)).take(as_u32(pub_id))
	let written=lo_units_resource_message(reason: code, id: row, name: label, publisher: owner, edit dst: bytes.as_mut_slice().take_mut(expected.len))
	if written!=as_u64(expected.len): return 4
	if not bytes.as_slice().eq_at(0, expected): return 5
	return 0
"""
    return len(lines),header+'\n'.join(cases)


def adapter(dest):
    add(dest,'adapter')
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    start=code.index('    let mut publishers = BTreeMap::new();',code.index('fn validate_product_resources'))
    end=code.index('\n}',start)
    p.write_text(code[:start]+'    lo_products(units,simulator_limit)'+code[end:])


def faults(run,laser,path):
    changes={
        'limit': ('slots>limit','slots>=limit'),
        'simulator': ('b"simulator"','b"Simulator"'),
        'first_pass': ('if lo_units_gate(setting:', 'if not lo_units_gate(setting:'),
        'cache': ('b"cache:"','b"Cache:"'),
        'prepare': ('rows[at+4]!=0','rows[at+4]==0'),
        'key': ('if rows[at+6]==0','if rows[at+6]!=0'),
        'duplicate': ('or state[3+name]!=0xffffffff','or state[3+name]==0xffffffff'),
        'host': ('))!=host: return 4', '))==host: return 4'),
        'reader': ('if lo_units_resource_has(members:', 'if not lo_units_resource_has(members:'),
        'daily': ('rows[at+8]==0', 'rows[at+8]!=0'),
        'publication': ('declare the publisher hourly','declare the publisher daily'),
        'cause': ('prebuilt caches require','prebuilt caches permit'),
    }
    src=''.join(Path(name+'.lsrk').read_text() for name in ['catalog','resources','resource_lines'])
    refused=[]
    for label,(before,after) in changes.items():
        assert src.count(before)==1, label
        (path/'fault.lsrk').write_text(src.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/resources.js',path/'fault.wasm','oracle/resources.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        refused.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/resources.js fault.wasm oracle/resources.jsonl',
                refused=refused)
