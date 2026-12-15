"""Unit declaration decoding: Rust parse_unit against lo_units_decode."""
from pathlib import Path
import json

HEAD = 'fn parse_unit(file: &str, text: &str) -> Result<(Unit, bool), String> {'


def helper(*names):
    return ''.join(Path('oracle', 'decode_'+name+'.rs').read_text()+'\n' for name in names)


def instrument(dest):
    p = dest/'loop/src/units.rs'
    s = p.read_text()
    assert s.count(HEAD) == 1
    s = s.replace(HEAD, '''fn parse_unit(file: &str, text: &str) -> Result<(Unit, bool), String> {
    let result = lo_stock_parse_unit(file, text);
    lo_decode_log(file, text, &result);
    result
}

fn lo_stock_parse_unit(file: &str, text: &str) -> Result<(Unit, bool), String> {''')
    p.write_text(s+'\n'+helper('sample', 'log'))


def adapter(dest):
    p = dest/'loop/src/units.rs'
    s = p.read_text()
    assert s.count(HEAD) == 1
    start = s.index(HEAD)+len(HEAD)
    end = s.index('\n}\n', start)
    p.write_text(s[:start]+'\n    lo_decode_port(file, text)'+s[end:]+'\n'+helper('adapter'))


def generator(dest):
    p = dest/'loop/src/units.rs'
    p.write_text(p.read_text()+'\n'+helper('log', 'sample', 'adapter', 'compare'))


# Canonical text for one decoded unit, shared by the K test renderer.
def canonical(value):
    if 'error' in value:
        return value['error'].encode()
    out = bytearray(b'F'+bytes(48+int(v) for v in value['flags'])+b'\n')
    def string(i, v):
        b = v.encode()
        out.extend(f'{i}:{len(b)}:'.encode()+b+b'\n')
    def number(i, v):
        out.extend(f'{i}#{v}\n'.encode())
    order = ['check','prepare','build_prepare','tool_build','hourly_seconds','budget_ms','linux_budget_ms',
             'measured_ms','readings_ms','max_format_files','platform','publishes','simulator_slots','builds',
             'gate','unavailable_exit','awaited',None,None,'package','exclusive','prebuilt','paths','requires']
    for i, key in enumerate(order, 2):
        if key is None:
            continue
        v = value[key]
        if key in ('exclusive','prebuilt','paths','requires'):
            out.extend(f'{i}[{len(v)}\n'.encode())
            for item in v:
                string(i, item)
        elif v is None:
            continue
        elif key == 'readings_ms':
            out.extend(f'{i}[{len(v)}\n'.encode())
            for item in v:
                number(i, item)
        elif key == 'awaited':
            string(18, v[0])
            string(19, v[1])
            if v[2] is not None:
                string(20, v[2])
        elif key == 'platform':
            number(i, 0 if v == 'linux' else 1)
        elif key == 'gate':
            number(i, int(v))
        elif key == 'unavailable_exit':
            number(i, int(v) & 0xffffffffffffffff)
        elif isinstance(v, str) and key in ('check','prepare','build_prepare','tool_build','publishes','builds','package'):
            string(i, v)
        else:
            number(i, v)
    return bytes(out)


NUMBERS = 'loop/tables/units/numbers.toml'


