"""Replay the upstream public web tuple before its K digest is filled."""
from pathlib import Path


def literal(s):
    data = bytes.fromhex(s) if s != '-' else b''
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92) else '\\x%02x'%i for i in data)+'"'


unpack = Path('values_test.in').read_text().split('fn cli_test_value')[0].split('\n',1)[1]
head = '''from "web.lsrk" import cli_web_manifest
from "values.lsrk" import cli_canonical
'''
body = '''
fn cli_web_short(src: Slice[u32], data: Slice[u8], nr, nb: u32) -> bool:
	facets no_gc, fuel
	var keep: FixedArray[u8,96]=fixed_new()
	var queue: FixedArray[u32,96]=fixed_new()
	var ids: FixedArray[u32,96]=fixed_new()
	var used: FixedArray[u32,3]=fixed_new()
	var rows: FixedArray[u32,512]=fixed_new()
	var buf: FixedArray[u8,1024]=fixed_new()
	let num=nr/6
	for i in 0..<num:
		let room=i*6+5
		if @ROWS@!= -1: return false
	return true

fn cli_result_web(packed, data, expected: Slice[u8]) -> bool:
	facets no_gc, fuel
	var words: FixedArray[u32,512]=fixed_new()
	let n=cli_unpack_words(raw: packed,edit words: words.as_mut_slice())
	let src=words.as_slice().take(n)
	var keep: FixedArray[u8,96]=fixed_new()
	var queue: FixedArray[u32,96]=fixed_new()
	var ids: FixedArray[u32,96]=fixed_new()
	var used: FixedArray[u32,3]=fixed_new()
	var rows: FixedArray[u32,512]=fixed_new()
	var buf: FixedArray[u8,1024]=fixed_new()
	var dst: FixedArray[u8,1024]=fixed_new()
	var stack: FixedArray[u32,512]=fixed_new()
	var order: FixedArray[u32,128]=fixed_new()
	var tmp: FixedArray[u32,128]=fixed_new()
	used[0]=4294967295
	used[1]=4294967295
	used[2]=4294967295
	if @BAD@!= -2: return false
	if @ID@!= -1: return false
	let count=@CALL@
	if count<0 or count!=as_i64(used[0]) or used[2]!=0: return false
	let len=cli_canonical(skip_digest: false,rows: rows.as_slice().take(used[0]),buf: buf.as_slice().take(used[1]),edit stack: stack.as_mut_slice(),edit order: order.as_mut_slice(),edit tmp: tmp.as_mut_slice(),edit dst: dst.as_mut_slice())
	if len!=as_i64(expected.len) or not dst.as_slice().eq_at(0,expected): return false
	let nr=used[0]
	let nb=used[1]
	if @EXACT@!=count: return false
	if not cli_web_short(src:,data:,nr:,nb:): return false
	if nb>0:
		if @BYTES@!= -1: return false
	return @USED@== -2
'''
call = ('cli_web_manifest(src:,data:,edit keep: keep.as_mut_slice(),edit queue: queue.as_mut_slice(),'
        'edit ids: ids.as_mut_slice(),edit used: used.as_mut_slice(),edit rows: rows.as_mut_slice(),'
        'edit buf: buf.as_mut_slice())')
exact = call.replace('rows.as_mut_slice()', 'rows.as_mut_slice().take_mut(nr)').replace(
    'buf.as_mut_slice()', 'buf.as_mut_slice().take_mut(nb)')
for name,expr in {
    'CALL':call, 'EXACT':exact,
    'BAD':call.replace('src:,','src: src.take(47),'),
    'ID':call.replace('ids.as_mut_slice()', 'ids.as_mut_slice().take_mut(n/6-1)'),
    'USED':exact.replace('used.as_mut_slice()', 'used.as_mut_slice().take_mut(2)'),
    'ROWS':exact.replace('take_mut(nr)', 'take_mut(room)'),
    'BYTES':exact.replace('take_mut(nb)', 'take_mut(nb-1)'),
}.items():
    body=body.replace('@'+name+'@',expr)
suite = [head,unpack,body]
for i,line in enumerate(Path('web_rows.tsv').read_text().splitlines()):
    mode, raw, data, expected = line.split('\t')
    assert mode=='selected'
    suite.extend([f'pub fn test_cli_web_rows_{i}() -> bool:', '\tfacets no_gc, fuel',
                  f'\treturn cli_result_web(packed: {literal(raw)},data: {literal(data)},expected: {literal(expected)})', ''])
Path('web_rows_test.lsrk').write_text('\n'.join(suite)+'\n')
