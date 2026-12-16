"""Generate one K suite per projection module from the upstream answers."""
from pathlib import Path


def literal(s):
    data = bytes.fromhex(s) if s!='-' else b''
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92) else '\\x%02x'%i for i in data)+'"'


unpack = Path('values_test.in').read_text().split('fn cli_test_value')[0].split('\n',1)[1]
imports = dict(mcp='cli_mcp_progressive',manifest_value='cli_to_json, cli_manifest_hash',
               web='cli_public_web, cli_web_manifest',projection='cli_project')
dispatch = dict(
    mcp='cli_mcp_progressive(summary: mode==4, src:, data:, edit used: used.as_mut_slice(), edit rows: rows.as_mut_slice(), edit buf: buf.as_mut_slice())',
    manifest_value='cli_to_json(kind: mode-4, src:, data:, edit used: used.as_mut_slice(), edit rows: rows.as_mut_slice(), edit buf: buf.as_mut_slice())',
    projection='cli_project(mode:, src:, data:, edit used: used.as_mut_slice(), edit rows: rows.as_mut_slice(), edit buf: buf.as_mut_slice(), edit tmp: dst.as_mut_slice())')
normal = '''
fn cli_result(mode: u32, packed, data, expected: Slice[u8]) -> bool:
	facets no_gc, fuel
	var words: FixedArray[u32, 512]=fixed_new()
	let n=cli_unpack_words(raw: packed, edit words: words.as_mut_slice())
	let src=words.as_slice().take(n)
	var used: FixedArray[u32, 3]=fixed_new()
	var rows: FixedArray[u32, 1536]=fixed_new()
	var buf: FixedArray[u8, 3072]=fixed_new()
	var dst: FixedArray[u8, 3072]=fixed_new()
	var stack: FixedArray[u32, 1024]=fixed_new()
	var order: FixedArray[u32, 256]=fixed_new()
	var tmp: FixedArray[u32, 256]=fixed_new()
	@HASH@
	let count=@CALL@
	if count<0 or count!=as_i64(used[0]): return false
	let len=cli_canonical(skip_digest: false, rows: rows.as_slice().take(used[0]), buf: buf.as_slice().take(used[1]), edit stack: stack.as_mut_slice(), edit order: order.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit dst: dst.as_mut_slice())
	if len!=as_i64(expected.len) or not dst.as_slice().eq_at(0,expected): return false
	let nr=used[0]
	let nb=used[1]
	// Exactly enough, then each possible incomplete output record.
	if @SHORT@!=count: return false
	let num=nr/6
	var index: u32=0
	while index<num:
		let room=index*6+5
		index+=1
		if @SHORT_ROWS@!=-1: return false
	if nb>0:
		if @SHORT_BYTES@!=-1: return false
	if @SHORT_USED@!=-2: return false
	return true
'''
hash_call = '''if mode==11:
		if cli_manifest_hash(rows: src, buf: data, edit stack: stack.as_mut_slice(), edit order: order.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit body: buf.as_mut_slice().take_mut(24), edit dst: dst.as_mut_slice())!=-1: return false
		if cli_manifest_hash(rows: src, buf: data, edit stack: stack.as_mut_slice(), edit order: order.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit body: buf.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(63))!=-1: return false
		let size=cli_manifest_hash(rows: src, buf: data, edit stack: stack.as_mut_slice(), edit order: order.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit body: buf.as_mut_slice(), edit dst: dst.as_mut_slice())
		return size==64 and dst.as_slice().eq_at(0,expected)'''