def vectors(paths, limit=1024):
    """K tests for every distinct observation with a source of at most limit bytes."""
    from budget import encode
    rows = sorted({line for p in paths for line in p.read_text().split('\n') if line})
    calls = []
    for line in rows:
        name, source, expected = json.loads(line)
        # The numbers file holds known reader differences. decode.js
        # reports each of its rows instead.
        if len(source.encode()) > limit or name == NUMBERS:
            continue
        calls.append(f'lo_decode_case(file: {encode(name.encode())}, s: {encode(source.encode())}, '
                     f'expect: {encode(canonical(expected))})')
    n = limit
    header = f'''fn lo_decode_line(edit res: Slice[u8], at, i: u32, tag: u8, v: u64) -> u32:
	facets no_gc, fuel
	var digits: FixedArray[u8, 24]=fixed_new()
	var k=base_digits(bits: as_u64(i), is_signed: false, edit dst: digits.as_mut_slice())
	var p=base_toml_write(edit dst: res, at:, src: digits.as_slice().take(as_u32(k)))
	var mark: FixedArray[u8, 1]=fixed_new()
	mark[0]=tag
	p=base_toml_write(edit dst: res, at: p, src: mark.as_slice())
	k=base_digits(bits: v, is_signed: false, edit dst: digits.as_mut_slice())
	p=base_toml_write(edit dst: res, at: p, src: digits.as_slice().take(as_u32(k)))
	if tag!=58: p=base_toml_write(edit dst: res, at: p, src: b"\\n")
	return p

fn lo_decode_text(edit res: Slice[u8], at, i: u32, span: u64, dst: Slice[u8]) -> u32:
	facets no_gc, fuel
	var p=lo_decode_line(edit res:, at:, i:, tag: 58, v: span&0xffffffff)
	p=base_toml_write(edit dst: res, at: p, src: b":")
	p=base_toml_write(edit dst: res, at: p, src: dst.tail(as_u32(span>>32)).take(as_u32(span)))
	return base_toml_write(edit dst: res, at: p, src: b"\\n")

fn lo_decode_render(w: Slice[u64], dst: Slice[u8], edit res: Slice[u8]) -> u32:
	facets no_gc, fuel
	var p=base_toml_write(edit dst: res, at: 0, src: b"F")
	var bit: FixedArray[u8, 1]=fixed_new()
	for b in 0..<7:
		bit[0]=48+as_u8((w[0]>>as_u64(b))&1)
		p=base_toml_write(edit dst: res, at: p, src: bit.as_slice())
	p=base_toml_write(edit dst: res, at: p, src: b"\\n")
	for i in 2..<26:
		let present=((w[1]>>as_u64(i))&1)!=0
		if i==19 or i==20: continue
		if i==10 or i>=22:
			if i==10 and not present: continue
			let start=26+as_u32(w[i]>>32)
			let count=as_u32(w[i])
			p=lo_decode_line(edit res:, at: p, i:, tag: 91, v: as_u64(count))
			for j in 0..<count:
				if i==10: p=lo_decode_line(edit res:, at: p, i:, tag: 35, v: w[start+j])
				else: p=lo_decode_text(edit res:, at: p, i:, span: w[start+j], dst:)
			continue
		if i!=2 and not present: continue
		if i==2 or i==3 or i==4 or i==5 or i==13 or i==15 or i==21: p=lo_decode_text(edit res:, at: p, i:, span: w[i], dst:)
		else if i==18:
			p=lo_decode_text(edit res:, at: p, i: 18, span: w[18], dst:)
			p=lo_decode_text(edit res:, at: p, i: 19, span: w[19], dst:)
			if ((w[1]>>20)&1)!=0: p=lo_decode_text(edit res:, at: p, i: 20, span: w[20], dst:)
		else: p=lo_decode_line(edit res:, at: p, i:, tag: 35, v: w[i])
	return p

fn lo_decode_case(file, s, expect: Slice[u8]) -> bool:
	facets no_gc, fuel
	var events: FixedArray[u32, {16*(n+2)}]=fixed_new()
	var text: FixedArray[u8, {n}]=fixed_new()
	var rows: FixedArray[u32, {10*(n+64)}]=fixed_new()
	var dst: FixedArray[u8, {4*n+4096}]=fixed_new()
	var unit: FixedArray[u64, {n+34}]=fixed_new()
	var rendered: FixedArray[u8, {4*n+4096}]=fixed_new()
	let r=lo_units_decode(file:, s:, edit events: events.as_mut_slice().take_mut(16*(s.len+2)), edit text: text.as_mut_slice().take_mut(s.len), edit rows: rows.as_mut_slice(), edit dst: dst.as_mut_slice(), edit unit: unit.as_mut_slice())
	if r==0: return false
	if r<0:
		let m=as_u32(-r)
		return m==expect.len and dst.as_slice().eq_at(0,expect)
	let w=unit.as_slice().take(as_u32(r))
	let m=lo_decode_render(w:, dst: dst.as_slice(), edit res: rendered.as_mut_slice())
	return m==expect.len and rendered.as_slice().eq_at(0,expect)
'''
    tests = []
    for i in range(0, len(calls), 4):
        tests += [f'pub fn test_lo_decode_{i}() -> u32:', '\tfacets no_gc, fuel']
        for j, call in enumerate(calls[i:i+4], 1):
            tests.append(f'\tif not {call}: return {j}')
        tests.append('\treturn 0')
    return len(rows), header+'\n'.join(tests)+'\n', len(calls)


