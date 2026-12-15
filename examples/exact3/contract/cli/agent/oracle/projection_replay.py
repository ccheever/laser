"""Generate one K suite per projection module from the upstream answers."""
from pathlib import Path


def literal(s):
    data = bytes.fromhex(s) if s!='-' else b''
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92) else '\\x%02x'%i for i in data)+'"'


unpack = Path('values_test.in').read_text().split('fn cli_test_value')[0].split('\n',1)[1]
imports = dict(mcp='cli_mcp_progressive',manifest_value='cli_to_json, cli_manifest_hash',
               web='cli_public_web',projection='cli_project')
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
	return len==as_i64(expected.len) and dst.as_slice().eq_at(0,expected)
'''
hash_call = '''if mode==11:
		let size=cli_manifest_hash(rows: src, buf: data, edit stack: stack.as_mut_slice(), edit order: order.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit body: buf.as_mut_slice(), edit dst: dst.as_mut_slice())
		return size==64 and dst.as_slice().eq_at(0,expected)'''
web = '''
fn cli_selected(packed, data, tools, shapes: Slice[u8]) -> bool:
	facets no_gc, fuel
	var words: FixedArray[u32, 512]=fixed_new()
	let n=cli_unpack_words(raw: packed, edit words: words.as_mut_slice())
	var keep: FixedArray[u8, 96]=fixed_new()
	var queue: FixedArray[u32, 96]=fixed_new()
	var ids: FixedArray[u32, 96]=fixed_new()
	var counts: FixedArray[u32, 2]=fixed_new()
	let count=cli_public_web(src: words.as_slice().take(n), data:, edit keep: keep.as_mut_slice(), edit queue: queue.as_mut_slice(), edit ids: ids.as_mut_slice(), edit counts: counts.as_mut_slice())
	if count!=as_i64(tools.len+shapes.len) or counts[0]!=tools.len or counts[1]!=shapes.len: return false
	for i in 0..<tools.len:
		if ids[i]!=as_u32(tools[i]): return false
	for i in 0..<shapes.len:
		if ids[i+tools.len]!=as_u32(shapes[i]): return false
	return true
'''
tests = {}
for module, symbols in imports.items():
    header = f'from "{module}.lsrk" import {symbols}\n'
    if module!='web':
        header += 'from "values.lsrk" import cli_canonical\n'
    body = web if module=='web' else normal.replace('@CALL@',dispatch[module]).replace(
        '@HASH@',hash_call if module=='manifest_value' else 'if mode>11: return false')
    tests[module] = [header,unpack,body]
for i,line in enumerate(Path('projections.tsv').read_text().splitlines()):
    mode, raw, data, expected, *extra = line.split('\t')
    if mode=='web':
        module = 'web'
        call = 'cli_selected(packed: {}, data: {}, tools: {}, shapes: {})'.format(
            *(literal(v) for v in (raw,data,expected,extra[0])))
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