web = '''
fn cli_selected(packed, data, tools, shapes, expected: Slice[u8]) -> bool:
	facets no_gc, fuel
	var words: FixedArray[u32, 512]=fixed_new()
	let n=cli_unpack_words(raw: packed, edit words: words.as_mut_slice())
	var keep: FixedArray[u8, 96]=fixed_new()
	var queue: FixedArray[u32, 96]=fixed_new()
	var ids: FixedArray[u32, 96]=fixed_new()
	var counts: FixedArray[u32, 2]=fixed_new()
	let cap=n/6
	var next_fault: u32=0
	while next_fault<4:
		let fault=next_fault
		next_fault+=1
		var marks=cap
		var queue_len=cap
		var results=cap
		var nc: u32=2
		if fault==0: marks-=1
		if fault==1: queue_len-=1
		if fault==2: results-=1
		if fault==3: nc-=1
		let short=cli_public_web(src: words.as_slice().take(n), data:, edit keep: keep.as_mut_slice().take_mut(marks), edit queue: queue.as_mut_slice().take_mut(queue_len), edit ids: ids.as_mut_slice().take_mut(results), edit counts: counts.as_mut_slice().take_mut(nc))
		if fault==3:
			if short!=-2: return false
		else if short!=-1:
			return false
	let count=cli_public_web(src: words.as_slice().take(n), data:, edit keep: keep.as_mut_slice().take_mut(cap), edit queue: queue.as_mut_slice().take_mut(cap), edit ids: ids.as_mut_slice().take_mut(cap), edit counts: counts.as_mut_slice())
	if count!=as_i64(tools.len+shapes.len) or counts[0]!=tools.len or counts[1]!=shapes.len: return false
	var next_i: u32=0
	while next_i<tools.len:
		let i=next_i
		next_i+=1
		if ids[i]!=as_u32(tools[i]): return false
	var next_i: u32=0
	while next_i<shapes.len:
		let i=next_i
		next_i+=1
		if ids[i+tools.len]!=as_u32(shapes[i]): return false
	return cli_public_tuple(src: words.as_slice().take(n), data:, expected:)
'''
tests = {}
for module, symbols in imports.items():
    header = f'from "{module}.lsrk" import {symbols}\n'
    header += 'from "values.lsrk" import cli_canonical\n'
    if module=='web':
        header += 'from "manifest_value.lsrk" import cli_to_json\n'

    body = web if module=='web' else normal.replace('@CALL@',dispatch[module]).replace(
        '@HASH@',hash_call if module=='manifest_value' else 'if mode>11: return false')
    if module!='web':
        exact=dispatch[module].replace('rows.as_mut_slice()','rows.as_mut_slice().take_mut(nr)').replace(
            'buf.as_mut_slice()','buf.as_mut_slice().take_mut(nb)')
        body=body.replace('@SHORT@',exact).replace('@SHORT_ROWS@',exact.replace('take_mut(nr)','take_mut(room)'))
        body=body.replace('@SHORT_BYTES@',exact.replace('take_mut(nb)','take_mut(nb-1)'))
        body=body.replace('@SHORT_USED@',exact.replace('used.as_mut_slice()','used.as_mut_slice().take_mut(2)'))
    if module=='manifest_value':
        low=dispatch[module].replace('mode-4','0')
        high=dispatch[module].replace('mode-4','7')
        body=body.replace('let count=cli_to_json',f'if {low}!=-2: return false\n\tif {high}!=-2: return false\n\tlet count=cli_to_json')
    if module=='projection':
        bad=dispatch[module].replace('mode:,','mode: 3,')
        body=body.replace('let count=cli_project',f'if {bad}!=-2: return false\n\tlet count=cli_project')
        short=dispatch[module].replace('dst.as_mut_slice()', 'dst.as_mut_slice().take_mut(room)')
        body=body.replace('let num=nr/6',f'''if mode!=0 and nr>6:
		// The first two fields are schema_version and app_id.
		let app=src[11]
		let size=src[app+4]-src[app+3]
		// A nonempty app requires its separator before the tool name.
		// Every identifier in these fixtures needs nonzero scratch,
		// including an empty identifier whose initial put must fit.
		let limit=size+1
		var room: u32=0
		while room<limit:
			if {short}!=-1: return false
			room+=1
		if size>0:
			let room=size+1
			if {short}!=-1: return false
	let num=nr/6''')
    # Mutate only a scratch copy of the input header. Keep the fixture
    # itself intact for the successful pass and each short-loan retry.
    call=dispatch.get(module,'cli_public_web(src:, data:, edit keep: keep.as_mut_slice(), edit queue: queue.as_mut_slice(), edit ids: ids.as_mut_slice(), edit counts: counts.as_mut_slice())')
    header_call=call.replace('src:,','src: invalid.as_slice().take(size),')
    limit=5 if module=='manifest_value' else 47
    guard='if mode==4:' if module=='mcp' else 'if n>=6:'
    guard_test=f'''{guard}
		var invalid: FixedArray[u32, 512]=fixed_new()
		var next_j: u32=0
		while next_j<n:
			let j=next_j
			next_j+=1
			invalid[j]=words[j]
		var next_bad: u32=0
		while next_bad<3:
			let bad=next_bad
			next_bad+=1
			var size=n
			if bad==0: size={limit}
			invalid[0]=7
			invalid[5]=size
			if bad==1: invalid[0]=8
			if bad==2: invalid[5]=size-1
			if {header_call}!=-2: return false
	'''
    if module in ('web', 'projection'):
        header += 'from "manifest_value.lsrk" import cli_item\n'
        guard_test += f'''if n>=48:
		var malformed: FixedArray[u32, 512]=fixed_new()
		let size=cli_unpack_words(raw: packed, edit words: malformed.as_mut_slice())
		let first=cli_item(src: malformed.as_slice().take(size), record_at: 0, index: 6)+6
		if first<size:
			malformed[first]=8
			if {header_call.replace('invalid.', 'malformed.')}!=-2: return false
	'''
    body=body.replace('let count=cli_',guard_test+'let count=cli_',1)
    if module=='web':
        body += Path('web_test.in').read_text()
    tests[module] = [header,unpack,body]
for i,line in enumerate(Path('projections.tsv').read_text().splitlines()):
    mode, raw, data, expected, *extra = line.split('\t')
    if mode=='10':
        public_body=expected
    if mode=='web':
        module = 'web'
        call = 'cli_selected(packed: {}, data: {}, tools: {}, shapes: {}, expected: {})'.format(
            *(literal(v) for v in (raw,data,expected,extra[0],public_body)))
    else:
        if mode=='hash':
            mode='11'
            expected=expected.encode().hex()
        module = 'projection' if int(mode)<3 else 'mcp' if int(mode)<5 else 'manifest_value'
        call = f'cli_result(mode: {mode}, packed: {literal(raw)}, data: {literal(data)}, expected: {literal(expected)})'
    tests[module].extend([f'pub fn test_cli_{module}_{i}() -> bool:', '\tfacets no_gc, fuel',
                          '\treturn '+call, ''])
for module,lines in tests.items():
    Path(module+'_test.lsrk').write_text('\n'.join(lines)+'\n')