def faults(run, laser, path):
    """Named changes to decode.lsrk that the Wasm replay must refuse."""
    base = Path('../vendor/base')
    toml = Path('../vendor/toml')
    stack = [base/'fields.lsrk', base/'number.lsrk', base/'text.lsrk'] + \
        [toml/(n+'.lsrk') for n in ('reader','position','diagnostic','render','projection','map')]
    prefix = ''.join(l for p in stack for l in p.read_text().splitlines(keepends=True) if not l.startswith('from "'))
    source = Path('decode.lsrk').read_text()
    changes = {
        'schema': ('var projected=base_toml_project(s:, events: events.take(size), text:, schema: 4', 'var projected=base_toml_project(s:, events: events.take(size), text:, schema: 5'),
        'flag': ('name: b"quiet"): return 66', 'name: b"quiet"): return 67'),
        'slot': ('name: b"budget_ms"): return 7', 'name: b"budget_ms"): return 8'),
        'requires': ('key: b"requires")!=0', 'key: b"requires")==0'),
        'platform': ('unit[12]=0', 'unit[12]=1'),
        'list': ('next-start)', 'next-start-1)'),
        'prefix': ('b"table-schema: "', 'b"table-schema "'),
        'extension': ('b"unknown field "', 'b"unknown fields"'),
        'trim': ('c!=10 and', 'c!=99 and'),
        'context': ('if rows[2]==1:', 'if rows[2]==2:'),
        'variant': ('b"expected empty table"', 'b"expected empty array"'),
        'retag': ('key: b"platform")]=7', 'key: b"platform")]=1'),
        'variant_key': ('k: events[c+2], width: events[c+3]-events[c+2]', 'k: events[c+5], width: events[c+6]-events[c+5]'),
        'empty': ('if tag<=6 and e[c+8]==0: return 0', 'if tag<=6: return 0'),
        'length': ('bits: as_u64(i), is_signed: false', 'bits: as_u64(i+1), is_signed: false'),
        'element': ('if e[c]!=14:', 'if e[c]!=7:'),
        'float': ('if not point: i=base_toml_write', 'if point: i=base_toml_write'),
        'remove': ('sequence=true', 'sequence=false'),
        'awaited': ('unit[18+i]=', 'unit[19-i]='),
        'retry': ('if read==-4294967297: return 0', 'if read==-4294967297: return -1'),
    }
    rejected = []
    for label, (before, after) in changes.items():
        assert source.count(before) == 1, label
        body = ''.join(l for l in source.replace(before, after).splitlines(keepends=True) if not l.startswith('from "'))
        (path/'fault.lsrk').write_text(prefix+body)
        run([laser, 'build', 'fault.lsrk', '--dev', '--lean', '--target=wasm32', '-o', 'fault.wasm'], cwd=path)
        out = run(['node', 'oracle/decode.js', path/'fault.wasm', 'oracle/decode.jsonl'], reject=True)
        assert 'AssertionError' in out, (label, out[-300:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/decode.js fault.wasm oracle/decode.jsonl',
                refused=rejected)
